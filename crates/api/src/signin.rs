//! OAuth wire types and optional PKCE helpers.
use crate::{Secret, open_enum};
use serde::{Deserialize, Serialize};

/// Authorization query for a public client.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuthorizeRequest {
    /// Authorization code flow.
    pub response_type: ResponseType,
    /// Public client label.
    pub client_id: ClientId,
    /// Loopback return address.
    pub redirect_uri: String,
    /// Requested scopes.
    pub scope: Scopes,
    /// Anti-forgery nonce.
    pub state: Secret,
    /// Base64url S256 challenge.
    pub code_challenge: String,
    /// PKCE method.
    pub code_challenge_method: ChallengeMethod,
}

/// Start device authorization.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeviceRequest {
    /// Public client label.
    pub client_id: ClientId,
    /// Requested scopes.
    pub scope: Scopes,
}

/// Device authorization and polling instructions.
#[derive(Serialize, Deserialize)]
pub struct DeviceCode {
    /// Secret for the polling device.
    pub device_code: Secret,
    /// Short code shown to the person.
    pub user_code: Secret,
    /// Where the person enters the code.
    pub verification_uri: String,
    /// Seconds to expiry.
    pub expires_in: u64,
    /// Minimum seconds between poll attempts.
    pub interval: u64,
}

/// Successful grant response.
#[derive(Serialize, Deserialize)]
pub struct TokenResponse {
    /// Bearer credential.
    pub access_token: Secret,
    /// Type of access token.
    pub token_type: String,
    /// Lifetime in seconds.
    pub expires_in: u64,
    /// New refresh credential.
    pub refresh_token: Secret,
    /// Granted scopes.
    pub scope: Scopes,
}

/// Revoke a sign-in.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RevokeRequest {
    /// Either token for this sign-in.
    pub token: Secret,
}

/// OAuth failure body.
#[derive(Serialize, Deserialize)]
pub struct OAuthError {
    /// Machine-readable failure.
    pub error: OAuthCode,
    /// Human-readable detail.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_description: Option<String>,
    /// Optional explanatory address.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_uri: Option<String>,
}

/// The registered public client labels.
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ClientId {
    /// Desktop app.
    ZuujisDesktop,
    /// Finder integration.
    ZuujisFinder,
    /// Command-line client.
    ZuujisCli,
    /// Unregistered app.
    ZuujisOther,
}

/// The requested OAuth response.
#[derive(Serialize, Deserialize)]
pub enum ResponseType {
    /// Authorization code.
    #[serde(rename = "code")]
    Code,
}

/// Supported PKCE transform.
#[derive(Serialize, Deserialize)]
pub enum ChallengeMethod {
    /// SHA-256 with unpadded base64url.
    S256,
}

open_enum! {
    /// One permission in a space-separated OAuth scope string.
    pub enum Scope {
        AccountProfile => "account:profile", StorageRead => "storage:read", StorageWrite => "storage:write"
    }
}

/// Space-separated OAuth scopes, in wire order.
#[derive(Clone, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub struct Scopes(pub Vec<Scope>);

impl From<String> for Scopes {
    fn from(value: String) -> Self {
        Self(value.split_ascii_whitespace().map(|s| Scope::from(s.to_owned())).collect())
    }
}
impl From<Scopes> for String {
    fn from(scopes: Scopes) -> Self {
        scopes.0.into_iter().map(String::from).collect::<Vec<_>>().join(" ")
    }
}

open_enum! {
    /// Standard errors for the authorization, token and device flows.
    pub enum OAuthCode {
        InvalidRequest => "invalid_request", InvalidClient => "invalid_client", InvalidGrant => "invalid_grant",
        UnauthorizedClient => "unauthorized_client", UnsupportedGrantType => "unsupported_grant_type",
        UnsupportedResponseType => "unsupported_response_type", InvalidScope => "invalid_scope", AccessDenied => "access_denied",
        AuthorizationPending => "authorization_pending", SlowDown => "slow_down", ExpiredToken => "expired_token",
        ServerError => "server_error", TemporarilyUnavailable => "temporarily_unavailable"
    }
}

/// Form accepted by the token endpoint.
#[derive(Serialize, Deserialize)]
#[serde(tag = "grant_type", deny_unknown_fields)]
pub enum TokenRequest {
    /// Exchange a single-use code with its original verifier.
    #[serde(rename = "authorization_code")]
    AuthorizationCode {
        /// Public client.
        client_id: ClientId,
        /// Code returned to the callback.
        code: Secret,
        /// Same URI as in the authorization request.
        redirect_uri: String,
        /// Original PKCE verifier.
        code_verifier: Secret,
    },
    /// Poll after device authorization.
    #[serde(rename = "urn:ietf:params:oauth:grant-type:device_code")]
    DeviceCode {
        /// Public client.
        client_id: ClientId,
        /// Device credential.
        device_code: Secret,
    },
    /// Rotate the refresh credential.
    #[serde(rename = "refresh_token")]
    RefreshToken {
        /// Public client.
        client_id: ClientId,
        /// Most recently stored credential.
        refresh_token: Secret,
    },
}

#[cfg(feature = "signin")]
mod pkce;
#[cfg(feature = "signin")]
pub use pkce::*;
