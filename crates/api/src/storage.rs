//! Storage request and response bodies.
use crate::{Secret, open_enum};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Relative UTF-8 storage path. The root is empty and folders end in a slash.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub struct Path(String);

impl TryFrom<String> for Path {
    type Error = &'static str;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let names = value.strip_suffix('/').unwrap_or(&value);
        if value.len() > 1024
            || value.chars().any(char::is_control)
            || (!value.is_empty() && names.split('/').any(|s| matches!(s, "" | "." | "..")))
        {
            return Err("invalid storage path");
        }
        Ok(Self(value))
    }
}

impl Path {
    /// Borrow the exact wire spelling.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether the path denotes a folder, including the top.
    pub fn is_folder(&self) -> bool {
        self.0.is_empty() || self.0.ends_with('/')
    }
}

/// Opaque content version. Equality is the only meaningful comparison.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Version(pub String);

open_enum! {
    /// Storage item kind.
    pub enum ItemKind { File => "file", Folder => "folder" }
}
open_enum! {
    /// Storage provider kind.
    pub enum ConnectionKind { S3 => "s3" }
}

/// One listed file or folder.
#[derive(Serialize, Deserialize)]
pub struct Item {
    /// Relative path.
    pub path: Path,
    /// Final path component.
    pub name: String,
    /// Type of item.
    pub kind: ItemKind,
    /// File length in bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    /// Last modification time, UTC.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modified: Option<String>,
    /// File version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<Version>,
}

/// A storage request authorized until its expiration.
#[derive(Serialize, Deserialize)]
pub struct SignedStep {
    /// Exact HTTP method.
    pub method: String,
    /// Opaque signed HTTPS address.
    pub url: Secret,
    /// Required request headers.
    pub headers: BTreeMap<String, String>,
    /// UTC expiration.
    pub expires_at: String,
}

/// Connections reachable by the sign-in.
#[derive(Serialize, Deserialize)]
pub struct Connections {
    /// Visible connections.
    pub connections: Vec<Connection>,
}

/// One approved connection.
#[derive(Serialize, Deserialize)]
pub struct Connection {
    /// Opaque connection id.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Storage provider.
    pub kind: ConnectionKind,
    /// Supported operations.
    pub can: Capabilities,
    /// Selected folders, or null for whole storage.
    pub folders: Option<Vec<Path>>,
}

/// Known capabilities. Additional capability fields are ignored.
#[derive(Serialize, Deserialize)]
pub struct Capabilities {
    /// Conditional writes supported.
    pub write: bool,
    /// Multipart upload supported.
    pub upload_in_parts: bool,
}

/// Query for one page of a folder.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListRequest {
    /// Folder to list, defaulting to the top.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<Path>,
    /// Opaque continuation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Requested page size, from 1 through 1000.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u16>,
}

/// Direct children and an optional continuation.
#[derive(Serialize, Deserialize)]
pub struct ItemPage {
    /// Entries on this page.
    pub items: Vec<Item>,
    /// Continuation, including on empty pages.
    pub cursor: Option<String>,
}

/// Path query or body for item, download and folder calls.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PathRequest {
    /// Target path.
    pub path: Path,
}

/// One file and its signed download step.
#[derive(Serialize, Deserialize)]
pub struct Download {
    /// File at the time of signing.
    pub item: Item,
    /// Signed read.
    pub request: SignedStep,
}

/// Begin a single or multipart upload.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UploadRequest {
    /// Destination file.
    pub path: Path,
    /// Exact byte count.
    pub size: u64,
    /// Required precondition, null to create.
    #[serde(deserialize_with = "Option::deserialize")]
    pub replaces: Option<Version>,
}

/// Single-file upload response.
#[derive(Serialize, Deserialize)]
pub struct UploadStep {
    /// Signed write.
    pub request: SignedStep,
}

/// Multipart upload allocation.
#[derive(Serialize, Deserialize)]
pub struct Upload {
    /// Opaque upload id.
    pub upload: String,
    /// Size of each full part.
    pub part_size: u64,
    /// Number of parts.
    pub parts: u32,
    /// Upload expiration.
    pub expires_at: String,
}

/// Parts to sign in one call.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PartsRequest {
    /// One-based part numbers, at most twenty per call.
    pub numbers: Vec<u32>,
}

/// One signed part.
#[derive(Serialize, Deserialize)]
pub struct SignedPart {
    /// One-based part number.
    pub number: u32,
    /// Required length.
    pub size: u64,
    /// Signed write.
    pub request: SignedStep,
}

/// Requested upload steps.
#[derive(Serialize, Deserialize)]
pub struct PartSteps {
    /// Signed parts.
    pub parts: Vec<SignedPart>,
}

/// Resumable multipart state.
#[derive(Serialize, Deserialize)]
pub struct UploadStatus {
    /// Opaque upload id.
    pub upload: String,
    /// Destination file.
    pub path: Path,
    /// Total bytes.
    pub size: u64,
    /// Full part size.
    pub part_size: u64,
    /// Total parts.
    pub parts: u32,
    /// Received part numbers.
    pub received: Vec<u32>,
    /// Upload expiration.
    pub expires_at: String,
}

/// Move within a connection.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoveRequest {
    /// Existing path.
    pub from: Path,
    /// New path of the same kind.
    pub to: Path,
    /// Required file version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<Version>,
    /// Folder batch continuation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
}

/// Move batch result.
#[derive(Serialize, Deserialize)]
pub struct Moved {
    /// Items moved.
    pub moved: u32,
    /// Continuation for a folder.
    pub next: Option<String>,
}

/// Delete a versioned file or folder.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeleteRequest {
    /// Target.
    pub path: Path,
    /// Required file version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<Version>,
    /// Allow deleting a nonempty folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recursive: Option<bool>,
    /// Folder batch continuation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
}

/// Delete batch result.
#[derive(Serialize, Deserialize)]
pub struct Deleted {
    /// Items deleted.
    pub deleted: u32,
    /// Continuation for a folder.
    pub next: Option<String>,
}

impl MoveRequest {
    /// Check path and version preconditions before working on the storage.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.from.is_folder() != self.to.is_folder()
            || self.from.as_str().is_empty()
            || self.to.as_str().is_empty()
            || (!self.from.is_folder() && self.version.is_none())
        {
            return Err("source and destination must be named paths of the same kind, with a version for files");
        }
        Ok(())
    }
}

impl DeleteRequest {
    /// Check path and version preconditions before working on the storage.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.path.as_str().is_empty() || (!self.path.is_folder() && self.version.is_none()) {
            return Err("deletion requires a named path and a version for files");
        }
        Ok(())
    }
}

/// Route parameters below one connection. Query parameters and JSON bodies are decoded separately.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConnectionParams {
    /// Opaque connection id.
    pub id: String,
}

/// Route parameters for parts, status, finish and abandon.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UploadParams {
    /// Opaque connection id.
    pub id: String,
    /// Opaque multipart upload id.
    pub upload: String,
}
