use std::{fmt::Write, iter, time::Duration};

use roxmltree::{Document, Node, ParsingOptions};
use rusty_s3::{
    S3Action,
    actions::{AbortMultipartUpload, CompleteMultipartUpload, CreateMultipartUpload, ListParts, UploadPart},
};

use super::{Expect, Response, S3, STEP, SignedRequest, Signer, Transport, lifetime, signed_headers, success};
use crate::{Error, Result, path};

/// The first valid part number.
pub const MIN_PART_NUMBER: u16 = 1;
/// The maximum part number and the maximum number of parts in one upload.
pub const MAX_PARTS: u16 = 10_000;
/// The minimum size in bytes of a part followed by another part.
pub const MIN_PART_SIZE: u64 = 5 << 20;
/// The maximum size in bytes of any part.
pub const MAX_PART_SIZE: u64 = 5 << 30;
/// The maximum size in bytes of a multipart object.
pub const MAX_OBJECT_SIZE: u64 = 5 << 40;

const MAX_UPLOAD_ID_BYTES: usize = 1024;
const MAX_ETAG_BYTES: usize = 256;
const PAGE_PARTS: u16 = 1000;
const XML_LIMIT: u64 = 1 << 20;
const S3_XML_NS: &str = "http://s3.amazonaws.com/doc/2006-03-01/";

/// Picks a regular part size in bytes for an object of the given size.
/// The final part can be shorter. An empty object uses one empty part.
pub fn pick_part_size(object_size: u64) -> Result<u64> {
    if object_size > MAX_OBJECT_SIZE {
        return Err(Error::TooLarge);
    }
    Ok(MIN_PART_SIZE.max(object_size.div_ceil(u64::from(MAX_PARTS))))
}

/// The expected layout of a multipart object. Keep this plan on the server for verification at completion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MultipartPlan {
    object_size: u64,
    part_size: u64,
    part_count: u16,
}

impl MultipartPlan {
    /// Plans an upload using the regular part size from [pick_part_size].
    pub fn for_size(object_size: u64) -> Result<Self> {
        Self::new(object_size, pick_part_size(object_size)?)
    }

    /// Plans an upload with the given regular part size in bytes and a potentially shorter final part.
    pub fn new(object_size: u64, part_size: u64) -> Result<Self> {
        if object_size > MAX_OBJECT_SIZE || part_size > MAX_PART_SIZE {
            return Err(Error::TooLarge);
        }
        if part_size == 0 || (object_size > part_size && part_size < MIN_PART_SIZE) {
            return Err(Error::Settings("the multipart part size is too small"));
        }
        let count = object_size.div_ceil(part_size).max(1);
        if count > u64::from(MAX_PARTS) {
            return Err(Error::TooLarge);
        }
        let part_count = u16::try_from(count).map_err(|_| Error::TooLarge)?;
        Ok(Self { object_size, part_size, part_count })
    }

    /// The regular part size in bytes.
    pub fn part_size(&self) -> u64 {
        self.part_size
    }

    /// The number of parts, including the final part.
    pub fn part_count(&self) -> u16 {
        self.part_count
    }

    /// The expected length in bytes of this part, or none if it is outside the plan.
    pub fn part_len(&self, number: u16) -> Option<u64> {
        if !(MIN_PART_NUMBER..=self.part_count).contains(&number) {
            return None;
        }
        let offset = self.part_size * u64::from(number - MIN_PART_NUMBER);
        Some(self.part_size.min(self.object_size - offset))
    }

    /// Verifies the ordered service listing against this plan and builds the XML body for completion.
    pub fn complete_body(&self, parts: &[Part]) -> Result<String> {
        if parts.len() != usize::from(self.part_count) {
            return Err(Error::BadAnswer);
        }
        let mut xml = String::from("<CompleteMultipartUpload>");
        for (number, part) in (MIN_PART_NUMBER..=self.part_count).zip(parts) {
            if part.number != number || self.part_len(number) != Some(part.size) || !valid_etag(&part.etag) {
                return Err(Error::BadAnswer);
            }
            write!(xml, "<Part><PartNumber>{number}</PartNumber><ETag>").map_err(|_| Error::BadAnswer)?;
            for c in part.etag.chars() {
                match c {
                    '&' => xml.push_str("&amp;"),
                    '<' => xml.push_str("&lt;"),
                    '>' => xml.push_str("&gt;"),
                    _ => xml.push(c),
                }
            }
            xml.push_str("</ETag></Part>");
        }
        xml.push_str("</CompleteMultipartUpload>");
        Ok(xml)
    }
}

