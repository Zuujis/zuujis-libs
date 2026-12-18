//! Sheet music: read MusicXML, `.mxl` and MIDI files, check and edit the score, plan how it plays, write it
//! out again and (with the `draw` feature) engrave it as SVG. Files are treated as hostile: every size is
//! limited. All offsets are numerators over a shared quarter-note denominator.

#![cfg_attr(test, allow(clippy::unwrap_used))]

pub mod archive;
#[cfg(feature = "draw")]
mod draw;
mod midi;
mod play;
pub mod smf;
mod value;
mod write;
mod xml;

#[cfg(feature = "draw")]
pub use draw::system;
pub use play::{Event, Plan, Visit, plan};
pub use write::{escape, to_midi, to_musicxml};

use std::collections::{BTreeMap, BTreeSet};
use serde::{Deserialize, Serialize};
use zuujis_sound::synth::Instrument;

/// What reading, checking and writing return: the error is a sentence to show the person.
pub type Result<T> = std::result::Result<T, &'static str>;
const FILE: usize = 16 << 20;
const EXPANDED: usize = 48 << 20;
const NOTES: usize = 200_000;
const BARS: usize = 4096;
const PARTS: usize = 64;
const PPQ: u32 = 20160;
const LIMIT: &str = "This score is too large. Try a smaller section or fewer parts.";
const RHYTHM: &str = "These notes overlap or go past the bar. Shorten a note or make room with a rest.";
const INVALID: &str = "This score has missing or invalid music data.";
const DYNAMICS: [&str; 9] = ["", "ppp", "pp", "p", "mp", "mf", "f", "ff", "fff"];
const TYPES: [&str; 7] = ["whole", "half", "quarter", "eighth", "16th", "32nd", "64th"];
const CLEFS: [&str; 7] = ["G", "F", "C3", "C4", "G8", "P", "F8"];
const STEPS: &[u8] = b"CDEFGAB";
const SCALE: [i16; 7] = [0, 2, 4, 5, 7, 9, 11];

/// A whole piece: its parts, and what was said about it.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Score {
    /// The title.
    pub title: String,
    /// Who wrote the music.
    pub composer: String,
    /// Who wrote the words.
    pub lyricist: String,
    /// Ticks in a quarter note: a multiple of 20160.
    pub ppq: u32,
    /// The parts, top to bottom.
    pub parts: Vec<Part>,
    /// What could not be kept exactly when the piece was read.
    pub warnings: BTreeSet<String>,
}

/// One instrument's line.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Part {
    /// The name printed beside it.
    pub name: String,
    /// The instrument or drum kit that plays it, as `zuujis-sound` names it.
    pub sound: String,
    /// Its bars. Every part has as many, with the same ids and lengths.
    pub bars: Vec<Bar>,
}

/// One bar of one part.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Bar {
    /// The same in every part; unique within the piece.
    pub id: u32,
    /// Beats in the time signature.
    pub beats: u8,
    /// The beat unit: 2, 4, 8 or 16.
    pub unit: u8,
    /// Length in ticks; shorter than the meter in a pickup.
    pub len: u32,
    /// Key signature: sharps, or flats below zero.
    pub fifths: i8,
    /// Whether the key is minor.
    pub minor: bool,
    /// Semitones between written and sounding pitch.
    pub shift: i8,
    /// One clef per staff: `G`, `F`, `C3`, `C4`, `G8`, `F8` or `P`.
    pub clefs: Vec<String>,
    /// Tempo changes: (tick in the bar, quarter notes a minute).
    pub tempos: Vec<(u32, f64)>,
    /// Repeats and jumps.
    pub nav: Nav,
    /// The notes and rests, by staff, voice and time.
    pub notes: Vec<Note>,
}

