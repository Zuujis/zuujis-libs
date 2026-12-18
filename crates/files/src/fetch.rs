//! Sends signed requests with the browser's `fetch`, from a page or a worker. No cookies go along, redirects
//! are refused, and nothing is cached.

use js_sys::{Function, Promise, Reflect, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Request, RequestCache, RequestCredentials, RequestInit, RequestRedirect};

use crate::{
    Error, Result,
    s3::{Response, SignedRequest, Transport},
};

/// The browser's HTTP client.
#[derive(Clone, Copy, Debug, Default)]
pub struct Http;

fn network<E>(_: E) -> Error {
    Error::Network
}

impl Transport for Http {
    async fn send(&self, request: &SignedRequest, body: &[u8], limit: u64) -> Result<Response> {
        if !request.url.starts_with("https://") {
            return Err(Error::Network);
        }
        let init = RequestInit::new();
        init.set_method(&request.method);
        init.set_redirect(RequestRedirect::Error);
        init.set_credentials(RequestCredentials::Omit);
        init.set_cache(RequestCache::NoStore);
        if request.method == "PUT" {
            init.set_body(&Uint8Array::from(body));
        }
        let outgoing = Request::new_with_str_and_init(&request.url, &init).map_err(network)?;
        for (name, value) in &request.headers {
            outgoing.headers().set(name, value).map_err(network)?;
        }
        let global = js_sys::global();
        let fetch = Reflect::get(&global, &JsValue::from_str("fetch")).map_err(network)?;
        let promise = fetch.dyn_into::<Function>().map_err(network)?.call1(&global, &outgoing).map_err(network)?;
        let answer = JsFuture::from(Promise::from(promise)).await.map_err(network)?;
        let answer: web_sys::Response = answer.dyn_into().map_err(network)?;
        let status = answer.status();
        if request.method == "HEAD" || !answer.ok() {
            return Ok(Response { status, body: Vec::new() });
        }
        let length = answer.headers().get("content-length").map_err(network)?;
        if length.and_then(|length| length.parse::<u64>().ok()).is_some_and(|length| length > limit) {
            return Err(Error::TooLarge);
        }
        let buffer = JsFuture::from(answer.array_buffer().map_err(network)?).await.map_err(network)?;
        let bytes = Uint8Array::new(&buffer);
        if u64::from(bytes.length()) > limit {
            return Err(Error::TooLarge);
        }
        Ok(Response { status, body: bytes.to_vec() })
    }
}
