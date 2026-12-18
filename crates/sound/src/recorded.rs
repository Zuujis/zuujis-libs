//! The recorded instruments: real players' notes from CC0 sample libraries (scripts/sounds.py picks and trims
//! them; banks.rs says where each note is). The app fetches an instrument's file when it needs it and hands
//! it to [`load`]; until then, and for the instruments with no recording, the synthesizer in [`crate::synth`]
//! plays. A note is the recorded note nearest in pitch, stretched to the exact pitch from its measured tuning.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::f64::consts::FRAC_PI_2;
use std::rc::Rc;

use crate::banks;
use crate::synth::{self, Instrument, Kit};

/// One recorded note: the note it plays (for a drum kit, which drum), how many cents sharp it was measured, and
/// where it is in its bank's file.
pub struct Zone {
    /// The note it plays, or for a drum kit which drum.
    pub note: u8,
    /// How many cents sharp it was measured.
    pub cents: f32,
    /// Its first sample in the file.
    pub start: usize,
    /// How many samples it lasts.
    pub len: usize,
}

/// One file of recorded notes.
pub struct Bank {
    /// The file's name.
    pub file: &'static str,
    /// The start of the file's SHA-256, so a web app can ask for it at an address that never changes what it holds.
    pub version: &'static str,
    /// How many samples the file holds, at [`FILE_RATE`].
    pub samples: usize,
    /// Whether its notes keep sounding as long as they are held (blown or bowed), so a long note loops.
    pub held: bool,
    /// The notes in the file.
    pub zones: &'static [Zone],
}

/// Samples a second in every recording.
pub const FILE_RATE: f64 = 44_100.0;

/// Every recording.
pub const ALL: [&Bank; 34] = [
    &banks::PIANO,
    &banks::GUITAR,
    &banks::BASS,
    &banks::STRINGS,
    &banks::FLUTE,
    &banks::MARIMBA,
    &banks::VIBES,
    &banks::CHURCHORGAN,
    &banks::DRUMS,
    &banks::FELTPIANO,
    &banks::ACOUSTIC,
    &banks::NYLON,
    &banks::UPRIGHTBASS,
    &banks::HARP,
    &banks::HARPSICHORD,
    &banks::VIOLIN,
    &banks::TRUMPET,
    &banks::TROMBONE,
    &banks::HORN,
    &banks::TUBA,
    &banks::CLARINET,
    &banks::OBOE,
    &banks::BASSOON,
    &banks::SAX,
    &banks::XYLOPHONE,
    &banks::GLOCKENSPIEL,
    &banks::CELLO,
    &banks::VIOLA,
    &banks::DOUBLEBASS,
    &banks::PICCOLO,
    &banks::TIMPANI,
    &banks::MARCHING_SNARE,
    &banks::MARCHING_BASS,
    &banks::MARCHING_TENORS,
];

/// The recording of an instrument, if it has one.
pub fn bank(instrument: Instrument) -> Option<&'static Bank> {
    match instrument {
        Instrument::Piano => Some(&banks::PIANO),
        Instrument::Guitar => Some(&banks::GUITAR),
        Instrument::Bass => Some(&banks::BASS),
        Instrument::Strings => Some(&banks::STRINGS),
        Instrument::Flute => Some(&banks::FLUTE),
        Instrument::Marimba => Some(&banks::MARIMBA),
        Instrument::Vibes => Some(&banks::VIBES),
        Instrument::Churchorgan => Some(&banks::CHURCHORGAN),
        Instrument::Feltpiano => Some(&banks::FELTPIANO),
        Instrument::Acoustic => Some(&banks::ACOUSTIC),
        Instrument::Nylon => Some(&banks::NYLON),
        Instrument::Uprightbass => Some(&banks::UPRIGHTBASS),
        Instrument::Harp => Some(&banks::HARP),
        Instrument::Harpsichord => Some(&banks::HARPSICHORD),
        Instrument::Violin => Some(&banks::VIOLIN),
        Instrument::Trumpet => Some(&banks::TRUMPET),
        Instrument::Trombone => Some(&banks::TROMBONE),
        Instrument::Horn => Some(&banks::HORN),
        Instrument::Tuba => Some(&banks::TUBA),
        Instrument::Clarinet => Some(&banks::CLARINET),
        Instrument::Oboe => Some(&banks::OBOE),
        Instrument::Bassoon => Some(&banks::BASSOON),
        Instrument::Sax => Some(&banks::SAX),
        Instrument::Xylophone => Some(&banks::XYLOPHONE),
        Instrument::Glockenspiel => Some(&banks::GLOCKENSPIEL),
        Instrument::Cello => Some(&banks::CELLO),
        Instrument::Viola => Some(&banks::VIOLA),
        Instrument::Doublebass => Some(&banks::DOUBLEBASS),
        Instrument::Piccolo => Some(&banks::PICCOLO),
        Instrument::Timpani => Some(&banks::TIMPANI),
        _ => None,
    }
}

