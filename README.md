# zuujis-libs

Shared Rust crates for Zuujis apps: the libraries our sites and desktop apps have in common. MIT licensed.

| Crate | What it is | State |
|---|---|---|
| `zuujis-sound` | Synthesized and recorded instruments | 37 instruments and 3 drum kits |
| `zuujis-score` | Sheet music: read, draw, play and write scores | MusicXML, `.mxl` and MIDI; on `main`, not yet tagged |
| `zuujis-files` | One way to reach files: a folder on the device, S3-compatible storage, browser storage | On `main`, not yet tagged |
| `zuujis-api` | The Zuujis API: shared types and a client for apps | Draft v1 contract and offline client tests |
| `zuujis-media` | Audio tags and an equalizer model | Planned |
| `zuujis-look` | The Zuujis look for egui and the web | Planned |

## Using a crate

There is no crates.io release yet. Depend on a release tag:

```toml
zuujis-sound = { git = "https://gitea.zuujis.com/zuujis-open/zuujis-libs", tag = "v0.2.0" }
```

Work newer than the last tag is used by commit (`rev = "…"` in place of `tag`).

All crates share one version and move together. Changes are listed in [CHANGELOG.md](CHANGELOG.md).

## API client

`zuujis-api` defaults to the Serde wire types. Enable `signin` for PKCE, state and loopback callbacks, or
`client` to supply a transport. The `native` and `wasm` features include the client and their platform transport.
`Client::token` returns `PendingTokens`. Its `save` callback must persist the refresh token before the caller
receives the access token. Device polling and retries are caller-driven.

The native feature caps the application's `log` facade at info because ureq wire diagnostics can expose signed
addresses. Browser fetch requests the documented User-Agent, subject to browser control of that header.
The [draft API contract](docs/api/README.md) describes the endpoints.

## Recordings

The recorded instruments use CC0 sample sets (CC0 keeps its own license). The `.ogg` files are not in git:
`python3 -I scripts/sounds.py` (needs ffmpeg, oggenc and numpy) writes them to `sounds/`. Tests that need them are
skipped when the folder is missing; `ZUUJIS_SOUNDS` names another folder.

## Rules

- No `unsafe` code.
- No secrets: no passwords, keys, tokens or client secrets, and no details of our servers beyond their public
  addresses. Apps sign in as public clients.
- Every change passes the tests, clippy with warnings as errors, `cargo deny` and `cargo audit`.

Security reports: see [SECURITY.md](SECURITY.md).
