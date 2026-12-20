use std::{cell::RefCell, collections::{BTreeMap, VecDeque}};

use percent_encoding::percent_decode_str;
use url::Url;

use super::*;
use crate::{ready, s3::Settings};

const KEY: &str = "café score/a +?#%&=.txt";
const ID: &str = "opaque+/= &partNumber=7#%";
const FIRST_ETAG: &str = "&quot;one&amp;&lt;tag&gt;&quot;";
const COMPLETE: &str = " \n<?xml version=\"1.0\"?><CompleteMultipartUploadResult/>";
const START: &str = "<InitiateMultipartUploadResult><UploadId>opaque+/= &amp;partNumber=7#%</UploadId></InitiateMultipartUploadResult>";

fn signer() -> Signer {
    Signer::new(Settings {
        endpoint: "https://s3.example.com",
        bucket: "my-bucket",
        region: "auto",
        key_id: "example-key-id",
        secret: "not-a-real-secret-key",
    }).unwrap()
}

fn response(status: u16, body: impl Into<Vec<u8>>) -> Response {
    Response { status, body: body.into() }
}

fn part(number: u16, size: u64, etag: &str) -> String {
    format!("<Part><PartNumber>{number}</PartNumber><Size>{size}</Size><ETag>{etag}</ETag></Part>")
}

fn page(parts: &str, marker: Option<u16>) -> String {
    let paging = match marker {
        Some(marker) => format!("<IsTruncated>true</IsTruncated><NextPartNumberMarker>{marker}</NextPartNumberMarker>"),
        None => "<IsTruncated>false</IsTruncated>".to_owned(),
    };
    format!("<ListPartsResult xmlns=\"{S3_XML_NS}\">{paging}{parts}</ListPartsResult>")
}

fn part_pair() -> String {
    format!("{}{}", part(1, MIN_PART_SIZE, FIRST_ETAG), part(2, 1, "\"two\""))
}

fn check_url(request: &SignedRequest, key: &str, expected: &[(&str, &str)]) {
    let url = Url::parse(&request.url).unwrap();
    assert_eq!(url.host_str(), Some("s3.example.com"));
    assert_eq!(percent_decode_str(url.path()).decode_utf8().unwrap(), format!("/my-bucket/{key}"));
    let query: BTreeMap<_, _> = url.query_pairs().into_owned().filter(|(key, _)| !key.starts_with("X-Amz-")).collect();
    let expected: BTreeMap<_, _> = expected.iter().map(|&(name, value)| (name.to_owned(), value.to_owned())).collect();
    assert_eq!(query, expected);
}

struct Step<'a> {
    method: &'a str,
    query: &'a [(&'a str, &'a str)],
    size: usize,
    reply: Result<Response>,
}

struct Fake<'a> {
    key: &'a str,
    steps: RefCell<VecDeque<Step<'a>>>,
    completed: RefCell<Option<String>>,
}

impl<'a> Fake<'a> {
    fn new(key: &'a str, steps: impl IntoIterator<Item = Step<'a>>) -> Self {
        Self { key, steps: RefCell::new(steps.into_iter().collect()), completed: RefCell::new(None) }
    }
}

impl Transport for Fake<'_> {
    async fn send(&self, request: &SignedRequest, body: &[u8], limit: u64) -> Result<Response> {
        let step = self.steps.borrow_mut().pop_front().unwrap();
        assert_eq!(request.method, step.method);
        assert_eq!(body.len(), step.size);
        assert_eq!(limit, XML_LIMIT);
        check_url(request, self.key, step.query);
        if request.method == "POST" && !body.is_empty() {
            assert_eq!(request.headers, [("content-type".to_owned(), "application/xml".to_owned())]);
            self.completed.replace(Some(std::str::from_utf8(body).unwrap().to_owned()));
        }
        step.reply
    }
}

const START_QUERY: &[(&str, &str)] = &[("uploads", "1")];
const ID_QUERY: &[(&str, &str)] = &[("uploadId", ID)];
const FIRST_PART: &[(&str, &str)] = &[("uploadId", ID), ("partNumber", "1")];
const SECOND_PART: &[(&str, &str)] = &[("uploadId", ID), ("partNumber", "2")];
const LIST_QUERY: &[(&str, &str)] = &[("uploadId", ID), ("max-parts", "1000")];
const NEXT_LIST: &[(&str, &str)] = &[("uploadId", ID), ("max-parts", "1000"), ("part-number-marker", "1")];
const EXPECTED_BODY: &str = concat!(
    "<CompleteMultipartUpload><Part><PartNumber>1</PartNumber><ETag>\"one&amp;&lt;tag&gt;\"</ETag></Part>",
    "<Part><PartNumber>2</PartNumber><ETag>\"two\"</ETag></Part></CompleteMultipartUpload>",
);