/// The recording of a drum kit, if it has one.
pub fn kit_bank(kit: Kit) -> Option<&'static Bank> {
    match kit {
        Kit::Studio => Some(&banks::DRUMS),
        _ => None,
    }
}

thread_local! {
    static LOADED: RefCell<HashMap<&'static str, Rc<Vec<f32>>>> = RefCell::new(HashMap::new());
    static GENERATION: Cell<u32> = const { Cell::new(0) };
}

/// Takes one of the recording files (Ogg Vorbis, named as in [`ALL`]) and keeps its samples for every note after this.
pub fn load(file: &str, bytes: &[u8]) -> Result<(), String> {
    let Some(bank) = ALL.iter().find(|b| b.file == file) else {
        return Err(format!("{file} is not one of the recordings"));
    };
    let pcm = decode(bytes)?;
    if pcm.len() < bank.samples {
        return Err(format!("{file} is shorter than it should be"));
    }
    LOADED.with(|l| l.borrow_mut().insert(bank.file, Rc::new(pcm)));
    GENERATION.with(|g| g.set(g.get() + 1));
    Ok(())
}

/// Changes whenever a recording arrives, so that notes kept from before are made again.
pub fn generation() -> u32 {
    GENERATION.with(Cell::get)
}

fn samples_of(bank: &Bank) -> Option<Rc<Vec<f32>>> {
    LOADED.with(|l| l.borrow().get(bank.file).cloned())
}

/// Whether a recording has been handed to [`load`].
pub fn is_loaded(bank: Option<&Bank>) -> bool {
    bank.is_some_and(|b| samples_of(b).is_some())
}

fn decode(bytes: &[u8]) -> Result<Vec<f32>, String> {
    let mut reader =
        lewton::inside_ogg::OggStreamReader::new(std::io::Cursor::new(bytes)).map_err(|e| e.to_string())?;
    if reader.ident_hdr.audio_channels != 1 || f64::from(reader.ident_hdr.audio_sample_rate) != FILE_RATE {
        return Err("a recording must be mono at 44,100 samples a second".into());
    }
    let mut out = Vec::new();
    while let Some(packet) = reader.read_dec_packet_generic::<Vec<Vec<f32>>>().map_err(|e| e.to_string())? {
        if let Some(channel) = packet.into_iter().next() {
            out.extend(channel);
        }
    }
    Ok(out)
}

/// How long a note takes to stop once let go: a piano's damper, a hand on a string, the end of a breath. A marimba
/// has no damper and a vibraphone is played with its pedal down, so theirs ring on, as do a harp's strings and
/// struck bells and bars.
fn release(instrument: Instrument) -> f64 {
    match instrument {
        Instrument::Piano | Instrument::Feltpiano => 0.3,
        Instrument::Guitar | Instrument::Acoustic | Instrument::Nylon | Instrument::Harpsichord => 0.15,
        Instrument::Bass | Instrument::Uprightbass => 0.12,
        Instrument::Strings | Instrument::Violin | Instrument::Viola | Instrument::Cello | Instrument::Doublebass => 0.35,
        Instrument::Flute
        | Instrument::Piccolo
        | Instrument::Clarinet
        | Instrument::Oboe
        | Instrument::Bassoon
        | Instrument::Sax => 0.15,
        Instrument::Trumpet | Instrument::Trombone | Instrument::Horn | Instrument::Tuba => 0.15,
        Instrument::Churchorgan => 0.3,
        _ => 3.0,
    }
}

