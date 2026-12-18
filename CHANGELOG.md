# Changelog

## Unreleased

- `zuujis-score`: the score code from Zuujis Music. Reads MusicXML, `.mxl` and MIDI with hostile-input limits,
  checks and plans playback, writes MusicXML and MIDI, and engraves SVG (the `draw` feature, on by default).

## 0.2.0

- `zuujis-sound`: the instruments from Zuujis Music. 37 synthesized instruments and 3 drum kits (`synth`), and with
  the `recorded` feature, 34 recorded CC0 instruments including a drumline (`recorded`).
- `scripts/sounds.py` builds the recordings.

## 0.1.0

- The workspace: shared lints, the dependency policy, checks, and an empty `zuujis-sound`.
