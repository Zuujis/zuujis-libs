//! Offline protocol exchanges at the HTTP boundary.
#![forbid(unsafe_code)]
#![cfg(feature = "client")]

use serde_json::{Value, json};
use std::{
    cell::RefCell,
    collections::VecDeque,
    future::Future,
    pin::pin,
    task::{Context, Poll, Waker},
};
use zuujis_api::{ErrorCode, Secret, client::*, signin::*, storage::*};

struct Exchange {
    method: &'static str,
    path: &'static str,
    status: u16,
    response: Value,
}

impl Exchange {
    fn new(method: &'static str, path: &'static str, response: Value) -> Self {
        Self { method, path, response, status: 200 }
    }
}

struct Fake(RefCell<VecDeque<Exchange>>);

impl Transport for &Fake {
    async fn send(&self, request: Request<'_>) -> Result<Response, Error> {
        let exchange = self.0.borrow_mut().pop_front().expect("unexpected request");
        assert_eq!(request.method, exchange.method);
        if let Some(path) = request.url.strip_prefix("https://zuujis.com") {
            assert_eq!(path, exchange.path);
            assert_eq!(request.headers["User-Agent"], "example/1 (os; arch)");
            if path.starts_with("/oauth/") {
                assert!(!request.headers.contains_key("Authorization"));
                assert_eq!(request.headers["Content-Type"], "application/x-www-form-urlencoded");
                let form: TokenRequest = serde_urlencoded::from_bytes(request.body).expect("token request form");
                assert!(
                    matches!(form, TokenRequest::RefreshToken { refresh_token, .. } if refresh_token.expose() == "old")
                );
            } else {
                assert_eq!(request.headers["Authorization"], "Bearer sample");
            }
            if path.ends_with("/finish") {
                assert_eq!(request.body, b"{}");
            }
            if path.ends_with("/parts") {
                assert_eq!(serde_json::from_slice::<Value>(request.body).expect("JSON"), json!({"numbers":[2]}));
            }
        } else {
            assert!(request.is_signed_step());
            assert_eq!(request.url, exchange.path);
            assert!(
                !request
                    .headers
                    .keys()
                    .any(|k| k.eq_ignore_ascii_case("Authorization") || k.eq_ignore_ascii_case("Cookie"))
            );
            assert_eq!(request.headers["if-none-match"], "*");
            assert_eq!(request.body, b"123");
        }
        Ok(Response {
            status: exchange.status,
            retry_after: Some(17),
            body: serde_json::to_vec(&exchange.response).expect("fixture"),
        })
    }
}

fn run<F: Future>(future: F) -> F::Output {
    match pin!(future).as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("the fake never waits for I/O"),
    }
}

fn exercise(exchanges: Vec<Exchange>, test: impl FnOnce(Client<&Fake>)) {
    let fake = Fake(RefCell::new(exchanges.into()));
    test(Client::new(&fake, "example", "1", "os", "arch").expect("identity"));
    assert!(fake.0.borrow().is_empty());
}

#[test]
fn refresh_rotation_and_oauth_failure() {
    let tokens = json!({"access_token":"sample","refresh_token":"new","scope":"storage:read","token_type":"Bearer","expires_in":900});
    let mut failure = Exchange::new("POST", "/oauth/token", json!({"error":"invalid_grant","error_description":"old"}));
    failure.status = 400;
    exercise(vec![Exchange::new("POST", "/oauth/token", tokens), failure], |client| {
        run(async {
            let request =
                TokenRequest::RefreshToken { client_id: ClientId::ZuujisOther, refresh_token: Secret::new("old") };
            let pending = client.token(&request).await.expect("rotated");
            assert!(pending.save(|_| Err(())).is_err());
            let mut stored = String::new();
            let issued = pending
                .save(|refresh| {
                    stored = refresh.expose().into();
                    Ok::<_, ()>(())
                })
                .expect("saved");
            assert_eq!(stored, "new");
            assert_eq!(issued.access_token.expose(), "sample");
            let Err(error) = client.token(&request).await else { panic!("expected invalid_grant") };
            assert!(!format!("{error:?}").contains("old"));
            assert!(matches!(error, Error::OAuth(400, e, _) if e.error == OAuthCode::InvalidGrant));
        })
    });
}

