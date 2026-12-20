//! Sends signed requests with the browser's `fetch`, from a page or a worker. No cookies go along, redirects
//! are refused, and nothing is cached.

use js_sys::{Function, Promise, Reflect, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{ReadableStreamDefaultReader, Request, RequestCache, RequestCredentials, RequestInit, RequestRedirect};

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

async fn read_body(answer: &web_sys::Response, limit: u64) -> Result<Vec<u8>> {
    let Some(stream) = answer.body() else { return Ok(Vec::new()) };
    let reader = stream.get_reader().dyn_into::<ReadableStreamDefaultReader>().map_err(network)?;
    let mut body = Vec::new();
    loop {
        let chunk = JsFuture::from(reader.read()).await.map_err(network)?;
        let done = Reflect::get(&chunk, &JsValue::from_str("done")).map_err(network)?;
        if done.as_bool().ok_or(Error::Network)? {
            return Ok(body);
        }
        let value = Reflect::get(&chunk, &JsValue::from_str("value")).map_err(network)?;
        let bytes = value.dyn_into::<Uint8Array>().map_err(network)?;
        let count = bytes.length() as usize;
        let start = body.len();
        if (start as u64 + count as u64) > limit || body.try_reserve(count).is_err() {
            let _ = JsFuture::from(reader.cancel()).await;
            return Err(Error::TooLarge);
        }
        body.resize(start + count, 0);
        bytes.copy_to(&mut body[start..]);
    }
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
        if request.method == "PUT" || (request.method == "POST" && !body.is_empty()) {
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
        let body = read_body(&answer, limit).await?;
        Ok(Response { status, body })
    }
}
