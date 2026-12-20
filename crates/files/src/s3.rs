//! S3-compatible storage (AWS S3, Cloudflare R2, Backblaze B2, MinIO and others).
//!
//! [`Signer`] turns a step into a [`SignedRequest`]: a short-lived link that anyone holding it can use, so treat
//! it like a password until it runs out. [`S3`] carries those requests out through a [`Transport`] and offers
//! them as [`Files`]. A page in a browser also needs the bucket's CORS rules to allow it.
//!
//! For multipart uploads, keep a [`MultipartPlan`] on the server, give the app the signed part PUT requests,
//! and call [`Signer::finish_multipart`] after the app has sent its parts.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    time::Duration,
};

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};
use rusty_s3::{Bucket, Credentials, S3Action, UrlStyle, actions::ListObjectsV2};
use serde::{Deserialize, Serialize};
use url::Url;

use crate::{Entry, Error, Files, MAX_ENTRIES, Result, path, sorted};

mod multipart;
pub use multipart::{
    MAX_OBJECT_SIZE, MAX_PART_SIZE, MAX_PARTS, MIN_PART_NUMBER, MIN_PART_SIZE, MultipartPlan, Part, PartsPage,
    parse_copy_part, parse_multipart_complete, parse_parts, parse_upload_id, pick_part_size,
};

/// The longest a signed link may last (the limit of the signature itself).
pub const MAX_LINK: Duration = Duration::from_secs(7 * 24 * 3600);
/// How long the links [`S3`] signs for its own steps last.
const STEP: Duration = Duration::from_secs(900);
const LIST_LIMIT: u64 = 8 << 20;

/// What an object key keeps unencoded in the copy-source header.
const COPY_SOURCE: &AsciiSet =
    &NON_ALPHANUMERIC.remove(b'-').remove(b'_').remove(b'.').remove(b'~').remove(b'/');

/// Where a person's storage is and the keys to it. It borrows the secret; nothing here can be printed.
#[derive(Clone, Copy)]
pub struct Settings<'a> {
    /// The service's HTTPS origin, such as `https://s3.example.com`.
    pub endpoint: &'a str,
    /// The bucket.
    pub bucket: &'a str,
    /// The region; `auto` for R2.
    pub region: &'a str,
    /// The access key's ID.
    pub key_id: &'a str,
    /// The access key's secret.
    pub secret: &'a str,
}

impl fmt::Debug for Settings<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Settings").finish_non_exhaustive()
    }
}

/// Checks an endpoint: an HTTPS origin and nothing more. Returns it parsed.
pub fn endpoint(input: &str) -> Result<Url> {
    let invalid = Error::Settings("the endpoint must be an HTTPS address without a path");
    let input = input.trim();
    let Some((scheme, rest)) = input.split_once("://") else { return Err(invalid) };
    let authority = rest.strip_suffix('/').unwrap_or(rest);
    let plain = scheme.eq_ignore_ascii_case("https")
        && !authority.is_empty()
        && !authority.contains(['/', '\\', '@', '?', '#', '%'])
        && !authority.ends_with(':')
        && !authority.chars().any(|c| c.is_whitespace() || c.is_control());
    if !plain {
        return Err(invalid);
    }
    match Url::parse(input) {
        Ok(url) if url.host().is_some() && url.port() != Some(0) => Ok(url),
        _ => Err(invalid),
    }
}

/// Checks a bucket name.
pub fn bucket_name(name: &str) -> Result<()> {
    let fine = (3..=63).contains(&name.len())
        && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'.'))
        && !name.starts_with(['-', '.'])
        && !name.ends_with(['-', '.'])
        && !name.contains("..");
    if fine { Ok(()) } else { Err(Error::Settings("the bucket name is not valid")) }
}

/// Checks a region name.
pub fn region(name: &str) -> Result<()> {
    let fine = (1..=40).contains(&name.len())
        && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if fine { Ok(()) } else { Err(Error::Settings("the region is not valid")) }
}

/// Checks a key ID or secret.
pub fn key_part(part: &str) -> Result<()> {
    let fine = (8..=256).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_graphic());
    if fine { Ok(()) } else { Err(Error::Settings("the access key is not valid")) }
}

/// What a write expects to find. The expectation and the size are signed into the link, so the storage itself
/// refuses a different size (403), and refuses with 412 when what is there is not what was expected (see
/// [`Expect::refusal`]). Only use this with storage that honors conditional writes: one that ignores them
/// replaces the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expect<'a> {
    /// No file under this name.
    New,
    /// The file with this entity tag, quotes included.
    Version(&'a str),
}

