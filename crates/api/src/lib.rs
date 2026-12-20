//! The v1 wire contract. Enable `native` or `wasm` for a client, or `signin` for PKCE alone.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::fmt;

pub mod account;
#[cfg(feature = "client")]
pub mod client;
pub mod signin;
pub mod storage;

/// Sensitive wire text. Formatting always redacts its contents.
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(transparent)]
pub struct Secret(String);

impl Secret {
    /// Wrap a sensitive wire value.
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// Access the value for protocol use or secure storage.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[redacted]")
    }
}

/// A call with no parameters, including the finish-upload JSON body.
#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Empty {}

/// A response with no body (revocation and abandoning an upload).
pub type NoContent = ();

// String-valued protocol enums keep the spelling of future response values.
macro_rules! open_enum {
    ($(#[$meta:meta])* pub enum $name:ident { $($variant:ident => $value:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
        #[serde(from = "String", into = "String")]
        pub enum $name {
            $(
                #[doc = $value]
                $variant,
            )+
            /// A value introduced after this crate was built.
            Other(String),
        }
        impl From<String> for $name {
            fn from(value: String) -> Self {
                match value.as_str() {
                    $($value => Self::$variant,)+
                    _ => Self::Other(value),
                }
            }
        }
        impl From<$name> for String {
            fn from(value: $name) -> Self {
                match value {
                    $($name::$variant => $value.into(),)+
                    $name::Other(value) => value,
                }
            }
        }
    };
}
pub(crate) use open_enum;

open_enum! {
    /// Machine-readable API failure.
    pub enum ErrorCode {
        BadRequest => "bad_request", Unauthorized => "unauthorized", Forbidden => "forbidden",
        Paused => "paused", NotFound => "not_found", Exists => "exists", Changed => "changed",
        TooLarge => "too_large", Invalid => "invalid", Unsupported => "unsupported",
        UpgradeRequired => "upgrade_required", RateLimited => "rate_limited", ServerError => "server_error",
        StorageError => "storage_error", Unavailable => "unavailable"
    }
}

/// Public version discovery document.
#[derive(Serialize, Deserialize)]
pub struct Discovery {
    /// Major version.
    pub api: u32,
    /// Available API areas.
    pub areas: Vec<Area>,
}

/// One advertised API area.
#[derive(Serialize, Deserialize)]
pub struct Area {
    /// Area name.
    pub name: String,
    /// Public base URL.
    pub base: String,
    /// Oldest supported app version, when specified.
    pub min_app_version: Option<String>,
}

/// API error envelope.
#[derive(Serialize, Deserialize)]
pub struct ErrorBody {
    /// Machine and human descriptions.
    pub error: ErrorDetail,
    /// Current item on a write conflict.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item: Option<storage::Item>,
}

/// Details of a failed API request.
#[derive(Serialize, Deserialize)]
pub struct ErrorDetail {
    /// Machine-readable reason.
    pub code: ErrorCode,
    /// English explanation.
    pub message: String,
}
