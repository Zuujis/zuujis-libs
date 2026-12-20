//! Feature-gated protocol client. No token store, implicit retries or socket listener.
use crate::{Discovery, ErrorBody, Secret, account::Account, signin::*};
use serde::{Serialize, de::DeserializeOwned};
use std::collections::BTreeMap;
use std::fmt;
use url::Url;

#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
mod native;
mod storage;
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub use native::Native;
#[cfg(all(feature = "wasm", target_arch = "wasm32"))]
mod browser;
#[cfg(all(feature = "wasm", target_arch = "wasm32"))]
pub use browser::Browser;

const ORIGIN: &str = "https://zuujis.com";
const BODY_LIMIT: usize = 65536;
const RESPONSE_LIMIT: u64 = 8 * 1024 * 1024;

/// Failure details are available for programmatic use. Formatting omits wire values.
pub enum Error {
    /// Input broke a contract rule.
    Invalid,
    /// Body exceeded its limit.
    TooLarge,
    /// Network or TLS failure.
    Network,
    /// Unexpected response body.
    Protocol,
    /// Public API failure and optional Retry-After seconds.
    Api(u16, Box<ErrorBody>, Option<u64>),
    /// OAuth failure and optional Retry-After seconds.
    OAuth(u16, OAuthError, Option<u64>),
    /// Storage rejected a signed step (including a 412 write conflict).
    Storage(u16),
    /// Signed step expired.
    Expired,
}

impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Api(s, ..) => write!(f, "API error ({s})"),
            Self::OAuth(s, ..) => write!(f, "OAuth error ({s})"),
            Self::Storage(s) => write!(f, "storage error ({s})"),
            Self::Expired => f.write_str("signed step expired"),
            Self::Invalid => f.write_str("invalid request"),
            Self::TooLarge => f.write_str("size limit exceeded"),
            Self::Network => f.write_str("transport failed"),
            Self::Protocol => f.write_str("invalid response"),
        }
    }
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}
impl std::error::Error for Error {}

/// Bounded HTTP exchange for a transport. Fields may contain credentials.
pub struct Request<'a> {
    /// HTTP verb.
    pub method: &'a str,
    /// Exact destination.
    pub url: &'a str,
    /// Complete application headers.
    pub headers: BTreeMap<String, String>,
    /// Outgoing bytes.
    pub body: &'a [u8],
    pub(crate) signed: bool,
    /// Maximum successful response length.
    pub limit: u64,
}

impl Request<'_> {
    /// Whether this is a credential-isolated storage transfer. Its error body is never needed.
    pub fn is_signed_step(&self) -> bool {
        self.signed
    }
}

/// HTTP reply, including non-success statuses.
pub struct Response {
    /// Status code.
    pub status: u16,
    /// Optional Retry-After delay in seconds.
    pub retry_after: Option<u64>,
    /// Bounded response bytes.
    pub body: Vec<u8>,
}

/// Implementations must omit ambient credentials, disable redirects and respect the response limit.
pub trait Transport {
    /// Send exactly once. Bodies and request targets are sensitive.
    fn send(&self, request: Request<'_>) -> impl Future<Output = Result<Response, Error>>;
}

/// A client with a fixed API origin. It holds no tokens between calls.
pub struct Client<T> {
    transport: T,
    user_agent: String,
}

/// Freshly issued tokens awaiting durable storage.
pub struct PendingTokens(TokenResponse);
impl PendingTokens {
    /// Save the rotated credential before releasing access. On a save failure the caller may retry.
    pub fn save<E>(&self, persist: impl FnOnce(&Secret) -> Result<(), E>) -> Result<&TokenResponse, E> {
        persist(&self.0.refresh_token)?;
        Ok(&self.0)
    }
}

fn valid_redirect(uri: &str) -> bool {
    let Some(port) = uri.strip_prefix("http://127.0.0.1:").and_then(|s| s.strip_suffix("/callback")) else {
        return false;
    };
    port.parse::<std::num::NonZeroU16>().is_ok_and(|p| p.to_string() == port)
}

impl<T: Transport> Client<T> {
    /// Construct an app/version (os; arch) identity. Pass the device OS and architecture on the web.
    pub fn new(transport: T, app: &str, version: &str, os: &str, arch: &str) -> Result<Self, Error> {
        for component in [app, version, os, arch] {
            if component.is_empty() || !component.bytes().all(|b| b.is_ascii_alphanumeric() || b"._+-".contains(&b)) {
                return Err(Error::Invalid);
            }
        }
        Ok(Self { transport, user_agent: format!("{app}/{version} ({os}; {arch})") })
    }