fn start() -> Step<'static> {
    Step { method: "POST", query: START_QUERY, size: 0, reply: Ok(response(200, START)) }
}

fn complete(xml: &str) -> Step<'_> {
    Step { method: "POST", query: ID_QUERY, size: EXPECTED_BODY.len(), reply: Ok(response(200, xml)) }
}

fn abort() -> Step<'static> {
    Step { method: "DELETE", query: ID_QUERY, size: 0, reply: Err(Error::Network) }
}

fn write_before_complete() -> [Step<'static>; 4] {
    [
        start(),
        Step { method: "PUT", query: FIRST_PART, size: MIN_PART_SIZE as usize, reply: Ok(response(200, "")) },
        Step { method: "PUT", query: SECOND_PART, size: 1, reply: Ok(response(200, "")) },
        Step { method: "GET", query: LIST_QUERY, size: 0, reply: Ok(response(200, page(&part_pair(), None))) },
    ]
}

#[test]
fn multipart_write_uses_service_etags() {
    let key = format!("prefix/{KEY}");
    let fake = Fake::new(&key, write_before_complete().into_iter().chain([complete(COMPLETE)]));
    let storage = S3::new(signer(), "prefix", fake).unwrap();
    let bytes = vec![42; MIN_PART_SIZE as usize + 1];
    assert_eq!(ready(storage.write_multipart(KEY, &bytes)), Some(Ok(())));
    assert!(storage.transport.steps.borrow().is_empty());
    assert_eq!(storage.transport.completed.borrow().as_deref(), Some(EXPECTED_BODY));
}

#[test]
fn multipart_failed_part_aborts_and_preserves_the_error() {
    let fail = Step { method: "PUT", query: FIRST_PART, size: 1, reply: Ok(response(503, "")) };
    let fake = Fake::new(KEY, [start(), fail, abort()]);
    let storage = S3::new(signer(), "", fake).unwrap();
    assert_eq!(ready(storage.write_multipart(KEY, b"x")), Some(Err(Error::Service(503))));
    assert!(storage.transport.steps.borrow().is_empty());
}

#[test]
fn multipart_http_200_error_aborts() {
    let error = complete(" \n<Error><Code>InternalError</Code><Message>CompleteMultipartUploadResult</Message></Error>");
    let fake = Fake::new(KEY, write_before_complete().into_iter().chain([error, abort()]));
    let storage = S3::new(signer(), "", fake).unwrap();
    let bytes = vec![0; MIN_PART_SIZE as usize + 1];
    assert_eq!(ready(storage.write_multipart(KEY, &bytes)), Some(Err(Error::BadAnswer)));
    assert!(storage.transport.steps.borrow().is_empty());
}

#[test]
fn multipart_finishing_pages_and_checks_plan() {
    let first = || Step {
        method: "GET", query: LIST_QUERY, size: 0, reply: Ok(response(200, page(&part(1, MIN_PART_SIZE, FIRST_ETAG), Some(1)))),
    };
    let next = |number, size| Step {
        method: "GET", query: NEXT_LIST, size: 0, reply: Ok(response(200, page(&part(number, size, "\"two\""), None))),
    };
    let plan = MultipartPlan::for_size(MIN_PART_SIZE + 1).unwrap();
    let signer = signer();
    let fake = Fake::new(KEY, [first(), next(2, 1), complete(COMPLETE)]);
    assert_eq!(ready(signer.finish_multipart(&fake, KEY, ID, plan)), Some(Ok(())));
    assert!(fake.steps.borrow().is_empty());
    assert_eq!(fake.completed.borrow().as_deref(), Some(EXPECTED_BODY));

    for (number, size) in [(1, 1), (2, 2), (3, 1)] {
        let fake = Fake::new(KEY, [first(), next(number, size)]);
        assert_eq!(ready(signer.finish_multipart(&fake, KEY, ID, plan)), Some(Err(Error::BadAnswer)));
        assert!(fake.steps.borrow().is_empty());
    }
}

