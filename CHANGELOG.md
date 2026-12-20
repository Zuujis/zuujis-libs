# Changelog

## Unreleased

- `zuujis-api` adds the draft v1 wire types, PKCE helpers and feature-gated native and browser clients for account and storage.

- `zuujis-files`: S3 multipart uploads with presigned steps, service-verified part lists and a byte-slice upload helper.
- `zuujis-files`: signed uploads are bound to their size, and can refuse to replace a file or a newer version of one.
- `zuujis-files`: list, read, write, rename and delete files the same way in a folder on the device (`local`),
  S3-compatible storage (`s3`, with request signing and short-lived links) and the browser's private storage
  (`opfs`). Each is limited to the folder it was opened on. No keys are built in.
- `zuujis-score`: the score code from Zuujis Music. Reads MusicXML, `.mxl` and MIDI with hostile-input limits,
  checks and plans playback, writes MusicXML and MIDI, and engraves SVG (the `draw` feature, on by default).

## 0.2.0

- `zuujis-sound`: the instruments from Zuujis Music. 37 synthesized instruments and 3 drum kits (`synth`), and with
  the `recorded` feature, 34 recorded CC0 instruments including a drumline (`recorded`).
- `scripts/sounds.py` builds the recordings.

## 0.1.0

- The workspace: shared lints, the dependency policy, checks, and an empty `zuujis-sound`.
