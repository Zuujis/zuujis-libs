//! Storage API calls and credential-isolated signed transfers.
use super::*;
use crate::{Empty, storage::*};

const SINGLE_MAX: u64 = 100 * 1024 * 1024;
const MULTIPART_MAX: u64 = 5 * 1024u64.pow(4);
const CONNECTIONS: &str = "/api/v1/storage/connections";

fn segment(id: &str) -> Result<String, Error> {
    if matches!(id, "" | "." | "..") {
        return Err(Error::Invalid);
    }
    // Encode every delimiter, including percent, so opaque ids occupy exactly one segment.
    Ok(url::form_urlencoded::byte_serialize(id.as_bytes()).collect::<String>().replace('+', "%20"))
}

fn connection(id: &str, endpoint: &str) -> Result<String, Error> {
    Ok(format!("{CONNECTIONS}/{}/{endpoint}", segment(id)?))
}

fn upload_path(id: &str, upload: &str) -> Result<String, Error> {
    connection(id, &format!("uploads/{}", segment(upload)?))
}

impl<T: Transport> Client<T> {
    async fn post<A: Serialize, R: DeserializeOwned>(&self, token: &Secret, path: &str, value: &A) -> Result<R, Error> {
        let body = serde_json::to_vec(value).map_err(|_| Error::Invalid)?;
        decode(&self.call("POST", path, Some(token), &body).await?)
    }

    /// List approved connections.
    pub async fn connections(&self, token: &Secret) -> Result<Connections, Error> {
        decode(&self.call("GET", CONNECTIONS, Some(token), &[]).await?)
    }

    /// Read one page. Continue while cursor is present, even when items is empty.
    pub async fn items(&self, token: &Secret, id: &str, query: &ListRequest) -> Result<ItemPage, Error> {
        if query.folder.as_ref().is_some_and(|p| !p.is_folder())
            || query.limit.is_some_and(|n| !(1..=1000).contains(&n))
        {
            return Err(Error::Invalid);
        }
        let path = format!("{}?{}", connection(id, "items")?, form(query)?);
        decode(&self.call("GET", &path, Some(token), &[]).await?)
    }

    /// Read file or folder metadata.
    pub async fn item(&self, token: &Secret, id: &str, query: &PathRequest) -> Result<Item, Error> {
        let path = format!("{}?{}", connection(id, "item")?, form(query)?);
        decode(&self.call("GET", &path, Some(token), &[]).await?)
    }

    /// Sign a file download.
    pub async fn download(&self, token: &Secret, id: &str, request: &PathRequest) -> Result<Download, Error> {
        if request.path.is_folder() {
            return Err(Error::Invalid);
        }
        self.post(token, &connection(id, "download")?, request).await
    }

    /// Sign a conditional whole-file upload.
    pub async fn upload(&self, token: &Secret, id: &str, request: &UploadRequest) -> Result<UploadStep, Error> {
        if request.path.is_folder() || request.size > SINGLE_MAX {
            return Err(Error::Invalid);
        }
        self.post(token, &connection(id, "upload")?, request).await
    }

    /// Allocate a large multipart upload.
    pub async fn start_upload(&self, token: &Secret, id: &str, request: &UploadRequest) -> Result<Upload, Error> {
        if request.path.is_folder() || !(SINGLE_MAX + 1..=MULTIPART_MAX).contains(&request.size) {
            return Err(Error::Invalid);
        }
        self.post(token, &connection(id, "uploads")?, request).await
    }

    /// Sign one batch of part numbers.
    pub async fn parts(
        &self,
        token: &Secret,
        id: &str,
        upload: &str,
        request: &PartsRequest,
    ) -> Result<PartSteps, Error> {
        if request.numbers.is_empty() || request.numbers.len() > 20 || request.numbers.contains(&0) {
            return Err(Error::Invalid);
        }
        self.post(token, &format!("{}/parts", upload_path(id, upload)?), request).await
    }

    /// Read received part numbers to resume an upload.
    pub async fn upload_status(&self, token: &Secret, id: &str, upload: &str) -> Result<UploadStatus, Error> {
        decode(&self.call("GET", &upload_path(id, upload)?, Some(token), &[]).await?)
    }

    /// Verify and assemble the upload.
    pub async fn finish_upload(&self, token: &Secret, id: &str, upload: &str) -> Result<Item, Error> {
        self.post(token, &format!("{}/finish", upload_path(id, upload)?), &Empty {}).await
    }

    /// Abandon an unfinished upload.
    pub async fn abandon_upload(&self, token: &Secret, id: &str, upload: &str) -> Result<(), Error> {
        self.call("DELETE", &upload_path(id, upload)?, Some(token), &[]).await?;
        Ok(())
    }

    /// Create a folder.
    pub async fn folder(&self, token: &Secret, id: &str, request: &PathRequest) -> Result<Item, Error> {
        if !request.path.is_folder() || request.path.as_str().is_empty() {
            return Err(Error::Invalid);
        }
        self.post(token, &connection(id, "folders")?, request).await
    }

    /// Move a file or one folder batch.
    pub async fn move_item(&self, token: &Secret, id: &str, request: &MoveRequest) -> Result<Moved, Error> {
        request.validate().map_err(|_| Error::Invalid)?;
        self.post(token, &connection(id, "move")?, request).await
    }

    /// Delete a file or one folder batch.
    pub async fn delete(&self, token: &Secret, id: &str, request: &DeleteRequest) -> Result<Deleted, Error> {
        request.validate().map_err(|_| Error::Invalid)?;
        self.post(token, &connection(id, "delete")?, request).await
    }

    /// Execute exactly one signed step, optionally adding a download Range. No API credentials enter this call.
    pub async fn signed(
        &self,
        step: &SignedStep,
        body: &[u8],
        range: Option<&str>,
        limit: u64,
    ) -> Result<Vec<u8>, Error> {
        let address = step.url.expose();
        let url = Url::parse(address).map_err(|_| Error::Invalid)?;
        if !address.starts_with("https://")
            || url.host().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.fragment().is_some()
            || !matches!(step.method.as_str(), "GET" | "PUT")
            || (step.method == "GET" && !body.is_empty())
            || (range.is_some() && step.method != "GET")
        {
            return Err(Error::Invalid);
        }
        let expiry: jiff::Timestamp = step.expires_at.parse().map_err(|_| Error::Protocol)?;
        if expiry <= jiff::Timestamp::now() {
            return Err(Error::Expired);
        }
        let mut headers = BTreeMap::new();
        for (name, value) in &step.headers {
            let key = name.to_ascii_lowercase();
            if key == "content-length" && value.parse::<usize>().ok() != Some(body.len()) {
                return Err(Error::Invalid);
            }
            if matches!(
                key.as_str(),
                "authorization"
                    | "cookie"
                    | "cookie2"
                    | "host"
                    | "proxy-authorization"
                    | "connection"
                    | "transfer-encoding"
                    | "upgrade"
                    | "trailer"
            ) || headers.insert(key, value.clone()).is_some()
            {
                return Err(Error::Invalid);
            }
        }
        if let Some(value) = range
            && headers.insert("range".into(), value.into()).is_some()
        {
            return Err(Error::Invalid);
        }
        let request = Request { method: &step.method, url: address, headers, body, signed: true, limit };
        let response = self.transport.send(request).await?;
        match response.status {
            200..300 => Ok(response.body),
            403 if expiry <= jiff::Timestamp::now() => Err(Error::Expired),
            status => Err(Error::Storage(status)),
        }
    }
}
