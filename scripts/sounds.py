#!/usr/bin/env python3
"""Makes zuujis-sound's recorded instruments (sounds/*.ogg and crates/sound/src/banks.rs) from CC0 sample libraries.

Every set used here is CC0 1.0 (checked against each repository's LICENSE file, 2026-12-17; the Meta sets also
against their release notes, 2026-12-17; MuseScore Drumline only from its own sample folders, see OWN). For each instrument
it takes one loudness layer and the notes that cover the parts' ranges, measures each note's real pitch, trims it,
evens out the loudness and joins the notes into one mono Ogg Vorbis file. zuujis-sound stretches the nearest note to
every pitch it plays, using the measured pitch, so the instruments stay in tune.

Needs ffmpeg, oggenc and numpy. Run it with a Python that has numpy, in isolated mode:
    python3 -I scripts/sounds.py [--cache DIR]
Downloads go to the cache directory (default /tmp/zuujis-sounds-src), one new directory per library.
"""

import argparse
import hashlib
import json
import math
import re
import subprocess
import sys
import urllib.parse
import urllib.request
import wave
import zipfile
from pathlib import Path

import numpy as np

RATE = 44100
ROOT = Path(__file__).resolve().parent.parent

META = "https://github.com/facebookincubator/Meta-open-sound/releases/download/"

LIBRARIES = {
    "vcsl": ("sgossner/VCSL", "master", "Versilian Community Sample Library (VCSL), Versilian Studios"),
    "vsco": ("sgossner/VSCO-2-CE", "master", "Versilian Studios Chamber Orchestra 2 Community Edition"),
    "emily": ("sfzinstruments/karoryfer.emilyguitar", "master", "Emilyguitar, Karoryfer Samples"),
    "growly": ("sfzinstruments/karoryfer.growlybass", "master", "Growlybass, Karoryfer Samples"),
    "gogodze": ("sfzinstruments/karoryfer.gogodze-phu-vol-ii", "master", "Gogodze Phu Vol II, Karoryfer Samples"),
    "mdl": ("musescore/mdl", "master", "MuseScore Drumline (MDL), S. Christian Collins and Amir Oosman"),
    # Meta's instruments come as release archives (a branch of None), each with its own SFZ mapping, which names
    # notes in scientific pitch ("As2" is A sharp 2, MIDI 46).
    "metasteel": (META + "meta-steel-guitar-v1.0.0/meta-open-sound-meta-steel-guitar-ogg.zip", None,
                  "Meta Steel Guitar, Meta Open Sound"),
    "metanylon": (META + "meta-nylon-guitar-v1.0.0/meta-open-sound-meta-nylon-guitar-ogg.zip", None,
                  "Meta Nylon Guitar, Meta Open Sound"),
    "metapiano": (META + "meta-piano-v1.0.0/meta-open-sound-meta-piano-ogg.zip", None, "Meta Piano, Meta Open Sound"),
}

