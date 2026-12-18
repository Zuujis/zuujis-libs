//! A folder on the device. Every step goes through a handle on that folder (cap-std), so neither a path nor a
//! symlink reaches outside it.

use std::{
    io::{self, Read, Write},
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
    time::UNIX_EPOCH,
};

use cap_std::{ambient_authority, fs::Dir, fs::OpenOptions};

use crate::{Entry, Error, Files, MAX_ENTRIES, Result, path, sorted};

/// Names of files still being written start with this; listings leave them out.
const PART: &str = ".zuujis-part-";
static PARTS: AtomicU64 = AtomicU64::new(0);

/// The files under one folder on the device.
#[derive(Debug)]
pub struct Folder {
    dir: Dir,
}

impl Folder {
    /// Opens the folder the person chose. It must exist.
    pub fn open(folder: impl AsRef<Path>) -> Result<Self> {
        let dir = Dir::open_ambient_dir(folder, ambient_authority()).map_err(error)?;
        Ok(Self { dir })
    }
}

fn error(error: io::Error) -> Error {
    match error.kind() {
        io::ErrorKind::NotFound => Error::NotFound,
        io::ErrorKind::AlreadyExists => Error::Exists,
        kind => Error::Device(kind.to_string()),
    }
}

/// A checked file path; on Windows also no drive or stream marks, and no names it would silently change.
fn file(path: &str) -> Result<&str> {
    let path = path::file(path)?;
    if cfg!(windows) && path.split('/').any(|name| name.contains(':') || name.ends_with(['.', ' '])) {
        return Err(Error::BadName);
    }
    Ok(path)
}

fn parent(path: &str) -> Option<&str> {
    path.rsplit_once('/').map(|(parent, _)| parent)
}

impl Files for Folder {
    async fn list(&self, folder: &str) -> Result<Vec<Entry>> {
        let folder = path::folder(folder)?;
        let at = if folder.is_empty() { "." } else { folder.trim_end_matches('/') };
        let read = match self.dir.read_dir(at) {
            Ok(read) => read,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(error(e)),
        };
        let mut entries = Vec::new();
        for item in read {
            let item = item.map_err(error)?;
            let Ok(name) = item.file_name().into_string() else { continue };
            if name.starts_with(PART) || file(&name).is_err() {
                continue;
            }
            // Symlinks are left out: where they lead may be outside the folder.
            let Ok(meta) = item.metadata() else { continue };
            if !(meta.is_file() || meta.is_dir()) {
                continue;
            }
            if entries.len() == MAX_ENTRIES {
                return Err(Error::TooLarge);
            }
            let modified = meta.modified().ok()
                .and_then(|time| time.into_std().duration_since(UNIX_EPOCH).ok())
                .map(|since| since.as_secs());
            let size = if meta.is_file() { meta.len() } else { 0 };
            entries.push(Entry { name, folder: meta.is_dir(), size, modified });
        }
        Ok(sorted(entries))
    }

    async fn read(&self, path: &str, limit: u64) -> Result<Vec<u8>> {
        let path = file(path)?;
        // Checked first: opening a pipe would wait for a writer.
        if !self.dir.metadata(path).map_err(error)?.is_file() {
            return Err(Error::NotFound);
        }
        let opened = self.dir.open(path).map_err(error)?;
        let mut data = Vec::new();
        opened.take(limit.saturating_add(1)).read_to_end(&mut data).map_err(error)?;
        if data.len() as u64 > limit {
            return Err(Error::TooLarge);
        }
        Ok(data)
    }

    async fn write(&self, path: &str, data: &[u8]) -> Result<()> {
        let path = file(path)?;
        let folder = parent(path);
        if let Some(folder) = folder {
            self.dir.create_dir_all(folder).map_err(error)?;
        }
        // Written beside the target and renamed over it, so a failed save keeps the old file.
        let count = PARTS.fetch_add(1, Ordering::Relaxed);
        let name = format!("{PART}{}-{count}", std::process::id());
        let part = folder.map_or_else(|| name.clone(), |folder| format!("{folder}/{name}"));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        let written = self.dir.open_with(&part, &options).and_then(|mut out| {
            out.write_all(data)?;
            out.sync_all()
        });
        let moved = written.and_then(|()| self.dir.rename(&part, &self.dir, path));
        if moved.is_err() {
            // Best effort: the failure being reported matters more than a leftover.
            let _ = self.dir.remove_file(&part);
        }
        moved.map_err(error)
    }

    async fn rename(&self, from: &str, to: &str) -> Result<()> {
        let (from, to) = (file(from)?, file(to)?);
        if !self.dir.symlink_metadata(from).map_err(error)?.is_file() {
            return Err(Error::NotFound);
        }
        match self.dir.symlink_metadata(to) {
            Ok(_) => return Err(Error::Exists),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(error(e)),
        }
        if let Some(folder) = parent(to) {
            self.dir.create_dir_all(folder).map_err(error)?;
        }
        self.dir.rename(from, &self.dir, to).map_err(error)
    }

    async fn delete(&self, path: &str) -> Result<()> {
        let path = file(path)?;
        if self.dir.symlink_metadata(path).map_err(error)?.is_dir() {
            return Err(Error::NotFound);
        }
        self.dir.remove_file(path).map_err(error)
    }
}
