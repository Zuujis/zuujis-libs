//! Blocking native transport using rustls.
use super::{Error, Request, Response, Transport};
use std::time::Duration;
use ureq::Agent;

// Reject a consuming application's release-only override that would re-enable wire diagnostics.
const _: () = assert!((log::STATIC_MAX_LEVEL as usize) <= (log::LevelFilter::Info as usize));

/// Native transport. Calls block the current thread and need no async runtime.
#[derive(Clone)]
pub struct Native(ureq::config::Config);

impl Default for Native {
    fn default() -> Self {
        let config = Agent::config_builder()
            .https_only(true)
            .max_redirects(0)
            .max_redirects_will_error(false)
            .http_status_as_error(false)
            .timeout_connect(Some(Duration::from_secs(20)))
            .timeout_global(Some(Duration::from_secs(300)))
            .build();
        Self(config)
    }
}

impl Transport for Native {
    async fn send(&self, request: Request<'_>) -> Result<Response, Error> {
        // A new agent also isolates cookies if another crate enables ureq's cookie feature.
        let agent = Agent::new_with_config(self.0.clone());
        let mut builder = ureq::http::Request::builder().method(request.method).uri(request.url);
        for (name, value) in &request.headers {
            builder = builder.header(name, value);
        }
        let sent = if matches!(request.method, "POST" | "PUT") {
            agent.run(builder.body(request.body).map_err(|_| Error::Invalid)?)
        } else {
            agent.run(builder.body(()).map_err(|_| Error::Invalid)?)
        };
        let mut response = sent.map_err(|_| Error::Network)?;
        let status = response.status().as_u16();
        let retry_after = response.headers().get("retry-after").and_then(|v| v.to_str().ok()?.parse().ok());
        let body = if request.signed && !(200..300).contains(&status) {
            Vec::new()
        } else {
            response.body_mut().with_config().limit(request.limit).read_to_vec().map_err(|e| match e {
                ureq::Error::BodyExceedsLimit(_) => Error::TooLarge,
                _ => Error::Network,
            })?
        };
        Ok(Response { status, retry_after, body })
    }
}
