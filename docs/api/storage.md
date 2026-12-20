# Storage

The storage a person attached to their Zuujis account (R2 and other S3-compatible buckets today; other kinds later).
Base: `https://zuujis.com/api/v1/storage`.

The API never carries file contents. It tells the app what is there, and signs each step the app then takes
directly on the storage. Storage keys stay with Zuujis.

Calls under "Reading" need `storage:read`; every other call needs `storage:write`.

## What every app is held to

The server assumes the app may be hostile ([why](README.md#assume-the-app-is-hostile)). These hold for every sign-in,
whole storage or not.

- **Kept, then changed.** Before a file is deleted or replaced, its old version is kept for 30 days. Only the person
  can restore or remove it, on the website, under **Recently Deleted**. No call lists, reads or changes kept files.
  If the old version cannot be kept, or the file cannot be taken away without risk of losing a newer one, the call
  answers `422 unsupported` and nothing changes.
- **Deleting without a race.** Where the storage can delete only an unchanged file, it does. Where it cannot (Cloudflare
  R2), the file is overwritten, only if unchanged, with a short note saying it was deleted. No call shows that note as a
  file. Other tools reading the bucket directly will see it. A page of a listing can hold fewer items than asked, or
  none, and still have a `cursor`: follow it.
- **Undo.** Every change is recorded with the sign-in that made it. On the website the person can undo what one app
  did; anything changed again since is left alone.
- **No blind writes.** An app can write only to storage that itself rejects an overwrite of something newer. Other
  storage is read-only to apps.
- **Shared things are read-only.** Anything shared on the website, or a folder holding something shared, cannot be
  written, moved or deleted by an app.

### Safety limits

Counted per sign-in. Going over answers `403 paused`, and every storage call of that sign-in keeps answering it until
the person allows it on the website. The person is told by email. These are starting numbers.

| What | Limit |
|---|---|
| files deleted, replaced or moved | 500 an hour |
| downloads signed | 1,000 files or 20 GB an hour |
| uploads signed | 50 GB a day |

A batch that would pass a limit does nothing. An app must not retry `paused` by itself: tell the person, and keep any
work not yet uploaded.

## Names and versions

- A **path** is relative to the connection, with `/` between names: `Photos/2026/beach.jpg`. A folder's path ends
  in `/`. `""` is the top. No leading `/`, no `.` or `..` names, no empty names, no control characters; at most 1024
  bytes of UTF-8. Check names again before using them as file names on the person's computer.
- A **version** is an opaque string that changes when a file's contents change. Compare it; don't read it.

An item:

```json
{ "path": "Photos/beach.jpg", "name": "beach.jpg", "kind": "file", "size": 482113,
  "modified": "2026-12-01T09:30:00Z", "version": "v-example-1" }
```

A folder has `"kind": "folder"` and no `size`, `modified` or `version`.

## Signed steps

```json
{
  "method": "PUT",
  "url": "https://storage.example/bucket/Photos/beach.jpg?signature=example",
  "headers": { "If-None-Match": "*" },
  "expires_at": "2026-12-01T09:45:00Z"
}
```

- Use exactly this method and address, and send every header given. Don't parse the address: its form depends on the
  kind of storage.
- A step is for one file. A writing step is also for one size and carries a condition, both covered by the signature,
  so the storage rejects a different size and the step cannot overwrite what it has already written.
- Don't follow redirects. Don't add `Authorization` or cookies.
- A step must be started before `expires_at` (5 minutes). Ask for one when you are about to use it.
- The address is a key to that file, and it keeps working until it expires even if the app is revoked. Never log or
  share it.
- The answer is the storage's own, not this API's. Treat 2xx as done; 412 as `changed` or `exists`; 403 after
  `expires_at` as expired.

## Folder limit

A sign-in reaches only what the person picked ([signin.md](signin.md#what-a-sign-in-reaches)). The server checks this
on every call:

- `GET /connections` lists only storage holding something picked, and each connection's `folders` names the picked
  folders. `folders` is `null` when the whole storage was picked.
- A path must be a picked folder or inside one, else `403 forbidden`. This covers listing, both ends of a move, and
  every step of an upload.
- A picked folder itself cannot be moved, renamed or deleted.
- The limit is by path. If the person renames or moves a picked folder, the app gets `404 not_found`; it does not
  follow the folder.

## Reading

### `GET /connections`

```json
{
  "connections": [
    { "id": "c-example", "name": "My photos", "kind": "s3",
      "can": { "write": true, "upload_in_parts": true }, "folders": ["Photos/"] }
  ]
}
```

At most 10. `can` says what this storage supports:

- `write`: apps can change it. Without it, every call that writes answers `422 unsupported`.
- `upload_in_parts`: large files can be uploaded in parts.

### `GET /connections/{id}/items?folder=Photos/&cursor=…&limit=500`

What is directly inside a folder. `folder` defaults to the top; `limit` is 1–1000 (default 500).

```json
{
  "items": [
    { "path": "Photos/2026/", "name": "2026", "kind": "folder" },
    { "path": "Photos/beach.jpg", "name": "beach.jpg", "kind": "file", "size": 482113,
      "modified": "2026-12-01T09:30:00Z", "version": "v-example-1" }
  ],
  "cursor": null
}
```

A name in the storage that breaks the path rules is left out. Errors: 404, 502.

### `GET /connections/{id}/item?path=Photos/beach.jpg`

One item. Errors: 404, 502.

### `POST /connections/{id}/download`

```json
{ "path": "Photos/beach.jpg" }
```

```json
{
  "item": { "path": "Photos/beach.jpg", "name": "beach.jpg", "kind": "file", "size": 482113,
    "modified": "2026-12-01T09:30:00Z", "version": "v-example-1" },
  "request": { "method": "GET", "url": "https://storage.example/bucket/Photos/beach.jpg?signature=example",
    "headers": {}, "expires_at": "2026-12-01T09:45:00Z" }
}
```

A `Range` header may be added to the step, to fetch part of a file or to resume. When resuming with a new step, start
over if `item.version` is different. Errors: 404, 502.

## Uploading

Every upload says what it expects to replace:

- `"replaces": null`: a new file. If the name is taken: `409 exists`.
- `"replaces": "<version>"`: save over that version. If the file is now different, or gone: `409 changed`.

Both errors carry the item now there, when there is one, beside `error`:

```json
{ "error": { "code": "changed", "message": "This file changed since you read it." },
  "item": { "path": "Notes/list.txt", "name": "list.txt", "kind": "file", "size": 90,
    "modified": "2026-12-01T10:00:00Z", "version": "v-example-2" } }
```

Never replace without asking: keep both, under a different name.

### `POST /connections/{id}/upload` (files up to 100 MiB)

```json
{ "path": "Photos/beach.jpg", "size": 482113, "replaces": null }
```

Answers `{ "request": { … } }`, a signed step that takes the whole file as its body. When it succeeds, read the new
version with `GET …/item`. Errors: 404, 409 `exists` or `changed`, 413 (upload in parts), 502.

### Uploading in parts

For files over 100 MiB, up to 5 TiB, on storage that says `upload_in_parts`. Others answer `422 unsupported`.

1. `POST /connections/{id}/uploads` with `{ "path": "Videos/trip.mov", "size": 734003200, "replaces": null }`:

   ```json
   { "upload": "u-example", "part_size": 67108864, "parts": 11, "expires_at": "2026-12-08T09:30:00Z" }
   ```

   Errors: 404, 409, 413, 422, 502.
2. `POST /connections/{id}/uploads/{upload}/parts` with `{ "numbers": [1, 2, 3] }`, at most 20 at a time. Parts are
   numbered from 1. Each is `part_size` bytes, and the last holds what is left.

   ```json
   { "parts": [ { "number": 1, "size": 67108864, "request": { "method": "PUT",
       "url": "https://storage.example/bucket/Videos/trip.mov?part=1&signature=example",
       "headers": {}, "expires_at": "2026-12-01T09:45:00Z" } } ] }
   ```

   Sending a part again replaces it, so a failed part is simply retried.
3. `GET /connections/{id}/uploads/{upload}` says which parts have arrived, to resume after a restart:

   ```json
   { "upload": "u-example", "path": "Videos/trip.mov", "size": 734003200, "part_size": 67108864, "parts": 11,
     "received": [1, 2, 3], "expires_at": "2026-12-08T09:30:00Z" }
   ```

4. `POST /connections/{id}/uploads/{upload}/finish` with `{}`. Zuujis checks that every part arrived at its size, puts
   the file together and answers the item. Errors: 404, 409 `changed` or `exists`, 422 (a part is missing or has the
   wrong size), 502.
5. `DELETE /connections/{id}/uploads/{upload}` gives it up and frees the space: `204`.

An unfinished upload is dropped after 7 days. An account may have 20 at a time. Only the sign-in that started an
upload can see, continue or finish it.

## Changing

A file is done in one call. A folder is done in batches: while the answer has a `next` value, repeat the same call
with `"next": "<that value>"`. A batch handles at most 200 files. Stopping halfway leaves the folder partly changed; the
person can undo it on the website.

### `POST /connections/{id}/folders`

```json
{ "path": "Photos/2027/" }
```

Answers the new folder item (`201`). Errors: 404, 409 `exists`, 502.

### `POST /connections/{id}/move`

Renames or moves, within one connection.

```json
{ "from": "Photos/beach.jpg", "to": "Photos/2026/beach.jpg", "version": "v-example-1" }
```

`version` is required for a file, so a file changed elsewhere is not moved unnoticed. Both paths are folders or both
are files. Nothing is ever replaced: a taken name is `409 exists`.

```json
{ "moved": 1, "next": null }
```

Errors: 404, 409 `exists` or `changed`, 422, 502.

### `POST /connections/{id}/delete`

```json
{ "path": "Photos/2026/", "recursive": true }
```

```json
{ "deleted": 200, "next": "d-example" }
```

A file needs its `version`. A folder with anything in it needs `"recursive": true`. Ask the person before deleting;
the server does not count on it, and keeps what is deleted either way.
Errors: 404, 409 `changed`, 422, 502.