impl Expect<'_> {
    /// What a 412 answer to a write with this expectation means.
    pub fn refusal(self) -> Error {
        match self {
            Self::New => Error::Exists,
            Self::Version(_) => Error::Changed,
        }
    }

    /// The header that states this expectation.
    fn header(self) -> Result<(&'static str, String)> {
        match self {
            Self::New => Ok(("if-none-match", "*".to_owned())),
            Self::Version(etag) if etag.len() <= 256 && !etag.is_empty() && etag.bytes().all(|b| b.is_ascii_graphic()) => {
                Ok(("if-match", etag.to_owned()))
            }
            Self::Version(_) => Err(Error::BadName),
        }
    }
}

/// Signs the headers into the request and lists them for the sender.
fn signed_headers<'a>(action: &mut impl S3Action<'a>, headers: &'a [(&'static str, String)]) -> Vec<(String, String)> {
    for (name, value) in headers {
        action.headers_mut().insert(*name, value.as_str());
    }
    headers.iter().map(|(name, value)| ((*name).to_owned(), value.clone())).collect()
}

/// A signed request: a bearer URL, the method it was signed for and the headers it must be sent with.
#[derive(Clone, Serialize, Deserialize)]
pub struct SignedRequest {
    /// `GET`, `HEAD`, `PUT`, `POST` or `DELETE`.
    pub method: String,
    /// The signed link. Whoever holds it can use it.
    pub url: String,
    /// Headers that are part of the signature.
    pub headers: Vec<(String, String)>,
}

impl fmt::Debug for SignedRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SignedRequest").field("method", &self.method).finish_non_exhaustive()
    }
}

/// One page of a listing to sign.
#[derive(Clone, Copy, Debug, Default)]
pub struct List<'a> {
    /// The folder, `""` or ending in `/`.
    pub prefix: &'a str,
    /// Group what is deeper into folders instead of listing all of it.
    pub folders: bool,
    /// The token the previous page gave.
    pub continuation: Option<&'a str>,
}

/// Signs requests for one bucket with one access key.
pub struct Signer {
    bucket: Bucket,
    credentials: Credentials,
}

impl fmt::Debug for Signer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Signer").finish_non_exhaustive()
    }
}

/// An object's key, or a folder's marker ending in `/`.
fn entry(key: &str) -> Result<&str> {
    path::file(key.strip_suffix('/').unwrap_or(key))?;
    Ok(key)
}

fn lifetime(ttl: Duration) -> Result<()> {
    let fine = ttl.as_secs() > 0 && ttl.subsec_nanos() == 0 && ttl <= MAX_LINK;
    if fine { Ok(()) } else { Err(Error::Settings("the link lifetime is not valid")) }
}

impl Signer {
    /// Checks the settings and makes a signer. Addresses are path style (`endpoint/bucket/key`).
    pub fn new(settings: Settings<'_>) -> Result<Self> {
        let endpoint = endpoint(settings.endpoint)?;
        bucket_name(settings.bucket)?;
        region(settings.region)?;
        key_part(settings.key_id)?;
        key_part(settings.secret)?;
        let bucket = Bucket::new(endpoint, UrlStyle::Path, settings.bucket.to_owned(), settings.region.to_owned())
            .map_err(|_| Error::Settings("the endpoint is not valid"))?;
        let credentials = Credentials::new(settings.key_id, settings.secret);
        Ok(Self { bucket, credentials })
    }

    /// Check the final origin, path and operation parameters, including duplicate query names.
    fn checked<'a>(
        &self, method: &str, key: &str, url: Url, headers: Vec<(String, String)>,
        query: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<SignedRequest> {
        let base = self.bucket.base_url();
        let path = url.path().strip_prefix(base.path());
        let same = url.origin() == base.origin()
            && url.username().is_empty() && url.password().is_none() && url.fragment().is_none()
            && path.is_some_and(|path| percent_decode_str(path).eq(key.bytes()));
        if !same || !checked_query(&url, query) {
            return Err(Error::BadName);
        }
        Ok(SignedRequest { method: method.to_owned(), url: url.into(), headers })
    }

