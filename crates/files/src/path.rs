//! The rules every name and path follows, whatever backend holds the file. A path is relative to the folder an
//! app was given and uses `/` between names. Each name is checked through successive percent decodings, so a
//! separator or `..` that appears after a proxy decodes it (even twice) is refused here.

use std::borrow::Cow;

use percent_encoding::percent_decode;

use crate::{Error, Result};

/// The longest path, in bytes.
pub const MAX_PATH: usize = 1024;

fn safe_name(name: &str) -> bool {
    let mut bytes = Cow::Borrowed(name.as_bytes());
    loop {
        if matches!(&*bytes, b"" | b"." | b"..")
            || bytes.iter().any(|b| matches!(b, b'/' | b'\\') || b.is_ascii_control())
        {
            return false;
        }
        match Cow::from(percent_decode(&bytes)) {
            Cow::Borrowed(_) => return true,
            Cow::Owned(decoded) => bytes = Cow::Owned(decoded),
        }
    }
}

fn safe_path(path: &str) -> bool {
    path.len() <= MAX_PATH && !path.chars().any(char::is_control) && path.split('/').all(safe_name)
}

/// Checks the path of a file: one or more safe names.
///
/// ```
/// use zuujis_files::path;
/// assert!(path::file("songs/morning.json").is_ok());
/// assert!(path::file("../secret").is_err());
/// assert!(path::file("a/%2e%2e/b").is_err());
/// ```
pub fn file(path: &str) -> Result<&str> {
    if safe_path(path) { Ok(path) } else { Err(Error::BadName) }
}

/// Checks the path of a folder and returns it ending in `/`; the chosen folder itself is `""`.
///
/// ```
/// use zuujis_files::path;
/// assert_eq!(path::folder("").unwrap(), "");
/// assert_eq!(path::folder("songs").unwrap(), "songs/");
/// assert!(path::folder("/songs").is_err());
/// ```
pub fn folder(path: &str) -> Result<String> {
    if path.is_empty() {
        return Ok(String::new());
    }
    let path = file(path.strip_suffix('/').unwrap_or(path))?;
    Ok(format!("{path}/"))
}

/// Whether the object key `key` is a safe file inside `folder` (`""`, or a folder ending in `/`).
///
/// ```
/// use zuujis_files::path::contains;
/// assert!(contains("songs/", "songs/a.json"));
/// assert!(!contains("songs/", "other/a.json"));
/// assert!(!contains("songs/", "songs/../a.json"));
/// ```
pub fn contains(folder: &str, key: &str) -> bool {
    (folder.is_empty() || folder.ends_with('/')) && key.starts_with(folder) && safe_path(key)
}