#[test]
fn paging_and_api_errors() {
    let mut pause =
        Exchange::new("GET", "/api/v1/storage/connections", json!({"error":{"code":"paused","message":"sample"}}));
    pause.status = 403;
    exercise(
        vec![
            Exchange::new(
                "GET",
                "/api/v1/storage/connections/c/items?folder=p%2F&limit=1",
                json!({"items":[],"cursor":"+&"}),
            ),
            Exchange::new(
                "GET",
                "/api/v1/storage/connections/c/items?folder=p%2F&cursor=%2B%26&limit=1",
                json!({"items":[],"cursor":null}),
            ),
            pause,
        ],
        |client| {
            run(async {
                let token = Secret::new("sample");
                let mut query = ListRequest {
                    folder: Some(Path::try_from("p/".to_owned()).expect("folder")),
                    limit: Some(1),
                    cursor: None,
                };
                let page = client.items(&token, "c", &query).await.expect("first page");
                assert!(page.items.is_empty());
                query.cursor = page.cursor;
                assert!(client.items(&token, "c", &query).await.expect("second page").cursor.is_none());
                assert!(
                    matches!(client.connections(&token).await, Err(Error::Api(403, e, Some(17))) if e.error.code == ErrorCode::Paused)
                );
            })
        },
    );
}

#[test]
fn upload_steps_and_credential_isolation() {
    let step = json!({"url":"https://storage.example/file?signature=example","method":"PUT","headers":{"If-None-Match":"*"},
        "expires_at":"2099-01-01T00:00:00Z"});
    let item = json!({"path":"p","name":"p","kind":"file","size":3,"version":"v"});
    let upload = json!({"upload":"u","parts":2,"part_size":128_000_000,"expires_at":"2099-01-02T00:00:00Z"});
    let status = json!({"upload":"u","path":"p","size":128_000_003,"part_size":128_000_000,"parts":2,"received":[1],"expires_at":"2099-01-02T00:00:00Z"});
    exercise(
        vec![
            Exchange::new("POST", "/api/v1/storage/connections/c/upload", json!({"request":step})),
            Exchange::new("PUT", "https://storage.example/file?signature=example", Value::Null),
            Exchange::new("GET", "/api/v1/storage/connections/c/item?path=p", item),
            Exchange::new("POST", "/api/v1/storage/connections/c/uploads", upload),
            Exchange::new("GET", "/api/v1/storage/connections/c/uploads/u", status),
            Exchange::new(
                "POST",
                "/api/v1/storage/connections/c/uploads/u/parts",
                json!({"parts":[{"number":2,"size":3,"request":step}]}),
            ),
            Exchange::new("PUT", "https://storage.example/file?signature=example", Value::Null),
            Exchange::new(
                "POST",
                "/api/v1/storage/connections/c/uploads/u/finish",
                json!({"path":"p","name":"p","kind":"file","size":128_000_003,"version":"v2"}),
            ),
            Exchange::new("DELETE", "/api/v1/storage/connections/c/uploads/unfinished", Value::Null),
        ],
        |client| {
            run(async {
                let token = Secret::new("sample");
                let path = Path::try_from("p".to_owned()).expect("file");
                let mut req = UploadRequest { path: path.clone(), size: 3, replaces: None };
                let single = client.upload(&token, "c", &req).await.expect("single");
                client.signed(&single.request, b"123", None, 32).await.expect("put");
                client.item(&token, "c", &PathRequest { path }).await.expect("read version");
                req.size = 128_000_003;
                let upload = client.start_upload(&token, "c", &req).await.expect("multipart").upload;
                let status = client.upload_status(&token, "c", &upload).await.expect("resume");
                assert_eq!(status.received, [1]);
                let parts =
                    client.parts(&token, "c", &upload, &PartsRequest { numbers: vec![2] }).await.expect("parts");
                client.signed(&parts.parts[0].request, b"123", None, 32).await.expect("put part");
                client.finish_upload(&token, "c", &upload).await.expect("finish");
                client.abandon_upload(&token, "c", "unfinished").await.expect("abandon");
            })
        },
    );
}

#[test]
fn refuse_before_transport() {
    exercise(vec![], |client| {
        run(async {
            let token = Secret::new("sample");
            let path = Path::try_from("file".to_owned()).expect("file");
            let req = PathRequest { path: path.clone() };
            assert!(client.folder(&token, "c", &req).await.is_err());
            assert!(client.item(&token, "..", &req).await.is_err());
            assert!(
                client
                    .delete(&token, "c", &DeleteRequest { path, version: None, recursive: None, next: None })
                    .await
                    .is_err()
            );
            let mut step: SignedStep =
                serde_json::from_value(json!({"method":"PUT","url":"https://storage.example/?example",
            "headers":{"aUtHoRiZaTiOn":"sample"},"expires_at":"2099-01-01T00:00:00Z"}))
                .expect("step");
            assert!(client.signed(&step, &[], None, 1).await.is_err());
            step.headers.clear();
            step.url = Secret::new("http://storage.example/?example");
            assert!(client.signed(&step, &[], None, 1).await.is_err());
            assert_eq!(format!("{:?}", step.url), "[redacted]");
        })
    });
}
