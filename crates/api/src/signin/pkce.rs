//! Browser sign-in helpers.
use super::*;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

/// One browser sign-in attempt. Discard after the callback.
pub struct Pkce {
    /// Random verifier kept on the device.
    pub verifier: Secret,
    /// Random state checked on return.
    pub state: Secret,
}

fn random_secret() -> Result<Secret, getrandom::Error> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes)?;
    Ok(Secret::new(URL_SAFE_NO_PAD.encode(bytes)))
}

impl Pkce {
    /// Generate independent 256-bit secrets from the operating system or Web Crypto.
    pub fn generate() -> Result<Self, getrandom::Error> {
        Ok(Self { verifier: random_secret()?, state: random_secret()? })
    }

    /// Build the corresponding query using the port chosen by the caller's loopback listener.
    pub fn authorize(&self, client_id: ClientId, port: std::num::NonZeroU16, scope: Scopes) -> AuthorizeRequest {
        AuthorizeRequest {
            response_type: ResponseType::Code,
            client_id,
            redirect_uri: format!("http://127.0.0.1:{port}/callback"),
            scope,
            state: self.state.clone(),
            code_challenge: challenge(self.verifier.expose()),
            code_challenge_method: ChallengeMethod::S256,
        }
    }
}

fn challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

/// Verify RFC 7636 syntax and the S256 challenge on the server.
pub fn verify(verifier: &str, expected_challenge: &str) -> bool {
    (43..=128).contains(&verifier.len())
        && verifier.bytes().all(|b| b.is_ascii_alphanumeric() || b"-._~".contains(&b))
        && bool::from(challenge(verifier).as_bytes().ct_eq(expected_challenge.as_bytes()))
}

/// State-checked result of a loopback callback.
pub enum Callback {
    /// Code to exchange.
    Code(Secret),
    /// Authorization failed or was refused.
    Error(OAuthCode),
}

/// Parse the origin-form request target from the caller's loopback HTTP listener.
pub fn parse_callback(target: &str, expected_state: &Secret) -> Result<Callback, &'static str> {
    let query = target.strip_prefix("/callback?").ok_or("invalid callback path")?;
    if query.contains('#') || query.len() > 65536 {
        return Err("invalid callback query");
    }
    let mut result = None;
    let mut state = None;
    for (key, value) in url::form_urlencoded::parse(query.as_bytes()) {
        if value.is_empty() {
            return Err("empty callback field");
        }
        match key.as_ref() {
            "code" if result.is_none() => result = Some(Callback::Code(Secret::new(value))),
            "error" if result.is_none() => result = Some(Callback::Error(OAuthCode::from(value.into_owned()))),
            "state" if state.is_none() => state = Some(value),
            _ => return Err("invalid callback fields"),
        }
    }
    let state = state.ok_or("missing state")?;
    if !bool::from(state.as_bytes().ct_eq(expected_state.expose().as_bytes())) {
        return Err("incorrect state");
    }
    result.ok_or("missing callback result")
}