#[test]
fn multipart_rejects_hostile_and_oversized_xml() {
    let dtd = "<!DOCTYPE ListPartsResult [<!ENTITY e SYSTEM 'file:///example'>]><ListPartsResult>&e;</ListPartsResult>";
    assert_eq!(parse_parts(&response(200, dtd)), Err(Error::BadAnswer));
    assert_eq!(parse_parts(&response(200, vec![b' '; XML_LIMIT as usize + 1])), Err(Error::TooLarge));
    let nodes = "<x/>".repeat(32_768);
    assert_eq!(parse_parts(&response(200, page(&nodes, None))), Err(Error::TooLarge));
    let mut parts = String::new();
    for number in 1..=PAGE_PARTS + 1 {
        parts += &part(number, 1, "etag");
    }
    assert_eq!(parse_parts(&response(200, page(&parts, None))), Err(Error::TooLarge));
    for parts in [part(0, 1, "etag"), part(1, 1, "<x/>"), part(1, 1, "&#xA;"), part(1, 1, "x").repeat(2)] {
        assert_eq!(parse_parts(&response(200, page(&parts, None))), Err(Error::BadAnswer));
    }
    assert_eq!(parse_parts(&response(200, page(&part(1, MAX_PART_SIZE + 1, "etag"), None))), Err(Error::TooLarge));
    assert_eq!(parse_parts(&response(200, page("", Some(1)))), Err(Error::BadAnswer));
    assert_eq!(parse_parts(&response(200, page(&part(1, 1, "x"), Some(2)))), Err(Error::BadAnswer));
    assert_eq!(parse_upload_id(&response(200, START)), Ok(ID.to_owned()));
    let duplicate = "<InitiateMultipartUploadResult><UploadId>a</UploadId><UploadId>b</UploadId></InitiateMultipartUploadResult>";
    assert_eq!(parse_upload_id(&response(200, duplicate)), Err(Error::BadAnswer));
}

#[test]
fn multipart_limits_and_part_size_edges() {
    let boundary = MIN_PART_SIZE * u64::from(MAX_PARTS);
    assert_eq!(pick_part_size(0), Ok(MIN_PART_SIZE));
    assert_eq!(pick_part_size(boundary), Ok(MIN_PART_SIZE));
    assert_eq!(pick_part_size(boundary + 1), Ok(MIN_PART_SIZE + 1));
    let max = MultipartPlan::for_size(MAX_OBJECT_SIZE).unwrap();
    assert_eq!(max.part_count(), MAX_PARTS);
    assert!(max.part_size() <= MAX_PART_SIZE);
    let last = MAX_OBJECT_SIZE - u64::from(MAX_PARTS - 1) * max.part_size();
    assert_eq!(max.part_len(MAX_PARTS), Some(last));
    assert_eq!(max.part_len(0), None);
    assert_eq!(max.part_len(MAX_PARTS + 1), None);
    assert_eq!(MultipartPlan::for_size(0).unwrap().part_len(1), Some(0));
    assert_eq!(MultipartPlan::new(1, 1).unwrap().part_len(1), Some(1));
    assert_eq!(MultipartPlan::new(MAX_PART_SIZE, MAX_PART_SIZE).unwrap().part_len(1), Some(MAX_PART_SIZE));
    assert_eq!(pick_part_size(MAX_OBJECT_SIZE + 1), Err(Error::TooLarge));
    assert_eq!(MultipartPlan::new(1, MAX_PART_SIZE + 1), Err(Error::TooLarge));
    assert_eq!(MultipartPlan::new(boundary + 1, MIN_PART_SIZE), Err(Error::TooLarge));
    assert!(MultipartPlan::new(MIN_PART_SIZE, MIN_PART_SIZE - 1).is_err());
    assert!(MultipartPlan::new(0, 0).is_err());
}

