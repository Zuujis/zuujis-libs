//! The browser's private storage (the origin private file system): files only this site's pages can see. It
//! needs a browser with `createWritable` (current Chrome, Edge, Firefox and Safari 26).

use js_sys::{Array, Promise, Reflect, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    DomException, File, FileSystemDirectoryHandle, FileSystemFileHandle, FileSystemGetDirectoryOptions,
    FileSystemGetFileOptions, FileSystemWritableFileStream, StorageManager,
};

use crate::{Entry, Error, Files, MAX_ENTRIES, Result, path, sorted};

/// The files under one folder of the browser's private storage.
#[derive(Clone, Debug)]
pub struct Opfs {
    root: FileSystemDirectoryHandle,
}

fn error(value: JsValue) -> Error {
    match value.dyn_ref::<DomException>().map(DomException::name) {
        Some(name) if name == "NotFoundError" || name == "TypeMismatchError" => Error::NotFound,
        Some(name) => Error::Device(name),
        None => Error::Device("the browser has no private storage here".to_owned()),
    }
}

async fn wait<T: JsCast>(promise: Promise) -> Result<T> {
    JsFuture::from(promise).await.map_err(error)?.dyn_into().map_err(error)
}

async fn done(promise: Promise) -> Result<()> {
    JsFuture::from(promise).await.map_err(error)?;
    Ok(())
}

/// The folder `path` (`""` or ending in `/`) under `from`, made on the way when `create` is set.
async fn walk(from: &FileSystemDirectoryHandle, path: &str, create: bool) -> Result<FileSystemDirectoryHandle> {
    let options = FileSystemGetDirectoryOptions::new();
    options.set_create(create);
    let mut at = from.clone();
    for name in path.split_terminator('/') {
        at = wait(at.get_directory_handle_with_options(name, &options)).await?;
    }
    Ok(at)
}

impl Opfs {
    /// Opens (and makes) the app's folder in this site's private storage; `""` is all of it.
    pub async fn open(folder: &str) -> Result<Self> {
        let folder = path::folder(folder)?;
        let navigator = Reflect::get(&js_sys::global(), &JsValue::from_str("navigator")).map_err(error)?;
        let storage = Reflect::get(&navigator, &JsValue::from_str("storage")).map_err(error)?;
        let storage: StorageManager = storage.dyn_into().map_err(error)?;
        let root = wait(storage.get_directory()).await?;
        Ok(Self { root: walk(&root, &folder, true).await? })
    }

    /// The folder holding `path`, and the file's own name.
    async fn place<'a>(&self, path: &'a str, create: bool) -> Result<(FileSystemDirectoryHandle, &'a str)> {
        let path = path::file(path)?;
        let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
        Ok((walk(&self.root, folder, create).await?, name))
    }

    async fn file(&self, path: &str) -> Result<File> {
        let (folder, name) = self.place(path, false).await?;
        let handle: FileSystemFileHandle = wait(folder.get_file_handle(name)).await?;
        wait(handle.get_file()).await
    }

    async fn exists(&self, path: &str) -> Result<bool> {
        match self.file(path).await {
            Ok(_) => Ok(true),
            Err(Error::NotFound) => Ok(false),
            Err(error) => Err(error),
        }
    }
}

async fn bytes(file: &File, limit: u64) -> Result<Vec<u8>> {
    if file.size() > limit as f64 {
        return Err(Error::TooLarge);
    }
    let buffer = JsFuture::from(file.array_buffer()).await.map_err(error)?;
    Ok(Uint8Array::new(&buffer).to_vec())
}

impl Files for Opfs {
    async fn list(&self, folder: &str) -> Result<Vec<Entry>> {
        let folder = path::folder(folder)?;
        let at = match walk(&self.root, &folder, false).await {
            Ok(at) => at,
            Err(Error::NotFound) => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };
        let items = at.entries();
        let mut entries = Vec::new();
        loop {
            let next = JsFuture::from(items.next().map_err(error)?).await.map_err(error)?;
            if Reflect::get(&next, &JsValue::from_str("done")).map_err(error)?.is_truthy() {
                break;
            }
            let pair = Reflect::get(&next, &JsValue::from_str("value")).map_err(error)?;
            let pair: Array = pair.dyn_into().map_err(error)?;
            let Some(name) = pair.get(0).as_string() else { continue };
            if path::file(&name).is_err() {
                continue;
            }
            if entries.len() == MAX_ENTRIES {
                return Err(Error::TooLarge);
            }
            // A handle that is not a file is a folder.
            let entry = match pair.get(1).dyn_into::<FileSystemFileHandle>() {
                Ok(handle) => {
                    let file: File = wait(handle.get_file()).await?;
                    let modified = Some((file.last_modified() / 1000.0) as u64);
                    Entry { name, folder: false, size: file.size() as u64, modified }
                }
                Err(_) => Entry { name, folder: true, size: 0, modified: None },
            };
            entries.push(entry);
        }
        Ok(sorted(entries))
    }

    async fn read(&self, path: &str, limit: u64) -> Result<Vec<u8>> {
        bytes(&self.file(path).await?, limit).await
    }

    async fn write(&self, path: &str, data: &[u8]) -> Result<()> {
        let (folder, name) = self.place(path, true).await?;
        let options = FileSystemGetFileOptions::new();
        options.set_create(true);
        let handle: FileSystemFileHandle = wait(folder.get_file_handle_with_options(name, &options)).await?;
        // The browser writes aside and swaps the file in on close, so a failed save keeps the old one.
        let out: FileSystemWritableFileStream = wait(handle.create_writable()).await?;
        done(out.write_with_u8_array(data).map_err(error)?).await?;
        done(out.close()).await
    }

    /// A copy then a delete: if the delete fails, both files remain.
    async fn rename(&self, from: &str, to: &str) -> Result<()> {
        let data = bytes(&self.file(from).await?, u64::from(u32::MAX)).await?;
        if self.exists(to).await? {
            return Err(Error::Exists);
        }
        self.write(to, &data).await?;
        self.delete(from).await
    }

    async fn delete(&self, path: &str) -> Result<()> {
        // Looked up as a file first: removing an entry would also remove an empty folder.
        self.file(path).await?;
        let (folder, name) = self.place(path, false).await?;
        done(folder.remove_entry(name)).await
    }
}