/// One part reported by the storage service.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    /// The part number.
    pub number: u16,
    /// The opaque entity tag, including any quotes returned by the service.
    pub etag: String,
    /// The part size in bytes.
    pub size: u64,
}

/// One page of the parts uploaded so far.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartsPage {
    /// Parts in increasing number order.
    pub parts: Vec<Part>,
    /// Pass this marker to [Signer::list_parts] if present.
    pub next_marker: Option<u16>,
}

fn valid_part(number: u16) -> bool {
    (MIN_PART_NUMBER..=MAX_PARTS).contains(&number)
}

fn valid_upload_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= MAX_UPLOAD_ID_BYTES && !id.chars().any(char::is_control)
}

fn valid_etag(etag: &str) -> bool {
    !etag.trim().is_empty() && etag.len() <= MAX_ETAG_BYTES
        && !etag.chars().any(|c| c.is_control() || matches!(c, '\u{fffe}' | '\u{ffff}'))
}

fn multipart_key(key: &str, upload_id: &str, ttl: Duration) -> Result<()> {
    lifetime(ttl)?;
    path::file(key)?;
    if !valid_upload_id(upload_id) {
        return Err(Error::BadName);
    }
    Ok(())
}

impl Signer {
    /// Signs the empty POST that starts an upload. Read the answer with [parse_upload_id].
    pub fn start_multipart(&self, key: &str, ttl: Duration) -> Result<SignedRequest> {
        lifetime(ttl)?;
        path::file(key)?;
        let action = CreateMultipartUpload::new(&self.bucket, Some(&self.credentials), key);
        self.checked("POST", key, action.sign(ttl), Vec::new(), [("uploads", "1")])
    }

    /// Signs a PUT for one part of exactly `size` bytes: the length from [MultipartPlan::part_len].
    pub fn upload_part(&self, key: &str, upload_id: &str, number: u16, size: u64, ttl: Duration) -> Result<SignedRequest> {
        multipart_key(key, upload_id, ttl)?;
        if !valid_part(number) {
            return Err(Error::BadName);
        }
        if size > MAX_PART_SIZE {
            return Err(Error::TooLarge);
        }
        let headers = [("content-length", size.to_string())];
        let mut action = UploadPart::new(&self.bucket, Some(&self.credentials), key, number, upload_id);
        let sent = signed_headers(&mut action, &headers);
        let number = number.to_string();
        let query = [("partNumber", number.as_str()), ("uploadId", upload_id)];
        self.checked("PUT", key, action.sign(ttl), sent, query)
    }