# Each instrument: the files to use (library, folder, file-name pattern, lowest and highest MIDI note to take from
# it, and how far the written names sit from scientific pitch, where C4 is MIDI 60: the Versilian sets call
# middle C "C3", and Growlybass is named as bass parts are written, an octave above the sound), how long a note may last, and whether it keeps sounding while held
# ("hold": blown or bowed, looped while held) or dies away by itself ("ring", or "drum" for a kettledrum, measured by
# its note rather than its overtones). A set whose file names carry no note lists "files", each with its note. Where a set has every semitone,
# "step" keeps every so many, which is close enough for the stretch and keeps the file small.
#
# Which octave a set's names mean was settled from each real instrument's lowest note: the Versilian sets call
# middle C "C3" (a trumpet's lowest sample is "F2", an oboe's "A#2"), except the Versilian harp and solo violin,
# which are named in scientific pitch (the violin's lowest sample is "G3", its open G string).
INSTRUMENTS = {
    "piano": {
        "picks": [("vcsl", "Chordophones/Zithers/Grand Piano, Kawai/Sustains/", r"_v3_rr1_Player\.wav$", 26, 90, 12)],
        "seconds": 6.0,
        "kind": "ring",
    },
    "guitar": {
        "picks": [("emily", "notes/", r"^[a-g]b?\d_mf_rr1\.wav$", 38, 86, 0)],
        "seconds": 5.0,
        "kind": "ring",
    },
    "bass": {
        "picks": [("growly", "sustain/", r"^[a-g]b?\d_f_rr1\.wav$", 26, 70, -12)],
        "seconds": 4.0,
        "kind": "ring",
    },
    "strings": {
        "picks": [
            ("vsco", "Strings/Cello Section/susvib/", r"_v3_1\.wav$", 26, 52, 12),
            ("vsco", "Strings/Viola Section/susvib/", r"_v2_1\.wav$", 53, 60, 12),
            ("vsco", "Strings/Violin Section/susVib/", r"_v2\.wav$", 61, 100, 12),
        ],
        "seconds": 6.0,
        "kind": "hold",
    },
    "flute": {
        "picks": [("vsco", "Woodwinds/Flute/susvib/", r"_v1_1\.wav$", 58, 98, 12)],
        "seconds": 6.0,
        "kind": "hold",
    },
    "marimba": {
        "picks": [("vcsl", "Idiophones/Struck Idiophones/Marimba/", r"_med_01\.wav$", 40, 98, 12)],
        "seconds": 3.0,
        "kind": "ring",
    },
    "vibes": {
        "picks": [("vcsl", "Idiophones/Struck Idiophones/Vibraphone/Soft Mallets/", r"_v2_rr1_Main\.wav$", 50, 92, 12)],
        "seconds": 6.0,
        "kind": "ring",
    },
    "churchorgan": {
        "picks": [("vcsl", "Aerophones/Edge-blown Aerophones/Pipe Organ/Quiet/", r"_rr1\.wav$", 26, 98, 12)],
        "seconds": 6.0,
        "kind": "hold",
    },
    "acoustic": {
        "picks": [
            ("metasteel", "meta-steel-guitar/ogg/", r"_StringLowE_Vel02_", 40, 44, 0),
            ("metasteel", "meta-steel-guitar/ogg/", r"_StringA_Vel02_", 45, 49, 0),
            ("metasteel", "meta-steel-guitar/ogg/", r"_StringD_Vel02_", 50, 54, 0),
            ("metasteel", "meta-steel-guitar/ogg/", r"_StringG_Vel02_", 55, 58, 0),
            ("metasteel", "meta-steel-guitar/ogg/", r"_StringB_Vel02_", 59, 63, 0),
            ("metasteel", "meta-steel-guitar/ogg/", r"_StringHighE_Vel02_", 64, 84, 0),
        ],
        "step": 3,
        "seconds": 5.0,
        "kind": "ring",
    },
    "nylon": {
        "picks": [
            ("metanylon", "meta-nylon-guitar/ogg/", r"_StringLowE_Vel01Finger_", 40, 44, 0),
            ("metanylon", "meta-nylon-guitar/ogg/", r"_StringA_Vel01Finger_", 45, 49, 0),
            ("metanylon", "meta-nylon-guitar/ogg/", r"_StringD_Vel01Finger_", 50, 54, 0),
            ("metanylon", "meta-nylon-guitar/ogg/", r"_StringG_Vel01Finger_", 55, 58, 0),
            ("metanylon", "meta-nylon-guitar/ogg/", r"_StringB_Vel01Finger_", 59, 63, 0),
            ("metanylon", "meta-nylon-guitar/ogg/", r"_StringHighE_Vel01Finger_", 64, 79, 0),
        ],
        "step": 3,
        "seconds": 5.0,
        "kind": "ring",
    },
    "feltpiano": {
        "picks": [("metapiano", "meta-piano/ogg/", r"_Vel03_", 26, 90, 0)],
        "step": 3,
        "seconds": 5.0,
        "kind": "ring",
    },
    "harpsichord": {
        "picks": [("vcsl", "Chordophones/Zithers/Harpsichord, English/Sustains/Normal/", r"_rr1\.wav$", 29, 89, 12)],
        "seconds": 4.0,
        "kind": "ring",
    },
    "harp": {
        "picks": [("vcsl", "Chordophones/Composite Chordophones/Concert Harp/", r"_mf1\.wav$", 24, 103, 0)],
        "seconds": 5.0,
        "kind": "ring",
    },
    "glockenspiel": {
        "picks": [("vcsl", "Idiophones/Struck Idiophones/Glockenspiel/", r"^glock_soft_.*_01\.wav$", 79, 108, 12)],
        "seconds": 3.0,
        "kind": "ring",
    },
    "xylophone": {
        "picks": [("vcsl", "Idiophones/Struck Idiophones/Xylophone/Medium Mallets/", r"_ff_01_far\.wav$", 65, 108, 12)],
        "seconds": 2.0,
        "kind": "ring",
    },
    "trumpet": {
        "picks": [("vsco", "Brass/Trumpet/sus/", r"_v3_rr1\.wav$", 52, 84, 12)],
        "seconds": 6.0,
        "kind": "hold",
    },
    "trombone": {
        "picks": [("vsco", "Brass/Tenor Trombone/sus/", r"_v2_1\.wav$", 40, 77, 12)],
        "seconds": 6.0,
        "kind": "hold",
    },
    "horn": {
        "picks": [("vsco", "Brass/F Horn/sus/", r"_v2_1\.wav$", 35, 77, 12)],
        "seconds": 6.0,
        "kind": "hold",
    },
    "tuba": {
        "picks": [("vsco", "Brass/Tuba/sus/", r"_v2_rr1_Mid\.wav$", 26, 65, 12)],
        "seconds": 6.0,
        "kind": "hold",
    },
    "clarinet": {
        "picks": [("vsco", "Woodwinds/Clarinet/susLong/", r"_v2_rr1_sum\.wav$", 50, 94, 12)],
        "seconds": 6.0,
        "kind": "hold",
    },
    "oboe": {
        "picks": [("vsco", "Woodwinds/Oboe/Sus/", r"_v3_Main\.wav$", 58, 93, 12)],
        "seconds": 6.0,
        "kind": "hold",
    },
    "bassoon": {
        "picks": [("vsco", "Woodwinds/Bassoon/sus/", r"_v2_1\.wav$", 34, 75, 12)],
        "seconds": 6.0,
        "kind": "hold",
    },
    "sax": {
        "picks": [("vcsl", "Aerophones/Reed Aerophones/Tenor Saxophone/Non-Vibrato/", r"_NV_Main_.*_vl3_rr1\.wav$", 44, 76, 12)],
        "seconds": 6.0,
        "kind": "hold",
    },
    "violin": {
        "picks": [("vsco", "Strings/Solo Violin/Arco Vib/", r"_f\.wav$", 55, 100, 0)],
        "seconds": 6.0,
        "kind": "hold",
    },
    "uprightbass": {
        "picks": [("vsco", "Strings/Solo Contrabass/Pizz/", r"_v3_rr1\.wav$", 28, 67, 12)],
        "seconds": 3.0,
        "kind": "ring",
    },
    "cello": {
        "picks": [("vsco", "Strings/Cello Section/susvib/", r"_v3_1\.wav$", 36, 81, 12)],
        "seconds": 6.0,
        "kind": "hold",
    },
    "viola": {
        "picks": [("vsco", "Strings/Viola Section/susvib/", r"_v2_1\.wav$", 48, 88, 12)],
        "seconds": 6.0,
        "kind": "hold",
    },
    # Bowed, without vibrato, as most orchestral bass parts are played.
    "doublebass": {
        "picks": [("vsco", "Strings/Solo Contrabass/SusNV/", r"_v3_rr1\.wav$", 28, 67, 12)],
        "seconds": 6.0,
        "kind": "hold",
    },
    "piccolo": {
        "picks": [("vsco", "Woodwinds/Piccolo/Sus/", r"_sustain1\.wav$", 74, 108, 12)],
        "seconds": 6.0,
        "kind": "hold",
    },
    # The drums' file names carry no pitch, so each is given here. These six sound all three of a kettledrum's
    # main modes (1, about 1.5 and about 2 times the note), which fixes the note heard; "drum" measures that note.
    "timpani": {
        "files": [
            ("vcsl", f"Membranophones/Struck Membranophones/Timpani 2/Hit/Timpani{take}_hit_v3_rr1_main.wav", midi)
            for take, midi in [("7G", 40), ("7C", 43), ("3A", 46), ("3C", 50), ("6A", 53), ("5B", 57)]
        ],
        "seconds": 4.0,
        "kind": "drum",
    },
}