/// Repeats and jumps marked on a bar.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Nav {
    /// A repeat starts here.
    pub forward: bool,
    /// A repeat ends here; how many times it is taken.
    pub repeat: u8,
    /// The numbered ending, or 0.
    pub ending: u8,
    /// Da capo.
    pub dc: bool,
    /// Dal segno.
    pub ds: bool,
    /// Fine.
    pub fine: bool,
    /// The segno sign.
    pub segno: bool,
    /// The coda starts here.
    pub coda: bool,
    /// Jump to the coda from here.
    pub to_coda: bool,
}

/// One note head or rest. Equal (staff, voice, at, len) heads form a chord.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Note {
    /// Unique within the piece; 0 asks [`Score::check`] to give one.
    pub id: u32,
    /// Staff within the part, from 0.
    pub staff: u8,
    /// Voice within the staff, 0 to 3.
    pub voice: u8,
    /// Start, in ticks from the bar's start.
    pub at: u32,
    /// Length in ticks; 0 for a grace note.
    pub len: u32,
    /// The written pitch, or `None` for a rest.
    pub pitch: Option<Pitch>,
    /// A grace note.
    pub grace: bool,
    /// Tied to the next note.
    pub tie: bool,
    /// Ends a tie.
    pub stop: bool,
    /// Starts a slur.
    pub slur: bool,
    /// Ends a slur.
    pub end_slur: bool,
    /// Accent.
    pub accent: bool,
    /// Staccato.
    pub staccato: bool,
    /// Tenuto.
    pub tenuto: bool,
    /// Fermata.
    pub fermata: bool,
    /// `ppp` to `fff`, or empty.
    pub dynamic: String,
    /// Hairpin: 1 starts louder, -1 starts softer, 2 ends it.
    pub wedge: i8,
    /// Words by verse; a trailing `-` joins the next syllable.
    pub lyrics: BTreeMap<u8, String>,
    /// Tuplet: (played, in the time of).
    pub ratio: Option<(u8, u8)>,
    /// MIDI velocity, or 0 to follow the dynamics.
    pub velocity: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    drum: Option<u8>,
}

/// A written pitch.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Pitch {
    /// 0 for C to 6 for B.
    pub step: u8,
    /// Semitones: -2 to 2.
    pub alter: i8,
    /// Octave; middle C is in 4.
    pub octave: i8,
}

impl Pitch {
    /// The MIDI key of the written pitch.
    pub fn midi(self) -> i16 {
        (i16::from(self.octave) + 1) * 12 + SCALE[self.step as usize] + i16::from(self.alter)
    }

    fn spell(midi: u8, fifths: i8) -> Self {
        let mut best = Self::default();
        let mut cost = 100;
        for (step, base) in SCALE.iter().enumerate() {
            let distance = i16::from(midi) - *base;
            let alter = ((distance + 6).rem_euclid(12) - 6) as i8;
            let order = [1, 3, 5, 0, 2, 4, 6][step];
            let key = i8::from(fifths > order) - i8::from(fifths < order - 6);
            let score = (alter - key).abs() * 4 + alter.abs() * 2 + i8::from(if fifths < 0 { alter > 0 } else { alter < 0 });
            if score < cost {
                best = Self { step: step as u8, alter, octave: ((distance - i16::from(alter)) / 12 - 1) as i8 };
                cost = score;
            }
        }
        best
    }
}