/// One note, as [`synth::note`] gives it, from the recording when it has arrived.
pub fn note(instrument: Instrument, midi: u8, held: f64, velocity: f32, rate: f64) -> Vec<f32> {
    let recorded = bank(instrument).and_then(|b| Some((b, samples_of(b)?)));
    let Some((bank, pcm)) = recorded else {
        let stands_in = if instrument == Instrument::Churchorgan { Instrument::Organ } else { instrument };
        return synth::note(stands_in, midi, held, velocity, rate);
    };
    let zone = nearest(bank, midi);
    let semitones = f64::from(midi) - f64::from(zone.note) - f64::from(zone.cents) / 100.0;
    let step = 2f64.powf(semitones / 12.0) * FILE_RATE / rate;
    let held = held.max(0.03);
    let release = release(instrument);
    let wanted = ((held + release) * rate).ceil() as usize;
    let source = &pcm[zone.start..zone.start + zone.len];
    let source = if bank.held { looped(source, (wanted as f64 * step) as usize + 4) } else { source.to_vec() };
    let natural = ((source.len() as f64 - 3.0) / step).floor().max(0.0) as usize;
    let len = wanted.min(natural);
    let gain = 0.2 + 0.8 * velocity.clamp(0.0, 1.0);
    let let_go = (held * rate) as usize;
    let fade = release * rate;
    let mut out = Vec::with_capacity(len);
    for i in 0..len {
        let mut s = cubic(&source, i as f64 * step) * gain;
        if i > let_go {
            let t = (i - let_go) as f64 / fade;
            s *= (1.0 - t).max(0.0).powi(2) as f32;
        }
        if i < 44 {
            s *= i as f32 / 44.0;
        }
        out.push(s);
    }
    out
}

fn nearest(bank: &Bank, midi: u8) -> &'static Zone {
    let zones: &'static [Zone] = bank.zones;
    let mut best = &zones[0];
    for zone in zones {
        if zone.note.abs_diff(midi) < best.note.abs_diff(midi) {
            best = zone;
        }
    }
    best
}

/// A held note's recording made at least `need` samples long by repeating its steady middle, each repeat
/// crossfaded into the last.
fn looped(source: &[f32], need: usize) -> Vec<f32> {
    let end = source.len().saturating_sub((0.25 * FILE_RATE) as usize);
    let begin = source.len() * 35 / 100;
    let blend = (0.12 * FILE_RATE) as usize;
    if need <= end || end < begin + 3 * blend {
        return source.to_vec();
    }
    let mut out = source[..end].to_vec();
    let middle = &source[begin..end];
    while out.len() < need {
        let at = out.len() - blend;
        for (i, s) in middle[..blend].iter().enumerate() {
            let t = (i as f64 + 0.5) / blend as f64 * FRAC_PI_2;
            out[at + i] = out[at + i] * t.cos() as f32 + s * t.sin() as f32;
        }
        out.extend_from_slice(&middle[blend..]);
    }
    out
}

/// The sound between samples, by a Catmull-Rom curve through the four nearest.
fn cubic(source: &[f32], at: f64) -> f32 {
    let i = at.floor() as usize;
    let t = (at - at.floor()) as f32;
    let get = |j: isize| -> f32 {
        let j = i as isize + j;
        if j < 0 { 0.0 } else { source.get(j as usize).copied().unwrap_or(0.0) }
    };
    let (p0, p1, p2, p3) = (get(-1), get(0), get(1), get(2));
    p1 + 0.5 * t * (p2 - p0 + t * (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3 + t * (3.0 * (p1 - p2) + p3 - p0)))
}

/// How much to turn an instrument up or down, as [`synth::balance`] does, for the sound it has now.
pub fn balance(instrument: Instrument, rate: f64) -> f32 {
    let (low, high) = instrument.range();
    let middle = (((u16::from(low) + u16::from(high)) / 2) as u8).clamp(40, 72);
    let sound = note(instrument, middle, 1.0, 1.0, rate);
    let window = &sound[..((0.5 * rate) as usize).min(sound.len())];
    let rms = (window.iter().map(|s| f64::from(*s).powi(2)).sum::<f64>() / window.len().max(1) as f64).sqrt();
    if rms > 0.0 { (0.15 / rms) as f32 } else { 1.0 }
}

/// One drum, as [`synth::drum`] gives it, from the recording when it has arrived.
pub fn drum(kit: Kit, drum: usize, velocity: f32, rate: f64) -> Vec<f32> {
    let recorded = kit_bank(kit).and_then(|b| Some((b, samples_of(b)?)));
    let Some((bank, pcm)) = recorded else {
        return synth::drum(kit, drum, velocity, rate);
    };
    let Some(zone) = bank.zones.iter().find(|z| usize::from(z.note) == drum.min(3)) else {
        return synth::drum(kit, drum, velocity, rate);
    };
    let source = &pcm[zone.start..zone.start + zone.len];
    let step = FILE_RATE / rate;
    let len = ((source.len() as f64 - 3.0) / step).max(0.0) as usize;
    let mut out: Vec<f32> = (0..len).map(|i| cubic(source, i as f64 * step)).collect();
    let peak = out.iter().fold(0f32, |m, s| m.max(s.abs()));
    let target = synth::DRUM_PEAK[drum.min(3)] * velocity;
    if peak > 0.0 {
        out.iter_mut().for_each(|s| *s *= target / peak);
    }
    out
}

