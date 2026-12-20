//! Sends signed requests with ureq and rustls. Each call blocks until it is done, so it works with
//! [`ready`](crate::ready) and needs no async runtime.

use std::time::Duration;

use ureq::{Agent, http::Request};

use crate::{
    Error, Result,
    s3::{Response, SignedRequest, Transport},
};

/// The device's HTTP client: HTTPS only, no redirects.
#[derive(Clone, Debug)]
pub struct Http {
    agent: Agent,
}

impl Default for Http {
    fn default() -> Self {
        let config = Agent::config_builder()
            .https_only(true)
            .max_redirects(0)
            .max_redirects_will_error(false)
            .http_status_as_error(false)
            .timeout_connect(Some(Duration::from_secs(20)))
            .timeout_global(Some(Duration::from_secs(600)))
            .build();
        Self { agent: config.into() }
    }
}

impl Transport for Http {
    async fn send(&self, request: &SignedRequest, body: &[u8], limit: u64) -> Result<Response> {
        let mut builder = Request::builder().method(request.method.as_str()).uri(&request.url);
        for (name, value) in &request.headers {
            builder = builder.header(name, value);
        }
        // The errors are dropped: they can quote the signed link.
        let sent = if matches!(request.method.as_str(), "PUT" | "POST") {
            self.agent.run(builder.body(body).map_err(|_| Error::Network)?)
        } else {
            self.agent.run(builder.body(()).map_err(|_| Error::Network)?)
        };
        let mut response = sent.map_err(|_| Error::Network)?;
        let status = response.status().as_u16();
        if request.method == "HEAD" {
            return Ok(Response { status, body: Vec::new() });
        }
        let success = (200..300).contains(&status);
        // An error page is not the file, so it is not read and not counted against the file's limit.
        if !success {
            return Ok(Response { status, body: Vec::new() });
        }
        let read = response.body_mut().with_config().limit(limit.saturating_add(1)).read_to_vec();
        let body = match read {
            Ok(body) if body.len() as u64 <= limit => body,
            Ok(_) | Err(ureq::Error::BodyExceedsLimit(_)) => return Err(Error::TooLarge),
            Err(_) => return Err(Error::Network),
        };
        Ok(Response { status, body })
    }
}