    pub(super) fn part_copy(
        &self, key: &str, upload_id: &str, number: u16, headers: [(&'static str, String); 2], ttl: Duration,
    ) -> Result<SignedRequest> {
        multipart_key(key, upload_id, ttl)?;
        if !valid_part(number) {
            return Err(Error::BadName);
        }
        let mut action = UploadPart::new(&self.bucket, Some(&self.credentials), key, number, upload_id);
        let sent = signed_headers(&mut action, &headers);
        let number = number.to_string();
        let query = [("partNumber", number.as_str()), ("uploadId", upload_id)];
        self.checked("PUT", key, action.sign(ttl), sent, query)
    }

    /// Signs a GET for up to 1000 parts, starting after the marker if provided.
    pub fn list_parts(&self, key: &str, upload_id: &str, marker: Option<u16>, ttl: Duration) -> Result<SignedRequest> {
        multipart_key(key, upload_id, ttl)?;
        let mut action = ListParts::new(&self.bucket, Some(&self.credentials), key, upload_id);
        action.set_max_parts(PAGE_PARTS);
        if let Some(marker) = marker {
            if !valid_part(marker) {
                return Err(Error::BadName);
            }
            action.set_part_number_marker(marker);
        }
        let url = action.sign(ttl);
        let query = iter::once(("uploadId", upload_id)).chain(action.query_mut().iter());
        self.checked("GET", key, url, Vec::new(), query)
    }

    /// Signs the completion POST. Send the body from [MultipartPlan::complete_body], then check the answer
    /// with [parse_multipart_complete].
    pub fn complete_multipart(&self, key: &str, upload_id: &str, ttl: Duration) -> Result<SignedRequest> {
        self.completion(key, upload_id, None, ttl)
    }

    fn completion(&self, key: &str, upload_id: &str, expect: Option<Expect<'_>>, ttl: Duration) -> Result<SignedRequest> {
        multipart_key(key, upload_id, ttl)?;
        let mut headers = vec![("content-type", "application/xml".to_owned())];
        if let Some(expect) = expect {
            headers.push(expect.header()?);
        }
        let mut action = CompleteMultipartUpload::new(&self.bucket, Some(&self.credentials), key, upload_id, iter::empty());
        let sent = signed_headers(&mut action, &headers);
        self.checked("POST", key, action.sign(ttl), sent, [("uploadId", upload_id)])
    }

    /// Signs the DELETE that abandons an upload and cleans up its parts.
    pub fn abort_multipart(&self, key: &str, upload_id: &str, ttl: Duration) -> Result<SignedRequest> {
        multipart_key(key, upload_id, ttl)?;
        let action = AbortMultipartUpload::new(&self.bucket, Some(&self.credentials), key, upload_id);
        self.checked("DELETE", key, action.sign(ttl), Vec::new(), [("uploadId", upload_id)])
    }

    /// Lists the parts from the service, verifies them against the server's plan and completes the upload.
    /// The app only needs the part PUT URLs. The caller decides whether to retry or abort on failure.
    pub async fn finish_multipart(
        &self, transport: &impl Transport, key: &str, upload_id: &str, plan: MultipartPlan,
    ) -> Result<()> {
        self.finish(transport, key, upload_id, plan, None).await
    }

    /// [Signer::finish_multipart], only if `expect` still holds when the parts are put together.
    pub async fn finish_multipart_if(
        &self, transport: &impl Transport, key: &str, upload_id: &str, plan: MultipartPlan, expect: Expect<'_>,
    ) -> Result<()> {
        self.finish(transport, key, upload_id, plan, Some(expect)).await
    }

    async fn finish(
        &self, transport: &impl Transport, key: &str, upload_id: &str, plan: MultipartPlan, expect: Option<Expect<'_>>,
    ) -> Result<()> {
        let mut parts = Vec::new();
        let mut marker = None;
        loop {
            let request = self.list_parts(key, upload_id, marker, STEP)?;
            let response = transport.send(&request, &[], XML_LIMIT).await?;
            let page = parse_parts(&response)?;
            if page.parts.first().is_some_and(|part| marker.is_some_and(|marker| part.number <= marker))
                || parts.len() + page.parts.len() > usize::from(plan.part_count())
            {
                return Err(Error::BadAnswer);
            }
            parts.extend(page.parts);
            let Some(next) = page.next_marker else { break };
            // A truncated page advances its marker. Stop at the plan's bound.
            if parts.len() == usize::from(plan.part_count()) || next >= plan.part_count() {
                return Err(Error::BadAnswer);
            }
            marker = Some(next);
        }
        let body = plan.complete_body(&parts)?;
        let request = self.completion(key, upload_id, expect, STEP)?;
        let response = transport.send(&request, body.as_bytes(), XML_LIMIT).await?;
        if let Some(expect) = expect
            && response.status == 412
        {
            return Err(expect.refusal());
        }
        parse_multipart_complete(&response)
    }
}

fn document(response: &Response) -> Result<Document<'_>> {
    super::check_status(response.status)?;
    if response.body.len() as u64 > XML_LIMIT {
        return Err(Error::TooLarge);
    }
    let text = std::str::from_utf8(&response.body).map_err(|_| Error::BadAnswer)?;
    let options = ParsingOptions { allow_dtd: false, nodes_limit: 32_768, ..ParsingOptions::default() };
    // S3 can keep the connection alive with whitespace before the completion XML arrives.
    let text = text.trim_start_matches([' ', '\t', '\r', '\n']);
    Document::parse_with_options(text, options).map_err(|error| match error {
        roxmltree::Error::NodesLimitReached => Error::TooLarge,
        _ => Error::BadAnswer,
    })
}

fn root<'a, 'input>(doc: &'a Document<'input>, tag: &str) -> Result<Node<'a, 'input>> {
    let node = doc.root_element();
    if matches!(node.tag_name().namespace(), None | Some(S3_XML_NS)) && node.tag_name().name() == tag {
        return Ok(node);
    }
    Err(Error::BadAnswer)
}

fn named_child(parent: Node<'_, '_>, child: Node<'_, '_>, tag: &str) -> bool {
    child.is_element() && child.tag_name().name() == tag && child.tag_name().namespace() == parent.tag_name().namespace()
}

fn field<'a>(node: Node<'a, '_>, tag: &str) -> Result<&'a str> {
    let mut fields = node.children().filter(|child| named_child(node, *child, tag));
    let field = fields.next().ok_or(Error::BadAnswer)?;
    let mut children = field.children();
    let text = children.next().filter(Node::is_text).and_then(|child| child.text()).ok_or(Error::BadAnswer)?;
    if children.next().is_some() || fields.next().is_some() {
        return Err(Error::BadAnswer);
    }
    Ok(text)
}

/// Parses and checks the service's answer to a start request.
pub fn parse_upload_id(response: &Response) -> Result<String> {
    let doc = document(response)?;
    let id = field(root(&doc, "InitiateMultipartUploadResult")?, "UploadId")?;
    if !valid_upload_id(id) {
        return Err(Error::BadAnswer);
    }
    Ok(id.to_owned())
}

/// Parses one bounded page of the service's parts listing.
pub fn parse_parts(response: &Response) -> Result<PartsPage> {
    let doc = document(response)?;
    let root = root(&doc, "ListPartsResult")?;
    let mut parts = Vec::new();
    for child in root.children().filter(|child| named_child(root, *child, "Part")) {
        if parts.len() == usize::from(PAGE_PARTS) {
            return Err(Error::TooLarge);
        }
        let number = field(child, "PartNumber")?.parse().map_err(|_| Error::BadAnswer)?;
        let size = field(child, "Size")?.parse().map_err(|_| Error::BadAnswer)?;
        let etag = field(child, "ETag")?;
        if !valid_part(number) || !valid_etag(etag) || parts.last().is_some_and(|part: &Part| part.number >= number) {
            return Err(Error::BadAnswer);
        }
        if size > MAX_PART_SIZE {
            return Err(Error::TooLarge);
        }
        parts.push(Part { number, etag: etag.to_owned(), size });
    }
    let next_marker = match field(root, "IsTruncated")? {
        "false" => None,
        "true" => {
            let marker = field(root, "NextPartNumberMarker")?.parse().map_err(|_| Error::BadAnswer)?;
            if marker >= MAX_PARTS || parts.last().map(|part| part.number) != Some(marker) {
                return Err(Error::BadAnswer);
            }
            Some(marker)
        }
        _ => return Err(Error::BadAnswer),
    };
    Ok(PartsPage { parts, next_marker })
}

/// The entity tag of a part made by [`Signer::upload_part_copy`]. A service can answer 200 and report an error in
/// the body; only a copy result counts.
pub fn parse_copy_part(response: &Response) -> Result<String> {
    if !(200..=299).contains(&response.status) {
        return Err(Error::Service(response.status));
    }
    let text = std::str::from_utf8(&response.body).map_err(|_| Error::BadAnswer)?;
    let options = ParsingOptions { nodes_limit: 64, ..ParsingOptions::default() };
    let document = Document::parse_with_options(text, options).map_err(|_| Error::BadAnswer)?;
    let root = document.root_element();
    if root.tag_name().name() != "CopyPartResult" {
        return Err(Error::BadAnswer);
    }
    let etag = root.children().find(|n| n.tag_name().name() == "ETag").and_then(|n| n.text());
    etag.filter(|etag| valid_etag(etag)).map(str::to_owned).ok_or(Error::BadAnswer)
}

/// Checks the completion answer, including an XML error returned with HTTP 200.
pub fn parse_multipart_complete(response: &Response) -> Result<()> {
    let doc = document(response)?;
    root(&doc, "CompleteMultipartUploadResult")?;
    Ok(())
}

impl<T: Transport> S3<T> {
    /// Writes the data in parts and verifies the service's part list before completing the upload.
    /// After obtaining the upload ID, a failed step triggers a best-effort abort and preserves the original error.
    pub async fn write_multipart(&self, path: &str, data: &[u8]) -> Result<()> {
        let key = self.key(path)?;
        let plan = MultipartPlan::for_size(data.len() as u64)?;
        let part_size = usize::try_from(plan.part_size()).map_err(|_| Error::TooLarge)?;
        let request = self.signer.start_multipart(&key, STEP)?;
        let response = self.transport.send(&request, &[], XML_LIMIT).await?;
        let id = parse_upload_id(&response)?;
        let result = self.write_parts(&key, &id, data, part_size, plan).await;
        if result.is_err()
            && let Ok(abort) = self.signer.abort_multipart(&key, &id, STEP)
        {
            let _ = self.transport.send(&abort, &[], XML_LIMIT).await;
        }
        result
    }

    async fn write_parts(&self, key: &str, id: &str, mut data: &[u8], part_size: usize, plan: MultipartPlan) -> Result<()> {
        for number in MIN_PART_NUMBER..=plan.part_count() {
            let (part, rest) = data.split_at(part_size.min(data.len()));
            let request = self.signer.upload_part(key, id, number, part.len() as u64, STEP)?;
            success(self.transport.send(&request, part, XML_LIMIT).await?)?;
            data = rest;
        }
        self.signer.finish_multipart(&self.transport, key, id, plan).await
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "multipart_tests.rs"]
mod tests;
