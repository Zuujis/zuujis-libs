//! Browser fetch from a page or worker.
use js_sys::{Function, Promise, Reflect, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    ReadableStreamDefaultReader, Request as WebRequest, RequestCache, RequestCredentials, RequestInit, RequestRedirect,
};

use super::{Error, Request, Response, Transport};

/// Browser fetch transport.
#[derive(Default, Clone, Copy)]
pub struct Browser;

fn network<E>(_: E) -> Error {
    Error::Network
}

async fn read_body(answer: &web_sys::Response, limit: u64) -> Result<Vec<u8>, Error> {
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

impl Transport for Browser {
    async fn send(&self, request: Request<'_>) -> Result<Response, Error> {
        if !request.url.starts_with("https://") {
            return Err(Error::Invalid);
        }
        let init = RequestInit::new();
        init.set_method(request.method);
        init.set_redirect(RequestRedirect::Error);
        init.set_referrer_policy(web_sys::ReferrerPolicy::NoReferrer);
        init.set_credentials(RequestCredentials::Omit);
        init.set_cache(RequestCache::NoStore);
        init.set_signal(Some(&web_sys::AbortSignal::timeout_with_u32(300_000)));
        if matches!(request.method, "PUT" | "POST") {
            init.set_body(&Uint8Array::from(request.body));
        }
        let outgoing = WebRequest::new_with_str_and_init(request.url, &init).map_err(network)?;
        for (name, value) in &request.headers {
            // Fetch computes Content-Length itself for byte-array bodies.
            if request.signed && name.eq_ignore_ascii_case("content-length") {
                continue;
            }
            outgoing.headers().set(name, value).map_err(network)?;
            if request.signed && outgoing.headers().get(name).map_err(network)?.as_ref() != Some(value) {
                return Err(Error::Invalid);
            }
        }
        let global = js_sys::global();
        let fetch = Reflect::get(&global, &JsValue::from_str("fetch")).map_err(network)?;
        let promise = fetch.dyn_into::<Function>().map_err(network)?.call1(&global, &outgoing).map_err(network)?;
        let answer: web_sys::Response =
            JsFuture::from(Promise::from(promise)).await.map_err(network)?.dyn_into().map_err(network)?;
        let status = answer.status();
        let retry_after = answer.headers().get("retry-after").map_err(network)?.and_then(|v| v.parse().ok());
        let body = if request.signed && !answer.ok() {
            if let Some(stream) = answer.body() {
                let _ = JsFuture::from(stream.cancel()).await;
            }
            Vec::new()
        } else {
            read_body(&answer, request.limit).await?
        };
        Ok(Response { status, retry_after, body })
    }
}