fn sound(name: &str, program: Option<u8>, drums: bool) -> String {
    let lower = name.to_lowercase();
    // Timpani are tuned drums written on a staff, so they play notes like any other part (but on the drum
    // channel a MIDI note names a drum, not a pitch).
    let timpani = lower.contains("timpani") || lower.contains("kettledrum") || lower.starts_with("timp") || program == Some(47);
    if timpani && !drums {
        return "timpani".into();
    }
    // A drumline: tenors (quads, quints), a snare line and the pitched bass drums each have their own sounds.
    let drum = drums || lower.contains("drum");
    let marching = lower.contains("marching") || lower.contains("drumline") || lower.contains("snare line")
        || lower.contains("bass drums") || lower.contains("quads") || lower.contains("quints")
        || (drums && lower.contains("bass line")) || (drum && lower.contains("tenor"));
    if marching && drum || marching && (lower.contains("snare") || lower.contains("quad") || lower.contains("quint")) {
        if lower.contains("tenor") || lower.contains("quad") || lower.contains("quint") {
            return "marching-tenors".into();
        }
        if lower.contains("snare") {
            return "marching-snare".into();
        }
        if lower.contains("bass") {
            return "marching-bass".into();
        }
    }
    if drum || lower.contains("percussion") {
        return "studio".into();
    }
    // The first name found wins, so longer names come before the shorter ones inside them ("bassoon" before
    // "bass", "english horn" before "horn", "harpsichord" before "harp"). A plain "guitar" in sheet music is
    // usually the classical one.
    let names = [
        ("contrabassoon", "bassoon"), ("bassoon", "bassoon"), ("contrabass", "doublebass"),
        ("double bass", "doublebass"), ("upright bass", "uprightbass"), ("english horn", "oboe"), ("cor anglais", "oboe"),
        ("harpsichord", "harpsichord"), ("harp", "harp"), ("glockenspiel", "glockenspiel"),
        ("xylophone", "xylophone"), ("trumpet", "trumpet"),
        ("cornet", "trumpet"), ("trombone", "trombone"), ("tuba", "tuba"), ("horn", "horn"),
        ("clarinet", "clarinet"), ("oboe", "oboe"), ("sax", "sax"), ("piccolo", "piccolo"), ("flute", "flute"),
        ("violin", "violin"), ("viola", "viola"), ("cello", "cello"), ("string", "strings"),
        ("electric guitar", "guitar"), ("bass", "bass"), ("acoustic guitar", "acoustic"), ("guitar", "nylon"),
        ("piano", "piano"), ("organ", "organ"), ("marimba", "marimba"), ("vibraphone", "vibes"), ("choir", "pad"),
    ];
    let instrument = match program {
        Some(4..=5) => "epiano",
        Some(6) => "harpsichord",
        Some(0..=3 | 7) => "piano",
        Some(8..=10) => "glockenspiel",
        Some(11 | 14) => "vibes",
        Some(13) => "xylophone",
        Some(12 | 15) => "marimba",
        Some(19) => "churchorgan",
        Some(16..=18 | 20..=23) => "organ",
        Some(24) => "nylon",
        Some(25) => "acoustic",
        Some(26..=31) => "guitar",
        Some(32) => "uprightbass",
        Some(41) => "viola",
        Some(42) => "cello",
        Some(43) => "doublebass",
        Some(33..=37) => "bass",
        Some(38..=39) => "synthbass",
        Some(40) => "violin",
        Some(46) => "harp",
        Some(44..=45 | 48..=51) => "strings",
        Some(52..=55 | 88..=95) => "pad",
        Some(56 | 59) => "trumpet",
        Some(57) => "trombone",
        Some(58) => "tuba",
        Some(60..=61) => "horn",
        Some(64..=67) => "sax",
        Some(68..=69) => "oboe",
        Some(70) => "bassoon",
        Some(71) => "clarinet",
        Some(72) => "piccolo",
        Some(73..=79) => "flute",
        Some(62..=63 | 80..=87) => "lead",
        _ => names.iter().find(|(key, _)| lower.contains(key)).map_or("piano", |(_, id)| id),
    };
    instrument.into()
}

fn program(sound: &str) -> u8 {
    instrument(sound).map_or(0, |i| i.program())
}

fn drums(sound: &str) -> bool {
    matches!(sound, "studio" | "electronic" | "chip-drums" | "marching-snare" | "marching-bass" | "marching-tenors")
}