    async fn call(&self, method: &str, path: &str, access: Option<&Secret>, body: &[u8]) -> Result<Vec<u8>, Error> {
        if body.len() > BODY_LIMIT {
            return Err(Error::TooLarge);
        }
        let oauth = path.starts_with("/oauth/");
        let mut headers = BTreeMap::from([("User-Agent".into(), self.user_agent.clone())]);
        if let Some(token) = access {
            headers.insert("Authorization".into(), format!("Bearer {}", token.expose()));
        }
        if !body.is_empty() {
            let mime = if oauth { "application/x-www-form-urlencoded" } else { "application/json" };
            headers.insert("Content-Type".into(), mime.into());
        }
        let url = format!("{ORIGIN}{path}");
        let response = self
            .transport
            .send(Request { method, url: &url, headers, body, signed: false, limit: RESPONSE_LIMIT })
            .await?;
        if (200..300).contains(&response.status) {
            return Ok(response.body);
        }
        let status = response.status;
        let delay = response.retry_after;
        if oauth {
            Err(Error::OAuth(status, decode(&response.body)?, delay))
        } else {
            Err(Error::Api(status, Box::new(decode(&response.body)?), delay))
        }
    }

    /// Discover API areas without credentials.
    pub async fn discover(&self) -> Result<Discovery, Error> {
        decode(&self.call("GET", "/api/v1", None, &[]).await?)
    }

    /// System-browser destination for a pending authorization.
    pub fn authorization_url(&self, query: &AuthorizeRequest) -> Result<Secret, Error> {
        if !valid_redirect(&query.redirect_uri) {
            return Err(Error::Invalid);
        }
        Ok(Secret::new(format!("{ORIGIN}/oauth/authorize?{}", form(query)?)))
    }

    /// Start device sign-in.
    pub async fn device(&self, request: &DeviceRequest) -> Result<DeviceCode, Error> {
        decode(&self.call("POST", "/oauth/device", None, form(request)?.as_bytes()).await?)
    }

    /// Exchange a callback code, poll a device code once, or rotate a refresh token.
    /// Serialize refreshes per sign-in. For device polling, honor interval, slow_down and expiry.
    pub async fn token(&self, request: &TokenRequest) -> Result<PendingTokens, Error> {
        if let TokenRequest::AuthorizationCode { redirect_uri, .. } = request
            && !valid_redirect(redirect_uri)
        {
            return Err(Error::Invalid);
        }
        let tokens: TokenResponse = decode(&self.call("POST", "/oauth/token", None, form(request)?.as_bytes()).await?)?;
        if !tokens.token_type.eq_ignore_ascii_case("bearer")
            || tokens.refresh_token.expose().is_empty()
            || tokens.access_token.expose().is_empty()
        {
            return Err(Error::Protocol);
        }
        Ok(PendingTokens(tokens))
    }

    /// Revoke either credential.
    pub async fn revoke(&self, request: &RevokeRequest) -> Result<(), Error> {
        self.call("POST", "/oauth/revoke", None, form(request)?.as_bytes()).await?;
        Ok(())
    }

    /// Read the account profile.
    pub async fn account(&self, access: &Secret) -> Result<Account, Error> {
        decode(&self.call("GET", "/api/v1/account", Some(access), &[]).await?)
    }
}

fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, Error> {
    serde_json::from_slice(bytes).map_err(|_| Error::Protocol)
}

fn form<T: Serialize>(value: &T) -> Result<String, Error> {
    serde_urlencoded::to_string(value).map_err(|_| Error::Invalid)
}