    /// Reads an object. `response` sets how the service answers, such as `response-content-type` or
    /// `response-content-disposition`.
    pub fn get(&self, key: &str, ttl: Duration, response: &[(&str, &str)]) -> Result<SignedRequest> {
        lifetime(ttl)?;
        path::file(key)?;
        let mut get = self.bucket.get_object(Some(&self.credentials), key);
        for (name, value) in response {
            if !name.starts_with("response-") {
                return Err(Error::BadName);
            }
            get.query_mut().insert((*name).to_owned(), (*value).to_owned());
        }
        let url = get.sign(ttl);
        self.checked("GET", key, url, Vec::new(), get.query_mut().iter())
    }

    /// Asks whether an object is there.
    pub fn head(&self, key: &str, ttl: Duration) -> Result<SignedRequest> {
        lifetime(ttl)?;
        path::file(key)?;
        let url = self.bucket.head_object(Some(&self.credentials), key).sign(ttl);
        self.checked("HEAD", key, url, Vec::new(), [])
    }

    /// Writes an object, or a folder's marker.
    pub fn put(&self, key: &str, ttl: Duration) -> Result<SignedRequest> {
        lifetime(ttl)?;
        entry(key)?;
        let url = self.bucket.put_object(Some(&self.credentials), key).sign(ttl);
        self.checked("PUT", key, url, Vec::new(), [])
    }

    /// Writes a file of exactly `size` bytes (at most [`MAX_PART_SIZE`]), only if `expect` still holds.
    pub fn put_if(&self, key: &str, size: u64, expect: Expect<'_>, ttl: Duration) -> Result<SignedRequest> {
        lifetime(ttl)?;
        path::file(key)?;
        if size > MAX_PART_SIZE {
            return Err(Error::TooLarge);
        }
        let headers = [("content-length", size.to_string()), expect.header()?];
        let mut put = self.bucket.put_object(Some(&self.credentials), key);
        let sent = signed_headers(&mut put, &headers);
        self.checked("PUT", key, put.sign(ttl), sent, [])
    }

    /// Copies an object of this bucket to another key, replacing what is there.
    pub fn copy(&self, from: &str, to: &str, ttl: Duration) -> Result<SignedRequest> {
        lifetime(ttl)?;
        entry(from)?;
        entry(to)?;
        let source = format!("/{}/{}", self.bucket.name(), utf8_percent_encode(from, COPY_SOURCE));
        let mut put = self.bucket.put_object(Some(&self.credentials), to);
        put.headers_mut().insert("x-amz-copy-source", source.clone());
        self.checked("PUT", to, put.sign(ttl), vec![("x-amz-copy-source".to_owned(), source)], [])
    }

    /// Removes an object, or a folder's marker.
    pub fn delete(&self, key: &str, ttl: Duration) -> Result<SignedRequest> {
        lifetime(ttl)?;
        entry(key)?;
        let url = self.bucket.delete_object(Some(&self.credentials), key).sign(ttl);
        self.checked("DELETE", key, url, Vec::new(), [])
    }

    /// Removes a file only if it still has this entity tag (quotes included). Only storage that honors conditional
    /// deletes refuses with 412; one that ignores the condition removes the file anyway, so try it first.
    pub fn delete_if(&self, key: &str, etag: &str, ttl: Duration) -> Result<SignedRequest> {
        lifetime(ttl)?;
        path::file(key)?;
        let headers = [Expect::Version(etag).header()?];
        let mut delete = self.bucket.delete_object(Some(&self.credentials), key);
        for (name, value) in &headers {
            delete.headers_mut().insert(*name, value.as_str());
        }
        let sent = headers.iter().map(|(name, value)| ((*name).to_owned(), value.clone())).collect();
        self.checked("DELETE", key, delete.sign(ttl), sent, [])
    }

    /// Copies `bytes` (first and last, inclusive) of an object of this bucket into a part of an upload of `key`.
    /// Finishing that upload with [`Expect::New`] copies a file without ever replacing one.
    pub fn upload_part_copy(
        &self, key: &str, upload_id: &str, number: u16, from: &str, bytes: (u64, u64), ttl: Duration,
    ) -> Result<SignedRequest> {
        path::file(from)?;
        if bytes.0 > bytes.1 || bytes.1 - bytes.0 >= MAX_PART_SIZE {
            return Err(Error::TooLarge);
        }
        let source = format!("/{}/{}", self.bucket.name(), utf8_percent_encode(from, COPY_SOURCE));
        let range = format!("bytes={}-{}", bytes.0, bytes.1);
        self.part_copy(key, upload_id, number, [("x-amz-copy-source", source), ("x-amz-copy-source-range", range)], ttl)
    }