# The drum kit: kick, snare, hi-hat and clap, each the sum of its microphones as (library, path, gain).
GOGODZE = "Samples/{mic}/{hit}_rr1.wav"
DRUMS = [
    [("gogodze", GOGODZE.format(mic="kick_mic", hit="ks_vl5"), 1.0),
     ("gogodze", GOGODZE.format(mic="oh_mic", hit="ks_vl5"), 0.6)],
    [("gogodze", GOGODZE.format(mic="snare_mic", hit="sc_vl5"), 1.0),
     ("gogodze", GOGODZE.format(mic="oh_mic", hit="sc_vl5"), 0.6)],
    [("gogodze", GOGODZE.format(mic="oh_mic", hit="hc_vl3"), 1.0),
     ("gogodze", GOGODZE.format(mic="snare_mic", hit="hc_vl3"), 0.4)],
    [("vcsl", "Idiophones/Struck Idiophones/Claps/Clap_rr1.wav", 1.0)],
]

# Marching percussion from MuseScore Drumline, played as its own SFZ mappings play it: each sound is one MIDI key
# (the number a MusicXML score gives in <midi-unpitched>, less one) at velocity 100, from the first of its round
# robins, with the mapping's tuning, loudness, delay and filter. Only the drumline's own recordings are taken (its
# snare, bass and tenor folders); its drum kit, cymbals and other percussion come partly from other sets, so any key
# that uses them is left out. A roll loops in the mapping, which a recording here cannot, so it plays that drum's
# hit. Each sound names its mapping, how long a hit may ring, and the key a note with no drum number plays.
MDL = "resources/sound/"
MARCHING = {
    "marching_snare": ("MDL_Snare.sfz", 1.5, 60),
    "marching_bass": ("MDL_BassLine.sfz", 2.0, 66),
    "marching_tenors": ("MDL_Tenors.sfz", 1.5, 63),
}
OWN = ("MDL_samples/snare/", "MDL_samples/bass/", "MDL_samples/bass_group/", "MDL_samples/tenor/")
VELOCITY = 100