#[test]
fn multipart_links_keep_object_and_query() {
    let signer = signer();
    let ttl = Duration::from_secs(60);
    check_url(&signer.start_multipart(KEY, ttl).unwrap(), KEY, START_QUERY);
    check_url(&signer.list_parts(KEY, ID, Some(1), ttl).unwrap(), KEY, NEXT_LIST);
    check_url(&signer.complete_multipart(KEY, ID, ttl).unwrap(), KEY, ID_QUERY);
    check_url(&signer.abort_multipart(KEY, ID, ttl).unwrap(), KEY, ID_QUERY);
    let request = signer.upload_part(KEY, ID, MAX_PARTS, 7, ttl).unwrap();
    check_url(&request, KEY, &[("uploadId", ID), ("partNumber", "10000")]);
    let query = [("uploadId", ID), ("partNumber", "10000")];
    for suffix in ["&uploadId=another", "&%75ploadId=another", "&partNumber=2", "&versionId=another", "#fragment"] {
        let url = Url::parse(&format!("{}{suffix}", request.url)).unwrap();
        assert!(signer.checked("PUT", KEY, url, vec![], query).is_err());
    }
    let raw_plus = Url::parse(&request.url.replace("%2B", "+")).unwrap();
    assert!(signer.checked("PUT", KEY, raw_plus, vec![], query).is_err());
    assert!(signer.checked("PUT", KEY, Url::parse(&request.url).unwrap(), vec![], [("uploadId", ID)]).is_err());
    for id in ["", "bad\n", "bad\u{85}", &"x".repeat(MAX_UPLOAD_ID_BYTES + 1)] {
        assert!(signer.upload_part(KEY, id, 1, 7, ttl).is_err());
    }
    for number in [0, MAX_PARTS + 1] {
        assert!(signer.upload_part(KEY, ID, number, 7, ttl).is_err());
    }
    assert!(signer.start_multipart("../outside", ttl).is_err());
    assert!(signer.start_multipart(KEY, Duration::ZERO).is_err());
}

fn signed_header_names(request: &SignedRequest) -> String {
    let url = Url::parse(&request.url).unwrap();
    url.query_pairs().find(|(name, _)| name == "X-Amz-SignedHeaders").unwrap().1.into_owned()
}

fn header(name: &str, value: &str) -> (String, String) {
    (name.to_owned(), value.to_owned())
}

#[test]
fn writes_are_bound_to_a_size_and_what_is_there() {
    let signer = signer();
    let ttl = Duration::from_secs(60);
    let new = signer.put_if(KEY, 5, Expect::New, ttl).unwrap();
    assert_eq!(new.headers, [header("content-length", "5"), header("if-none-match", "*")]);
    assert_eq!(signed_header_names(&new), "content-length;host;if-none-match");
    let over = signer.put_if(KEY, 0, Expect::Version("\"abc-2\""), ttl).unwrap();
    assert_eq!(over.headers, [header("content-length", "0"), header("if-match", "\"abc-2\"")]);
    assert_eq!(signed_header_names(&over), "content-length;host;if-match");
    let part = signer.upload_part(KEY, ID, 1, 9, ttl).unwrap();
    assert_eq!(part.headers, [header("content-length", "9")]);
    assert_eq!(signed_header_names(&part), "content-length;host");
    for etag in ["", "a b", "a\r\nx-amz-acl: public-read", "é", &"x".repeat(257)] {
        assert_eq!(signer.put_if(KEY, 1, Expect::Version(etag), ttl).err(), Some(Error::BadName));
    }
    assert_eq!(signer.put_if(KEY, MAX_PART_SIZE + 1, Expect::New, ttl).err(), Some(Error::TooLarge));
    assert_eq!(signer.upload_part(KEY, ID, 1, MAX_PART_SIZE + 1, ttl).err(), Some(Error::TooLarge));
}

struct Finish {
    status: u16,
    header: (&'static str, &'static str),
}

impl Transport for Finish {
    async fn send(&self, request: &SignedRequest, _: &[u8], _: u64) -> Result<Response> {
        if request.method == "GET" {
            return Ok(response(200, page(&part(1, 1, "\"one\""), None)));
        }
        assert!(request.headers.contains(&header(self.header.0, self.header.1)));
        assert!(signed_header_names(request).contains(self.header.0));
        Ok(response(self.status, COMPLETE))
    }
}

#[test]
fn conditional_completion_reports_why_it_was_refused() {
    let signer = signer();
    let plan = MultipartPlan::for_size(1).unwrap();
    for (expect, sent, refused) in [
        (Expect::New, ("if-none-match", "*"), Error::Exists),
        (Expect::Version("\"old\""), ("if-match", "\"old\""), Error::Changed),
    ] {
        let done = Finish { status: 200, header: sent };
        assert_eq!(ready(signer.finish_multipart_if(&done, KEY, ID, plan, expect)), Some(Ok(())));
        let taken = Finish { status: 412, header: sent };
        assert_eq!(ready(signer.finish_multipart_if(&taken, KEY, ID, plan, expect)), Some(Err(refused)));
    }
}
