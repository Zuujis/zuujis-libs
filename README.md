# zuujis-libs

Shared Rust crates for Zuujis apps: the libraries our sites and desktop apps have in common. MIT licensed.

| Crate | What it is | State |
|---|---|---|
| `zuujis-sound` | Synthesized and recorded instruments | Moving in from Zuujis Music |
| `zuujis-score` | Sheet music: read, draw, play and write scores | Planned |
| `zuujis-api` | The Zuujis API: shared types and a client for apps | Planned |
| `zuujis-media` | Audio tags and an equalizer model | Planned |
| `zuujis-look` | The Zuujis look for egui and the web | Planned |

## Using a crate

There is no crates.io release yet. Depend on a release tag:

```toml
zuujis-sound = { git = "https://gitea.zuujis.com/zuujis-open/zuujis-libs", tag = "v0.1.0" }
```

All crates share one version and move together. Changes are listed in [CHANGELOG.md](CHANGELOG.md).

## Rules

- No `unsafe` code.
- No secrets: no passwords, keys, tokens or client secrets, and no details of our servers beyond their public
  addresses. Apps sign in as public clients.
- Every change passes the tests, clippy with warnings as errors, `cargo deny` and `cargo audit`.

Security reports: see [SECURITY.md](SECURITY.md).