NAMES = {"c": 0, "d": 2, "e": 4, "f": 5, "g": 7, "a": 9, "b": 11}
GAP = int(0.05 * RATE)


def archive(library, cache):
    """A release archive, downloaded once."""
    url, _, _ = LIBRARIES[library]
    path = cache / library / "archive.zip"
    if not path.exists():
        path.parent.mkdir(parents=True, exist_ok=True)
        print(f"  download {library}: {url}", file=sys.stderr)
        path.write_bytes(urllib.request.urlopen(url, timeout=600).read())
    return zipfile.ZipFile(path)


def tree(library, cache):
    repo, branch, _ = LIBRARIES[library]
    if branch is None:
        with archive(library, cache) as z:
            return [n for n in z.namelist() if not n.endswith("/")]
    path = cache / library / "tree.json"
    if not path.exists():
        path.parent.mkdir(parents=True, exist_ok=True)
        url = f"https://api.github.com/repos/{repo}/git/trees/{branch}?recursive=1"
        path.write_bytes(urllib.request.urlopen(url, timeout=60).read())
    data = json.loads(path.read_text())
    return [t["path"] for t in data["tree"] if t["type"] == "blob"]


def fetch(library, path, cache):
    repo, branch, _ = LIBRARIES[library]
    local = cache / library / "files" / path
    if not local.exists() and branch is None:
        local.parent.mkdir(parents=True, exist_ok=True)
        with archive(library, cache) as z:
            local.write_bytes(z.read(path))
    if not local.exists():
        local.parent.mkdir(parents=True, exist_ok=True)
        url = f"https://raw.githubusercontent.com/{repo}/{branch}/" + urllib.parse.quote(path)
        print(f"  download {library}: {path}", file=sys.stderr)
        local.write_bytes(urllib.request.urlopen(url, timeout=120).read())
    return local


