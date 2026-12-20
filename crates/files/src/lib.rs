//! One way to reach files, wherever they are: a folder on the device, S3-compatible storage, or the browser's
//! private storage. Every backend is limited to the folder it was opened on, takes the same relative paths (see
//! [`path`]) and offers the same five steps ([`Files`]). No keys are built in: an app passes a person's own keys
//! at run time.
//!
//! Folders exist because files are in them: writing a file makes the folders on its path, and [`Files::rename`]
//! and [`Files::delete`] act on files only.
//!
//! ```no_run
//! # #[cfg(all(feature = "local", not(target_arch = "wasm32")))] {
//! use zuujis_files::{Files, local::Folder, ready};
//! let songs = Folder::open("/path/chosen/by/the/person")?;
//! ready(songs.write("drafts/morning.json", b"{}")).expect("local files never wait")?;
//! # }
//! # Ok::<(), zuujis_files::Error>(())
//! ```

#![cfg_attr(test, allow(clippy::unwrap_used))]

use std::{fmt, future::Future, pin::pin, task};

#[cfg(all(feature = "http", not(target_arch = "wasm32")))]
pub mod http;
#[cfg(all(feature = "http", target_arch = "wasm32"))]
#[path = "fetch.rs"]
pub mod http;
#[cfg(all(feature = "local", not(target_arch = "wasm32")))]
pub mod local;
#[cfg(all(feature = "opfs", target_arch = "wasm32"))]
pub mod opfs;
pub mod path;
#[cfg(feature = "s3")]
pub mod s3;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;

/// The most entries one listing returns; a larger folder is [`Error::TooLarge`].
pub const MAX_ENTRIES: usize = 10_000;

/// Why a step did not happen. No message carries a signed link, a key or a path outside the chosen folder.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// A name or path that is not allowed.
    BadName,
    /// There is no such file.
    NotFound,
    /// A file is already there.
    Exists,
    /// The file is no longer the version that was named.
    Changed,
    /// The file or listing is over its limit.
    TooLarge,
    /// The storage settings are not valid; the text says which one.
    Settings(&'static str),
    /// The storage service answered with this HTTP status.
    Service(u16),
    /// The service could not be reached.
    Network,
    /// The service's answer could not be understood.
    BadAnswer,
    /// The device or browser refused the step.
    Device(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadName => f.write_str("That name is not allowed."),
            Self::NotFound => f.write_str("That file was not found."),
            Self::Exists => f.write_str("A file with that name is already there."),
            Self::Changed => f.write_str("That file changed since it was read."),
            Self::TooLarge => f.write_str("That is too large."),
            Self::Settings(what) => write!(f, "Check the storage settings: {what}."),
            Self::Service(status) => write!(f, "The storage service refused the request ({status})."),
            Self::Network => f.write_str("The storage service could not be reached."),
            Self::BadAnswer => f.write_str("The storage service sent an answer that could not be read."),
            Self::Device(why) => write!(f, "The files could not be reached: {why}"),
        }
    }
}

impl std::error::Error for Error {}

/// What the steps of this crate return.
pub type Result<T> = std::result::Result<T, Error>;

/// One file or folder in a listing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The name inside the listed folder, without any `/`.
    pub name: String,
    /// Whether it is a folder.
    pub folder: bool,
    /// Bytes; 0 for a folder.
    pub size: u64,
    /// When it last changed, in seconds since 1970, if the place keeps that.
    pub modified: Option<u64>,
}

/// The same five steps for every place. Paths are relative to the folder the backend was opened on.
///
/// The futures are not `Send`, because the browser's are not.
#[allow(async_fn_in_trait)]
pub trait Files {
    /// What is directly inside a folder (`""` for the chosen folder), sorted by name. A folder that does not
    /// exist is empty.
    async fn list(&self, folder: &str) -> Result<Vec<Entry>>;
    /// A whole file of at most `limit` bytes.
    async fn read(&self, path: &str, limit: u64) -> Result<Vec<u8>>;
    /// Writes a whole file, replacing what was there.
    async fn write(&self, path: &str, data: &[u8]) -> Result<()>;
    /// Moves a file to a new path; [`Error::Exists`] if a file is already there.
    async fn rename(&self, from: &str, to: &str) -> Result<()>;
    /// Removes a file.
    async fn delete(&self, path: &str) -> Result<()>;
}

/// Runs a step of a backend that never waits (the local folder, and S3 over the native [`http::Http`]), so apps
/// without an async runtime can use them. `None` if the future would have had to wait.
pub fn ready<F: Future>(future: F) -> Option<F::Output> {
    let mut context = task::Context::from_waker(task::Waker::noop());
    match pin!(future).poll(&mut context) {
        task::Poll::Ready(output) => Some(output),
        task::Poll::Pending => None,
    }
}

#[cfg_attr(not(any(feature = "local", feature = "s3", feature = "opfs")), allow(dead_code))]
fn sorted(mut entries: Vec<Entry>) -> Vec<Entry> {
    entries.sort_by(|a, b| a.name.cmp(&b.name).then(b.folder.cmp(&a.folder)));
    entries
}