impl Bar {
    fn meter(&self, ppq: u32) -> Result<u32> {
        if self.beats == 0 || self.beats > 128 || !matches!(self.unit, 2 | 4 | 8 | 16) {
            return Err("Choose 1 to 128 beats and a beat unit of 2, 4, 8 or 16.");
        }
        Ok(ppq * 4 / u32::from(self.unit) * u32::from(self.beats))
    }

    fn sounding(&self, note: &Note, pitch: Pitch) -> i16 {
        let octave = self.clefs.get(note.staff as usize).is_some_and(|s| s.ends_with('8'));
        let shift = if octave && self.shift == 0 { -12 } else { self.shift };
        pitch.midi() + i16::from(shift)
    }

    fn fill(&mut self, ppq: u32) -> Result<()> {
        if self.notes.len() > 1024 || self.clefs.is_empty() || self.clefs.len() > 2 {
            return Err(LIMIT);
        }
        self.notes.sort_by_key(|n| (n.staff, n.voice, n.at, !n.grace));
        let mut lines = BTreeSet::new();
        for n in &self.notes {
            if n.voice > 3 || n.staff as usize >= self.clefs.len() || n.at > self.len || n.len > self.len - n.at || n.grace != (n.len == 0) {
                return Err(RHYTHM);
            }
            if let Some(p) = n.pitch
                && (p.step > 6 || !(-2..=2).contains(&p.alter) || !(0..=127).contains(&self.sounding(n, p)))
            {
                return Err("That pitch is outside the available range.");
            }
            if !DYNAMICS.contains(&n.dynamic.as_str()) || !(-1..=2).contains(&n.wedge) || n.velocity > 127 || n.drum.is_some_and(|d| d > 127)
                || n.ratio.is_some_and(|(a, b)| a == 0 || b == 0) || n.lyrics.iter().any(|(v, s)| !(1..=32).contains(v) || s.len() > 512)
            {
                return Err(INVALID);
            }
            lines.insert((n.staff, n.voice));
        }
        for staff in 0..self.clefs.len() as u8 {
            if !lines.iter().any(|(s, _)| *s == staff) {
                lines.insert((staff, 0));
            }
        }
        let mut filled = Vec::new();
        let mut notes = std::mem::take(&mut self.notes).into_iter().peekable();
        for (staff, voice) in lines {
            let mut end = 0;
            let mut chord = None;
            let gap = |out: &mut Vec<Note>, mut at: u32, mut len: u32| -> Result<()> {
                while len > 0 {
                    if out.len() >= 1024 {
                        return Err(LIMIT);
                    }
                    let mut chunk = len;
                    let mut ratio = None;
                    if len != self.len {
                        let triplet = !len.is_multiple_of(ppq / 16) && len.is_multiple_of(ppq / 48);
                        if triplet {
                            ratio = Some((3, 2));
                        }
                        let base = if triplet { ppq / 3 * 2 } else { ppq };
                        chunk = (0..7).flat_map(|i| [7, 6, 4].map(move |factor| base * factor / (1 << i)))
                            .filter(|v| *v <= len && *v > 0).max().unwrap_or(len);
                    }
                    out.push(Note { staff, voice, at, len: chunk, ratio, ..Note::default() });
                    at += chunk;
                    len -= chunk;
                }
                Ok(())
            };
            while let Some(n) = notes.next_if(|n| (n.staff, n.voice) == (staff, voice)) {
                if n.at > end {
                    gap(&mut filled, end, n.at - end)?;
                }
                if n.at < end && (chord != Some((n.at, n.len)) || n.pitch.is_none()) {
                    return Err(RHYTHM);
                }
                end = n.at + n.len;
                chord = n.pitch.map(|_| (n.at, n.len));
                filled.push(n);
            }
            if end < self.len {
                gap(&mut filled, end, self.len - end)?;
            }
        }
        self.notes = filled;
        Ok(())
    }
}