def decode(local):
    """The file as mono float samples at RATE."""
    out = subprocess.run(
        ["ffmpeg", "-v", "error", "-i", str(local), "-ac", "1", "-ar", str(RATE), "-f", "f32le", "-"],
        check=True,
        capture_output=True,
    ).stdout
    return np.frombuffer(out, dtype="<f4").astype(np.float64)


def written_note(name):
    """The note a file name gives, as (pitch class, octave as written). Meta writes a sharp as "s"."""
    m = re.search(r"(?:^|_)([A-Ga-g])(#|s|b)?(-?\d)(?=_)", name)
    if not m:
        return None
    pc = NAMES[m.group(1).lower()] + {"#": 1, "s": 1, "b": -1, None: 0}[m.group(2)]
    return pc, int(m.group(3))


def hz(midi):
    return 440.0 * 2 ** ((midi - 69) / 12)


def onset(x):
    peak = np.max(np.abs(x))
    first = int(np.argmax(np.abs(x) > 0.02 * peak))
    return max(0, first - int(0.003 * RATE))


class Spectrum:
    def __init__(self, x, t0, t1):
        seg = x[int(t0 * RATE):int(t1 * RATE)]
        seg = seg * np.hanning(len(seg))
        self.n = 1 << 20
        self.mag = np.abs(np.fft.rfft(seg, self.n))
        self.df = RATE / self.n

    def peak(self, f, cents):
        lo = max(1, int(f * 2 ** (-cents / 1200) / self.df))
        hi = min(len(self.mag) - 2, int(f * 2 ** (cents / 1200) / self.df) + 1)
        if hi <= lo:
            return f, 0.0
        i = lo + int(np.argmax(self.mag[lo:hi]))
        a, b, c = (math.log(self.mag[j] + 1e-12) for j in (i - 1, i, i + 1))
        shift = 0.5 * (a - c) / (a - 2 * b + c) if (a - 2 * b + c) != 0 else 0.0
        return (i + shift) * self.df, self.mag[i]

    def score(self, f):
        total = 0.0
        for k in range(1, 9):
            if k * f > 0.45 * RATE:
                break
            total += self.peak(k * f, 25)[1] - self.peak((k - 0.5) * f, 25)[1]
        return total


def measure(x, start, midi, kind):
    """How many cents the note is from MIDI note `midi`, as heard: the average of its first six harmonics, each
    weighted by how loud it is, leaving out any under a tenth of the loudest. A piano's low strings are stiff, so
    their upper harmonics run a little sharp, and a section's players are a few cents apart; the average is where
    the ear puts the note. crates/sound/src/recorded.rs measures what it plays the same way."""
    if kind == "drum":
        # A kettledrum's overtones are not whole multiples of its note, so measure the note itself, early.
        spec = Spectrum(x, start / RATE + 0.03, min(start / RATE + 0.6, len(x) / RATE - 0.05))
        heard, _ = spec.peak(hz(midi), 60)
        return 1200 * math.log2(heard / hz(midi))
    t0 = start / RATE + (0.05 if kind == "ring" else 0.3)
    t1 = min(t0 + (0.6 if kind == "ring" else 1.2), len(x) / RATE - 0.05)
    spec = Spectrum(x, t0, t1)
    f = hz(midi)
    partials = [spec.peak(k * f, 40) for k in range(1, 7) if k * f < 0.45 * RATE]
    strongest = max(m for _, m in partials)
    loud = [(1200 * math.log2(fr / (k * f)), m) for k, (fr, m) in enumerate(partials, 1) if m >= 0.1 * strongest]
    return sum(c * m for c, m in loud) / sum(m for _, m in loud)