    /// Lists up to 1000 keys under a folder.
    pub fn list(&self, list: List<'_>, ttl: Duration) -> Result<SignedRequest> {
        lifetime(ttl)?;
        if !list.prefix.is_empty() && !(list.prefix.ends_with('/') && path::folder(list.prefix)? == list.prefix) {
            return Err(Error::BadName);
        }
        if let Some(token) = list.continuation
            && (token.is_empty() || token.len() > 1024 || token.chars().any(char::is_control))
        {
            return Err(Error::BadName);
        }
        let mut action = self.bucket.list_objects_v2(Some(&self.credentials));
        if !list.prefix.is_empty() {
            action.with_prefix(list.prefix);
        }
        if list.folders {
            action.with_delimiter("/");
        }
        action.with_max_keys(1000);
        if let Some(token) = list.continuation {
            action.with_continuation_token(token);
        }
        let url = action.sign(ttl);
        self.checked("GET", "", url, Vec::new(), action.query_mut().iter())
    }
}

fn checked_query<'a>(url: &Url, query: impl IntoIterator<Item = (&'a str, &'a str)>) -> bool {
    let mut expected: BTreeMap<_, _> = query.into_iter().collect();
    let mut signature_fields = BTreeSet::new();
    for pair in url.query().unwrap_or_default().split('&') {
        let Some((name, value)) = pair.split_once('=') else { return false };
        // The signer percent-encodes reserved characters, including plus and parameter separators.
        if !name.bytes().chain(value.bytes()).all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~' | b'%')) {
            return false;
        }
        if matches!(name, "X-Amz-Algorithm" | "X-Amz-Credential" | "X-Amz-Date" | "X-Amz-Expires"
            | "X-Amz-SignedHeaders" | "X-Amz-Signature")
        {
            if !signature_fields.insert(name) {
                return false;
            }
            continue;
        }
        let Ok(name) = percent_decode_str(name).decode_utf8() else { return false };
        if !expected.remove(name.as_ref()).is_some_and(|want| percent_decode_str(value).eq(want.bytes())) {
            return false;
        }
    }
    expected.is_empty() && signature_fields.len() == 6
}

/// What a deleted file holds on storage that cannot delete only an unchanged file: it is overwritten with this note,
/// which such storage can do safely, and the note stays. Listings and reads treat it as no file at all.
pub const DELETED: &[u8] = b"zuujis: this file was deleted. A kept copy can be restored from Recently Deleted.\n";
/// The entity tag, without quotes, of [`DELETED`] written in one step: its MD5.
pub const DELETED_ETAG: &str = "3f63223d45d2a7259e1429f13a70ebed";

/// Whether a listed or looked-at object is the note of a deleted file.
pub fn is_deleted(size: u64, etag: &str) -> bool {
    size == DELETED.len() as u64 && etag.trim_matches('"') == DELETED_ETAG
}

/// What a service answered.
#[derive(Debug, Default)]
pub struct Response {
    /// The HTTP status.
    pub status: u16,
    /// The body, no longer than the limit that was asked for.
    pub body: Vec<u8>,
}

/// Sends a signed request. [`Http`](crate::http::Http) is the usual one.
///
/// An implementation must not follow redirects, must not log the URL, and must answer [`Error::TooLarge`] for a
/// body over `limit` bytes.
#[allow(async_fn_in_trait)]
pub trait Transport {
    /// Sends `body` (empty unless writing) and returns the answer, whatever its status.
    async fn send(&self, request: &SignedRequest, body: &[u8], limit: u64) -> Result<Response>;
}

/// The files under one folder of a bucket.
#[derive(Debug)]
pub struct S3<T> {
    signer: Signer,
    prefix: String,
    transport: T,
}

fn success(response: Response) -> Result<Response> {
    check_status(response.status)?;
    Ok(response)
}

fn check_status(status: u16) -> Result<()> {
    match status {
        200..=299 => Ok(()),
        404 => Err(Error::NotFound),
        status => Err(Error::Service(status)),
    }
}

impl<T: Transport> S3<T> {
    /// Limits the storage to `folder` (`""` for the whole bucket).
    pub fn new(signer: Signer, folder: &str, transport: T) -> Result<Self> {
        Ok(Self { signer, prefix: path::folder(folder)?, transport })
    }

    fn key(&self, path: &str) -> Result<String> {
        let key = format!("{}{}", self.prefix, path::file(path)?);
        Ok(path::file(&key)?.to_owned())
    }

