//! Public account profile.
use serde::{Deserialize, Serialize};

/// The profile visible with the account:profile scope.
#[derive(Serialize, Deserialize)]
pub struct Account {
    /// Display name.
    pub name: String,
    /// Account handle.
    pub username: String,
}