def fade(x, seconds):
    n = min(len(x), int(seconds * RATE))
    x[len(x) - n:] *= 0.5 + 0.5 * np.cos(np.linspace(0, math.pi, n))
    return x


def loudness(x):
    window = x[: int(0.5 * RATE)]
    return float(np.sqrt(np.mean(window**2)))


def prepare(name, spec, cache):
    # Choose the notes first (the first file for each note, then every "step"th), so only the kept ones are
    # fetched and measured.
    candidates = [(midi, library, path) for library, path, midi in spec.get("files", [])]
    for library, folder, pattern, low, high, offset in spec.get("picks", []):
        files = [p for p in tree(library, cache) if p.startswith(folder) and re.search(pattern, p.rsplit("/", 1)[1])]
        for path in files:
            written = written_note(path.rsplit("/", 1)[1])
            if written is None:
                continue
            pc, octave = written
            midi = 12 * (octave + 1) + pc + offset
            if not low <= midi <= high:
                continue
            candidates.append((midi, library, path))
    candidates.sort(key=lambda c: c[0])
    unique = []
    for c in candidates:
        if unique and unique[-1][0] == c[0]:
            continue
        unique.append(c)
    step = spec.get("step", 1)
    if step > 1:
        first = unique[0][0]
        unique = [c for c in unique if (c[0] - first) % step == 0 or c is unique[-1]]
    zones = []
    for midi, library, path in unique:
        x = decode(fetch(library, path, cache))
        start = onset(x)
        cents = measure(x, start, midi, spec["kind"])
        # Kettledrums are tuned by hand, so a drum may sit further from the note; playback corrects it either way.
        if abs(cents) > (50 if spec["kind"] == "drum" else 30):
            sys.exit(f"{path}: {cents:+.1f} cents from {midi}")
        body = x[start:start + int(spec["seconds"] * RATE)].copy()
        fade(body, 0.2)
        body *= 0.1 / max(loudness(body), 1e-9)
        zones.append({"midi": midi, "cents": cents, "body": body, "source": f"{library}:{path}"})
    return zones


def prepare_drums(cache):
    zones = []
    for drum, mics in enumerate(DRUMS):
        parts = [gain * decode(fetch(library, path, cache)) for library, path, gain in mics]
        length = max(len(p) for p in parts)
        x = np.zeros(length)
        for p in parts:
            x[: len(p)] += p
        start = onset(x)
        body = x[start:start + int(1.5 * RATE)].copy()
        fade(body, 0.1)
        body *= 0.9 / np.max(np.abs(body))
        zones.append({"midi": drum, "cents": 0.0, "body": body, "source": " + ".join(f"{lib}:{p}" for lib, p, _ in mics)})
    return zones


def sfz_key(value):
    """An SFZ key: a MIDI number, or a note name where c4 is middle C (60)."""
    if value.isdigit():
        return int(value)
    match = re.fullmatch(r"([a-g])(#?)(-?\d)", value.lower())
    return 12 * (int(match[3]) + 1) + NAMES[match[1]] + (1 if match[2] else 0)


def sfz_regions(text):
    """Every region of an SFZ mapping, each with its group's settings beneath its own."""
    text = re.sub(r"//[^\n]*", "", text)
    regions = []
    group = {}
    target = group
    for token in re.findall(r"<\w+>|\w+=\S+", text):
        if token == "<group>":
            group = {}
            target = group
        elif token == "<region>":
            target = dict(group)
            regions.append(target)
        elif not token.startswith("<"):
            key, value = token.split("=", 1)
            target[key] = value
    return regions