    async fn exists(&self, key: &str) -> Result<bool> {
        let request = self.signer.head(key, STEP)?;
        match success(self.transport.send(&request, &[], 0).await?) {
            Ok(_) => Ok(true),
            Err(Error::NotFound) => Ok(false),
            Err(error) => Err(error),
        }
    }
}

fn seconds(stamp: &str) -> Option<u64> {
    let stamp: jiff::Timestamp = stamp.parse().ok()?;
    u64::try_from(stamp.as_second()).ok()
}

/// The name of `key` directly inside `prefix`, if it is one an app may use.
fn name<'a>(prefix: &str, key: &'a str) -> Option<&'a str> {
    key.strip_prefix(prefix).filter(|name| !name.contains('/') && path::file(name).is_ok())
}

impl<T: Transport> Files for S3<T> {
    async fn list(&self, folder: &str) -> Result<Vec<Entry>> {
        let prefix = format!("{}{}", self.prefix, path::folder(folder)?);
        let mut entries = Vec::new();
        let mut continuation = None::<String>;
        // Bounded: a service that always says there is more must not keep us asking.
        for _ in 0..=MAX_ENTRIES / 1000 {
            let list = List { prefix: &prefix, folders: true, continuation: continuation.as_deref() };
            let request = self.signer.list(list, STEP)?;
            let response = success(self.transport.send(&request, &[], LIST_LIMIT).await?)?;
            let text = std::str::from_utf8(&response.body).map_err(|_| Error::BadAnswer)?;
            let page = ListObjectsV2::parse_response(text).map_err(|_| Error::BadAnswer)?;
            for found in page.common_prefixes {
                let Some(name) = found.prefix.strip_suffix('/').and_then(|key| name(&prefix, key)) else { continue };
                entries.push(Entry { name: name.to_owned(), folder: true, size: 0, modified: None });
            }
            for found in page.contents {
                // The folder's own marker, and anything deeper, is not an entry.
                let Some(name) = name(&prefix, &found.key) else { continue };
                if is_deleted(found.size, &found.etag) {
                    continue;
                }
                let modified = seconds(&found.last_modified);
                entries.push(Entry { name: name.to_owned(), folder: false, size: found.size, modified });
            }
            if entries.len() > MAX_ENTRIES {
                return Err(Error::TooLarge);
            }
            continuation = page.next_continuation_token;
            if continuation.is_none() {
                return Ok(sorted(entries));
            }
        }
        Err(Error::TooLarge)
    }

    async fn read(&self, path: &str, limit: u64) -> Result<Vec<u8>> {
        let request = self.signer.get(&self.key(path)?, STEP, &[])?;
        let response = success(self.transport.send(&request, &[], limit).await?)?;
        if response.body == DELETED {
            return Err(Error::NotFound);
        }
        Ok(response.body)
    }

    async fn write(&self, path: &str, data: &[u8]) -> Result<()> {
        let request = self.signer.put(&self.key(path)?, STEP)?;
        success(self.transport.send(&request, data, LIST_LIMIT).await?)?;
        Ok(())
    }

    /// A copy then a delete, as the service has no rename: if the delete fails, both files remain.
    async fn rename(&self, from: &str, to: &str) -> Result<()> {
        let (from, to) = (self.key(from)?, self.key(to)?);
        if !self.exists(&from).await? {
            return Err(Error::NotFound);
        }
        if self.exists(&to).await? {
            return Err(Error::Exists);
        }
        let request = self.signer.copy(&from, &to, STEP)?;
        let copied = success(self.transport.send(&request, &[], LIST_LIMIT).await?)?;
        // A copy can fail after the status line was sent; the answer then holds an error instead of a result.
        let text = String::from_utf8_lossy(&copied.body);
        if !text.contains("<CopyObjectResult") {
            return Err(Error::BadAnswer);
        }
        let request = self.signer.delete(&from, STEP)?;
        success(self.transport.send(&request, &[], LIST_LIMIT).await?)?;
        Ok(())
    }

    async fn delete(&self, path: &str) -> Result<()> {
        let key = self.key(path)?;
        // The service reports success for a file that was never there.
        if !self.exists(&key).await? {
            return Err(Error::NotFound);
        }
        let request = self.signer.delete(&key, STEP)?;
        success(self.transport.send(&request, &[], LIST_LIMIT).await?)?;
        Ok(())
    }
}