/// A marching drum's recording and the key it plays when a note names none (MuseScore Drumline keys).
pub fn marching(sound: &str) -> Option<(&'static Bank, u8)> {
    match sound {
        "marching-snare" => Some((&banks::MARCHING_SNARE, 60)),
        "marching-bass" => Some((&banks::MARCHING_BASS, 66)),
        "marching-tenors" => Some((&banks::MARCHING_TENORS, 63)),
        _ => None,
    }
}

/// One stroke of a marching drum: the key's own recording, or the plain hit when the key has none. The sounds
/// keep the levels they were recorded at, set so the plain hit peaks at `velocity`. Until the recording
/// arrives a studio drum stands in.
pub fn marching_hit(sound: &str, key: u8, velocity: f32, rate: f64) -> Vec<f32> {
    let Some((bank, plain)) = marching(sound) else { return Vec::new() };
    let stand_in = if sound == "marching-bass" { 0 } else { 1 };
    let Some(pcm) = samples_of(bank) else { return synth::drum(Kit::Studio, stand_in, velocity, rate) };
    let zone = |note: u8| bank.zones.iter().find(|z| z.note == note);
    let (Some(chosen), Some(reference)) = (zone(key).or_else(|| zone(plain)), zone(plain)) else {
        return synth::drum(Kit::Studio, stand_in, velocity, rate);
    };
    let reference = &pcm[reference.start..reference.start + reference.len];
    let peak = reference.iter().fold(0f32, |m, s| m.max(s.abs()));
    let source = &pcm[chosen.start..chosen.start + chosen.len];
    let step = FILE_RATE / rate;
    let len = ((source.len() as f64 - 3.0) / step).max(0.0) as usize;
    let gain = if peak > 0.0 { 0.8 * velocity / peak } else { 0.0 };
    (0..len).map(|i| (cubic(source, i as f64 * step) * gain).clamp(-1.0, 1.0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::{hz, tests::strongest_near};

    const RATE: f64 = 44_100.0;

    /// The folder of recordings, which is not in git: `ZUUJIS_SOUNDS`, or `sounds/` at the top of the repository
    /// (where scripts/sounds.py writes them). Tests that need them are skipped when it is missing.
    fn folder() -> Option<std::path::PathBuf> {
        let given = std::env::var_os("ZUUJIS_SOUNDS").map(std::path::PathBuf::from);
        let folder = given.unwrap_or_else(|| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../sounds"));
        let found = folder.is_dir();
        if !found {
            eprintln!("skipped: no recordings at {}", folder.display());
        }
        found.then_some(folder)
    }

    /// Loads every recording, as an app would, and says whether they were there.
    fn load_all() -> bool {
        let Some(folder) = folder() else { return false };
        for bank in ALL {
            let path = folder.join(bank.file);
            let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            load(bank.file, &bytes).unwrap();
        }
        true
    }

    #[test]
    fn every_recording_decodes_to_the_length_its_bank_gives() {
        let Some(folder) = folder() else { return };
        for bank in ALL {
            let pcm = decode(&std::fs::read(folder.join(bank.file)).unwrap()).unwrap();
            assert!(
                pcm.len() >= bank.samples && pcm.len() < bank.samples + 4096,
                "{} decodes to {} samples, not {}",
                bank.file,
                pcm.len(),
                bank.samples
            );
            for zone in bank.zones {
                assert!(zone.start + zone.len <= bank.samples);
            }
        }
    }

    #[test]
    fn a_file_that_is_not_a_recording_is_refused() {
        assert!(load("piano.ogg", b"not a sound").is_err());
        assert!(load("other.ogg", b"OggS").is_err());
    }

    /// How many cents from `midi` a note is heard, measured as scripts/sounds.py measured the recordings: the
    /// average of its first six harmonics, each weighted by its strength, leaving out any under a tenth of the
    /// strongest (a marimba bar has none at two or three times its note).
    fn heard(sound: &[f32], midi: u8, seconds: f64) -> f64 {
        let partials: Vec<(f64, f64)> = (1..=6)
            .map(|k| f64::from(k) * hz(midi))
            .filter(|f| *f < 16_000.0)
            .map(|f| {
                let (cents, power) = strongest_near(sound, f, RATE, seconds);
                (cents, power.sqrt())
            })
            .collect();
        let strongest = partials.iter().fold(0f64, |m, p| m.max(p.1));
        let loud = partials.iter().filter(|p| p.1 >= 0.1 * strongest);
        let (sum, weight) = loud.fold((0.0, 0.0), |(s, w), p| (s + p.0 * p.1, w + p.1));
        sum / weight
    }

    #[test]
    fn every_recorded_instrument_is_in_tune_across_the_notes_songs_use() {
        if !load_all() {
            return;
        }
        let mut wrong = Vec::new();
        for instrument in Instrument::ALL {
            let Some(bank) = bank(instrument) else { continue };
            let (low, high) = instrument.range();
            let (low, high) = (low.max(31), high.min(81));
            let mut notes: Vec<u8> = (low..=high).step_by(5).collect();
            notes.push(high);
            for midi in notes {
                // The same stretch of each note scripts/sounds.py measured: 0.6 s from the start, or 1.2 s after the first 0.3.
                let seconds = if bank.held { 1.2 } else { 0.6 };
                let sound = note(instrument, midi, seconds + 0.6, 0.8, RATE);
                // Bowed and blown notes sway in pitch, so they are looked at after the start and for longer.
                // strongest_near itself skips the first 0.05 s, so 0.25 more starts at 0.3 s, where sounds.py
                // looked; a cello's vibrato moves its upper harmonics by 15 cents within 50 ms.
                let skip = if bank.held { (0.25 * RATE) as usize } else { 0 };
                let off = if instrument == Instrument::Timpani {
                    // A kettledrum's overtones are not whole multiples of its note, so its note itself is measured,
                    // just after the stroke, as scripts/sounds.py measured it.
                    // Its pitch falls a few cents in the first tenth of a second, so look as early as we can (0.05 s).
                    strongest_near(&sound, hz(midi), RATE, seconds).0
                } else {
                    heard(&sound[skip..], midi, seconds)
                };
                // A kettledrum's note glides as the stroke dies, so it is allowed as much as a held note.
                let allowed = if bank.held || instrument == Instrument::Timpani { 6.0 } else { 4.0 };
                if off.abs() > allowed {
                    wrong.push(format!("{} at MIDI {midi} is {off:.1} cents off", instrument.name()));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn a_long_held_note_keeps_sounding_and_then_stops() {
        if !load_all() {
            return;
        }
        for instrument in [Instrument::Flute, Instrument::Strings, Instrument::Churchorgan] {
            let sound = note(instrument, 67, 8.0, 0.8, RATE);
            let at = |t: f64| {
                let i = (t * RATE) as usize;
                let w = &sound[i..i + 4410];
                (w.iter().map(|s| s * s).sum::<f32>() / w.len() as f32).sqrt()
            };
            assert!(sound.len() as f64 / RATE > 8.0, "{} is too short", instrument.name());
            assert!(at(7.5) > 0.3 * at(1.0), "{} fades while held", instrument.name());
            assert!(sound.iter().all(|s| s.is_finite()));
            assert!(sound[sound.len() - 10..].iter().all(|s| s.abs() < 1e-3));
        }
    }

    #[test]
    fn the_recorded_drums_are_each_drum() {
        if !load_all() {
            return;
        }
        for d in 0..4 {
            let sound = drum(Kit::Studio, d, 1.0, RATE);
            let peak = sound.iter().fold(0f32, |m, s| m.max(s.abs()));
            assert!((peak - synth::DRUM_PEAK[d]).abs() < 1e-3);
            assert!(sound.len() > 4410);
        }
    }

    #[test]
    fn marching_drums_play_each_key_and_the_plain_hit_otherwise() {
        if !load_all() {
            return;
        }
        for name in ["marching-snare", "marching-bass", "marching-tenors"] {
            let (bank, plain) = marching(name).unwrap();
            let hit = marching_hit(name, plain, 1.0, RATE);
            let peak = hit.iter().fold(0f32, |m, s| m.max(s.abs()));
            assert!((peak - 0.8).abs() < 0.01, "{name}: {peak}");
            for zone in bank.zones {
                let sound = marching_hit(name, zone.note, 1.0, RATE);
                assert!(sound.len() > 4000 && sound.iter().any(|s| s.abs() > 0.02), "{name} {}", zone.note);
            }
            assert_eq!(marching_hit(name, 0, 1.0, RATE), hit, "{name}: a key it has not falls back");
        }
        assert!(marching_hit("studio", 60, 1.0, RATE).is_empty());
    }
}