def sfz_plays(region):
    """Whether a region sounds for a note at VELOCITY, first round robin, with the modulation wheel at rest."""
    return (int(region.get("lovel", 1)) <= VELOCITY <= int(region.get("hivel", 127))
            and region.get("seq_position", "1") == "1" and float(region.get("lorand", 0)) == 0
            and int(region.get("locc1", 0)) <= 0 <= int(region.get("hicc1", 127)))


def sfz_sound(region, cache):
    """One region as the mapping plays it, in mono."""
    x = decode(fetch("mdl", MDL + region["sample"], cache))
    cents = 100 * int(region.get("transpose", 0)) + float(region.get("tune", 0))
    if cents:
        x = np.interp(np.arange(0, len(x) - 1, 2 ** (cents / 1200)), np.arange(len(x)), x)
    if region.get("fil_type") == "lpf_1p":
        cutoff = float(region["cutoff"]) * 2 ** (float(region.get("fil_veltrack", 0)) * VELOCITY / 127 / 1200)
        if cutoff < 0.45 * RATE:
            a = 1 - math.exp(-2 * math.pi * cutoff / RATE)
            y = np.empty_like(x)
            last = 0.0
            for i, v in enumerate(x):
                last += a * (v - last)
                y[i] = last
            x = y
    x = x * 10 ** ((float(region.get("volume", 0)) + float(region.get("group_volume", 0))) / 20)
    return np.concatenate([np.zeros(int(float(region.get("delay", 0)) * RATE)), x])


def prepare_marching(mapping, seconds, cache):
    by_key = {}
    for region in sfz_regions(fetch("mdl", MDL + mapping, cache).read_text()):
        if "key" in region and sfz_plays(region):
            by_key.setdefault(sfz_key(region["key"]), []).append(region)
    zones = []
    hits = {}
    rolls = {}
    for key, regions in sorted(by_key.items()):
        if not all(r["sample"].startswith(OWN) for r in regions):
            continue
        if any(r.get("loop_mode") == "loop_continuous" for r in regions):
            # "3_roll_flat_F_looped_L.ogg" is drum 3's roll; the bass line's group roll is every drum at once.
            rolls[key] = regions[0]["sample"].rsplit("/", 1)[1].split("roll")[0]
            continue
        parts = [sfz_sound(r, cache) for r in regions]
        x = np.zeros(max(len(p) for p in parts))
        for p in parts:
            x[: len(p)] += p
        start = onset(x)
        body = x[start:start + int(seconds * RATE)].copy()
        fade(body, 0.1)
        zones.append({"midi": key, "cents": 0.0, "body": body, "source": " + ".join("mdl:" + r["sample"] for r in regions)})
        # Which drum this is the plain hit of: "3_" for "3_hit_1.ogg", "" for the snare or every bass drum at once.
        names = [r["sample"].rsplit("/", 1)[1] for r in regions]
        if all(re.match(r"(\w+_)?hit_\d", n) for n in names):
            hits.setdefault(names[0].split("hit_")[0] if len(names) == 1 else "", zones[-1])
    for key, drum in rolls.items():
        hit = hits[drum]
        zones.append({**hit, "midi": key, "source": hit["source"] + " (roll)"})
    zones.sort(key=lambda z: z["midi"])
    return zones