impl Score {
    /// Checks every limit and rule, fills gaps with rests and numbers new notes. Call it after editing a score
    /// or taking one from anywhere else, before playing, drawing or writing it.
    pub fn check(&mut self) -> Result<()> {
        if !(PPQ..=4_000_000).contains(&self.ppq) || !self.ppq.is_multiple_of(PPQ) || self.parts.is_empty() || self.parts.len() > PARTS {
            return Err(INVALID);
        }
        if self.title.len() > 4096 || self.composer.len() > 4096 || self.lyricist.len() > 4096 || self.warnings.len() > 256 {
            return Err(LIMIT);
        }
        let count = self.parts[0].bars.len();
        if count == 0 || count > BARS || count * self.parts.len() > 65536 {
            return Err(LIMIT);
        }
        let mut next = self.parts.iter().flat_map(|p| &p.bars).flat_map(|b| &b.notes).map(|n| n.id).max().unwrap_or(0);
        if next > 1_000_000_000 {
            return Err(LIMIT);
        }
        let mut total = 0;
        let mut lengths = Vec::new();
        let mut bar_ids = BTreeSet::new();
        let mut ids = BTreeSet::new();
        for (pi, part) in self.parts.iter_mut().enumerate() {
            if part.name.len() > 512 || part.bars.len() != count
                || (!drums(&part.sound) && instrument(&part.sound).is_none()) {
                return Err(INVALID);
            }
            for (i, bar) in part.bars.iter_mut().enumerate() {
                if bar.len == 0 || bar.len > bar.meter(self.ppq)? || !(-7..=7).contains(&bar.fifths)
                    || bar.clefs.iter().any(|s| !CLEFS.contains(&s.as_str())) || bar.nav.repeat > 16
                    || bar.tempos.len() > 256 || bar.tempos.iter().any(|(at, bpm)| *at >= bar.len || !(5.0..=600.0).contains(bpm))
                {
                    return Err(INVALID);
                }
                if pi == 0 {
                    if bar.id == 0 || bar.id > 1_000_000_000 || !bar_ids.insert(bar.id) {
                        return Err(INVALID);
                    }
                    lengths.push((bar.id, bar.len));
                } else if lengths[i] != (bar.id, bar.len) {
                    return Err("The parts have different bar lengths.");
                }
                bar.fill(self.ppq)?;
                total += bar.notes.len();
                if total > NOTES || bar.notes.len() > 1024 {
                    return Err(LIMIT);
                }
                for note in &mut bar.notes {
                    if note.pitch.is_some() && !note.grace && !value::exact(note, self.ppq) {
                        self.warnings.insert("Unusual lengths use the nearest written value. Playback keeps their timing".into());
                    }
                    if note.id == 0 {
                        next += 1;
                        note.id = next;
                    }
                    if !ids.insert(note.id) {
                        return Err(INVALID);
                    }
                }
            }
        }
        Ok(())
    }
}

/// Reads a MusicXML, compressed MusicXML (`.mxl`) or MIDI file, told apart by its first bytes, and checks it.
pub fn open(bytes: &[u8]) -> Result<Score> {
    if bytes.len() > FILE {
        return Err("Choose a file up to 16 MiB.");
    }
    let mut score = if bytes.starts_with(b"MThd") {
        midi::read(bytes)?
    } else if bytes.starts_with(b"PK") {
        xml::read(&archive::read(bytes)?)?
    } else {
        xml::read(bytes)?
    };
    score.check()?;
    Ok(score)
}

/// The instrument a part's `sound` names.
fn instrument(name: &str) -> Option<Instrument> {
    serde_json::from_value(serde_json::Value::String(name.into())).ok()
}

/// A score from its JSON form, checked.
pub fn from_json(text: &str) -> Result<Score> {
    let mut score: Score = serde_json::from_str(text).map_err(|_| INVALID)?;
    score.check()?;
    Ok(score)
}

#[cfg(test)]
mod tests;