def write(name, zones, out_dir):
    peak = max(np.max(np.abs(z["body"])) for z in zones)
    scale = 0.95 / peak
    joined = []
    at = 0
    placed = {}
    for z in zones:
        if id(z["body"]) in placed:
            z["start"], z["len"] = placed[id(z["body"])]
            continue
        body = z["body"] * scale
        z["start"] = at
        z["len"] = len(body)
        placed[id(z["body"])] = (at, len(body))
        joined.append(body)
        joined.append(np.zeros(GAP))
        at += len(body) + GAP
    pcm = np.clip(np.concatenate(joined), -1, 1)
    wav = out_dir / f"{name}.wav"
    with wave.open(str(wav), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(RATE)
        w.writeframes((pcm * 32767).astype("<i2").tobytes())
    ogg = ROOT / "sounds" / f"{name}.ogg"
    # A fixed stream serial per instrument, so the same sound makes the same file and visitors keep their copy.
    serial = int.from_bytes(hashlib.sha256(name.encode()).digest()[:4], "big") & 0x7FFFFFFF
    subprocess.run(["oggenc", "-Q", "-q", "4", "-s", str(serial), "-o", str(ogg), str(wav)], check=True)
    wav.unlink()
    return at


def rust(banks):
    lines = [
        "//! Made by scripts/sounds.py; do not edit. Where each recorded note is in its file in sounds/: the",
        "//! note it plays (for a drum kit, which drum), how many cents sharp it was measured, and its first sample",
        "//! and length at 44,100 samples a second; `version` is the start of the file's SHA-256. Every recording is CC0 1.0.",
        "",
        "#![allow(clippy::approx_constant)] // A measured tuning can happen to read like a constant (-3.14).",
        "",
        "use crate::recorded::{Bank, Zone};",
        "",
    ]
    for name, (zones, total, kind, credit) in banks.items():
        const = name.upper()
        lines.append(f"/// {credit}.")
        lines.append(f"pub const {const}: Bank = Bank {{")
        lines.append(f'    file: "{name}.ogg",')
        digest = hashlib.sha256((ROOT / "sounds" / f"{name}.ogg").read_bytes()).hexdigest()[:12]
        lines.append(f'    version: "{digest}",')
        lines.append(f"    samples: {total},")
        lines.append(f"    held: {'true' if kind == 'hold' else 'false'},")
        lines.append("    zones: &[")
        for z in zones:
            lines.append(
                f"        Zone {{ note: {z['midi']}, cents: {z['cents']:.2f}, start: {z['start']}, len: {z['len']} }},"
            )
        lines.append("    ],")
        lines.append("};")
        lines.append("")
    (ROOT / "crates" / "sound" / "src" / "banks.rs").write_text("\n".join(lines))


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--cache", type=Path, default=Path("/tmp/zuujis-sounds-src"))
    args = parser.parse_args()
    (ROOT / "sounds").mkdir(exist_ok=True)
    work = args.cache / "work"
    work.mkdir(parents=True, exist_ok=True)
    banks = {}
    for name, spec in INSTRUMENTS.items():
        print(name, file=sys.stderr)
        zones = prepare(name, spec, args.cache)
        total = write(name, zones, work)
        libraries = sorted({z["source"].split(":")[0] for z in zones})
        credit = "; ".join(LIBRARIES[lib][2] for lib in libraries)
        banks[name] = (zones, total, spec["kind"], credit)
        for z in zones:
            print(f"  {z['midi']:3d} {z['cents']:+6.1f} cents  {z['len'] / RATE:4.1f} s  {z['source']}", file=sys.stderr)
    print("drums", file=sys.stderr)
    zones = prepare_drums(args.cache)
    total = write("drums", zones, work)
    banks["drums"] = (zones, total, "ring", "Gogodze Phu Vol II, Karoryfer Samples; clap from VCSL, Versilian Studios")
    for name, (mapping, seconds, _) in MARCHING.items():
        print(name, file=sys.stderr)
        zones = prepare_marching(mapping, seconds, args.cache)
        total = write(name, zones, work)
        banks[name] = (zones, total, "ring", LIBRARIES["mdl"][2])
        for z in zones:
            print(f"  {z['midi']:3d} {z['len'] / RATE:4.1f} s  {z['source']}", file=sys.stderr)
    rust(banks)


if __name__ == "__main__":
    main()
