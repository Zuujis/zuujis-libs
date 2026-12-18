//! The synthesized instruments. The recorded ones (`recorded`) play these until their recording has
//! arrived, and the rest are only these: the acoustic ones from how the real
//! instrument makes its sound (a struck stiff string, a plucked string, a tuned bar, a blown pipe), the electronic
//! ones from a synthesizer's usual parts. An app plays these samples and writes the same ones to files, so music
//! sounds the same everywhere. The tests hold each one to its note's frequency.

use std::f64::consts::{PI, TAU};

use serde::{Deserialize, Serialize};

/// An instrument. The lowercase name is what saved files hold.
#[allow(missing_docs)] // Each variant is the instrument it names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Instrument {
    Piano,
    Epiano,
    Organ,
    Guitar,
    Bass,
    Strings,
    Pad,
    Flute,
    Marimba,
    Vibes,
    Lead,
    Chip,
    Soft,
    Synthbass,
    Churchorgan,
    // Recorded instruments added later go at the end, so the ones before keep their numbers.
    Acoustic,
    Nylon,
    Feltpiano,
    Harpsichord,
    Harp,
    Glockenspiel,
    Xylophone,
    Trumpet,
    Trombone,
    Horn,
    Tuba,
    Clarinet,
    Oboe,
    Bassoon,
    Sax,
    Violin,
    Uprightbass,
    Cello,
    Viola,
    Doublebass,
    Piccolo,
    Timpani,
}

impl Instrument {
    /// Every instrument, in the order pickers list them.
    pub const ALL: [Instrument; 37] = [
        Instrument::Piano,
        Instrument::Feltpiano,
        Instrument::Epiano,
        Instrument::Harpsichord,
        Instrument::Organ,
        Instrument::Churchorgan,
        Instrument::Acoustic,
        Instrument::Nylon,
        Instrument::Guitar,
        Instrument::Bass,
        Instrument::Uprightbass,
        Instrument::Harp,
        Instrument::Strings,
        Instrument::Violin,
        Instrument::Viola,
        Instrument::Cello,
        Instrument::Doublebass,
        Instrument::Trumpet,
        Instrument::Trombone,
        Instrument::Horn,
        Instrument::Tuba,
        Instrument::Piccolo,
        Instrument::Flute,
        Instrument::Clarinet,
        Instrument::Oboe,
        Instrument::Bassoon,
        Instrument::Sax,
        Instrument::Marimba,
        Instrument::Vibes,
        Instrument::Xylophone,
        Instrument::Glockenspiel,
        Instrument::Timpani,
        Instrument::Pad,
        Instrument::Lead,
        Instrument::Chip,
        Instrument::Soft,
        Instrument::Synthbass,
    ];

    /// The name to show.
    pub fn name(self) -> &'static str {
        match self {
            Instrument::Piano => "Piano",
            Instrument::Epiano => "Electric piano",
            Instrument::Organ => "Organ",
            Instrument::Churchorgan => "Church organ",
            Instrument::Guitar => "Electric guitar",
            Instrument::Acoustic => "Acoustic guitar",
            Instrument::Nylon => "Nylon-string guitar",
            Instrument::Feltpiano => "Felt piano",
            Instrument::Harpsichord => "Harpsichord",
            Instrument::Harp => "Harp",
            Instrument::Glockenspiel => "Glockenspiel",
            Instrument::Xylophone => "Xylophone",
            Instrument::Trumpet => "Trumpet",
            Instrument::Trombone => "Trombone",
            Instrument::Horn => "French horn",
            Instrument::Tuba => "Tuba",
            Instrument::Clarinet => "Clarinet",
            Instrument::Oboe => "Oboe",
            Instrument::Bassoon => "Bassoon",
            Instrument::Sax => "Tenor sax",
            Instrument::Violin => "Violin",
            Instrument::Uprightbass => "Upright bass",
            Instrument::Cello => "Cello",
            Instrument::Viola => "Viola",
            Instrument::Doublebass => "Double bass",
            Instrument::Piccolo => "Piccolo",
            Instrument::Timpani => "Timpani",
            Instrument::Bass => "Bass guitar",
            Instrument::Strings => "Strings",
            Instrument::Pad => "Warm pad",
            Instrument::Flute => "Flute",
            Instrument::Marimba => "Marimba",
            Instrument::Vibes => "Vibraphone",
            Instrument::Lead => "Synth lead",
            Instrument::Chip => "Chip",
            Instrument::Soft => "Soft synth",
            Instrument::Synthbass => "Synth bass",
        }
    }

    /// The lowest and highest notes it plays, as MIDI numbers at sounding pitch: the real instrument's range
    /// (an 88-key piano, a 73-key electric piano, an electric guitar with 19 frets, a four-string bass with 24,
    /// a flute from middle C, a 4.3-octave marimba, a 3-octave vibraphone, a church organ's 61-key keyboard), or for a synthesizer sound, the notes
    /// it is made for. The orchestral ranges are the usual ones in orchestration books, for the B flat trumpet,
    /// clarinet and tenor sax as they sound (a tone, a tone and a ninth below what is written); the glockenspiel
    /// sounds two octaves and the xylophone one above what is written, and these are their sounding notes.
    pub fn range(self) -> (u8, u8) {
        match self {
            Instrument::Piano => (21, 108),
            Instrument::Epiano => (28, 100),
            Instrument::Organ => (24, 96),
            Instrument::Churchorgan => (36, 96),
            Instrument::Guitar => (40, 83),
            // A steel-string guitar with 20 frets, a classical one with 19.
            Instrument::Acoustic => (40, 84),
            Instrument::Nylon => (40, 79),
            Instrument::Feltpiano => (21, 108),
            // A five-octave harpsichord, F1 to F6.
            Instrument::Harpsichord => (29, 89),
            // A concert harp's 47 strings, C1 to G7.
            Instrument::Harp => (24, 103),
            // G5 to C8 sounding.
            Instrument::Glockenspiel => (79, 108),
            // F4 to C8 sounding, a 3.5-octave xylophone.
            Instrument::Xylophone => (65, 108),
            // E3 to B flat 5.
            Instrument::Trumpet => (52, 82),
            // A tenor trombone, E2 to F5.
            Instrument::Trombone => (40, 77),
            // B1 to F5.
            Instrument::Horn => (35, 77),
            // D1 to F4.
            Instrument::Tuba => (26, 65),
            // D3 to B flat 6.
            Instrument::Clarinet => (50, 94),
            // B flat 3 to A6.
            Instrument::Oboe => (58, 93),
            // B flat 1 to E flat 5.
            Instrument::Bassoon => (34, 75),
            // A flat 2 to E5.
            Instrument::Sax => (44, 76),
            // G3, the open G string, to E7.
            Instrument::Violin => (55, 100),
            // E1 to G4.
            Instrument::Uprightbass => (28, 67),
            // C2, the open C string, to A5.
            Instrument::Cello => (36, 81),
            // C3, the open C string, to E6.
            Instrument::Viola => (48, 88),
            // Bowed, E1 to G4, sounding an octave below the written part.
            Instrument::Doublebass => (28, 67),
            // D5 to C8, sounding an octave above the written part.
            Instrument::Piccolo => (74, 108),
            // D2 to C4 across the usual four drums.
            Instrument::Timpani => (38, 60),
            Instrument::Bass => (28, 67),
            Instrument::Strings => (28, 103),
            Instrument::Pad => (36, 96),
            Instrument::Flute => (60, 96),
            Instrument::Marimba => (45, 96),
            Instrument::Vibes => (53, 89),
            Instrument::Lead => (36, 108),
            Instrument::Chip => (24, 108),
            Instrument::Soft => (24, 108),
            Instrument::Synthbass => (24, 60),
        }
    }

    /// Whether it reaches every note from `low` to `high`.
    pub fn plays(self, low: u8, high: u8) -> bool {
        let (lowest, highest) = self.range();
        lowest <= low && high <= highest
    }

    /// The General MIDI program, counted from 0, that other music apps use for it.
    pub fn program(self) -> u8 {
        match self {
            Instrument::Piano => 0,
            Instrument::Epiano => 4,
            Instrument::Organ => 16,
            Instrument::Churchorgan => 19,
            Instrument::Guitar => 27,
            Instrument::Acoustic => 25,
            Instrument::Nylon => 24,
            Instrument::Feltpiano => 0,
            Instrument::Harpsichord => 6,
            Instrument::Harp => 46,
            Instrument::Glockenspiel => 9,
            Instrument::Xylophone => 13,
            Instrument::Trumpet => 56,
            Instrument::Trombone => 57,
            Instrument::Horn => 60,
            Instrument::Tuba => 58,
            Instrument::Clarinet => 71,
            Instrument::Oboe => 68,
            Instrument::Bassoon => 70,
            Instrument::Sax => 66,
            Instrument::Violin => 40,
            Instrument::Uprightbass => 32,
            Instrument::Cello => 42,
            Instrument::Viola => 41,
            Instrument::Doublebass => 43,
            Instrument::Piccolo => 72,
            Instrument::Timpani => 47,
            Instrument::Bass => 33,
            Instrument::Strings => 48,
            Instrument::Pad => 89,
            Instrument::Flute => 73,
            Instrument::Marimba => 12,
            Instrument::Vibes => 11,
            Instrument::Lead => 81,
            Instrument::Chip => 80,
            Instrument::Soft => 79,
            Instrument::Synthbass => 38,
        }
    }
}

/// A drum kit.
#[allow(missing_docs)] // Each variant is the kit it names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kit {
    Studio,
    Electronic,
    Chip,
}

impl Kit {
    /// Every drum kit, in the order pickers list them.
    pub const ALL: [Kit; 3] = [Kit::Studio, Kit::Electronic, Kit::Chip];

    /// The name to show.
    pub fn name(self) -> &'static str {
        match self {
            Kit::Studio => "Drum kit",
            Kit::Electronic => "Drum machine",
            Kit::Chip => "Chip drums",
        }
    }
}

/// The frequency of a MIDI note, with A4 (69) at 440 Hz.
pub fn hz(midi: u8) -> f64 {
    440.0 * 2f64.powf((f64::from(midi) - 69.0) / 12.0)
}

fn samples(seconds: f64, rate: f64) -> usize {
    (seconds * rate).ceil().max(1.0) as usize
}

/// The same noise for the same note every time, so music renders identically.
struct Noise(u32);

impl Noise {
    fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(2_654_435_761) | 1)
    }

    fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (f64::from(x) / f64::from(u32::MAX) * 2.0 - 1.0) as f32
    }
}

/// A state-variable filter (the trapezoidal form, stable while its cutoff moves): low, band and high outputs.
#[derive(Default)]
struct Svf {
    ic1: f64,
    ic2: f64,
}

impl Svf {
    /// `g` from [`tune`]; `k` is 2 for no resonance, lower for more.
    fn run(&mut self, x: f64, g: f64, k: f64) -> [f64; 3] {
        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let a3 = g * a2;
        let v3 = x - self.ic2;
        let v1 = a1 * self.ic1 + a2 * v3;
        let v2 = self.ic2 + a2 * self.ic1 + a3 * v3;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        [v2, v1, x - k * v1 - v2]
    }
}

fn tune(cutoff: f64, rate: f64) -> f64 {
    (PI * cutoff.clamp(10.0, rate * 0.45) / rate).tan()
}

/// The correction that keeps a stepped wave's corner from aliasing (PolyBLEP).
fn blep(t: f64, dt: f64) -> f64 {
    if t < dt {
        let t = t / dt;
        t + t - t * t - 1.0
    } else if t > 1.0 - dt {
        let t = (t - 1.0) / dt;
        t * t + t + t + 1.0
    } else {
        0.0
    }
}

fn saw(phase: f64, dt: f64) -> f64 {
    2.0 * phase - 1.0 - blep(phase, dt)
}

/// A pulse high for `width` of each cycle, centred on zero.
fn pulse(phase: f64, dt: f64, width: f64) -> f64 {
    let naive = if phase < width { 1.0 } else { -1.0 };
    naive + blep(phase, dt) - blep((phase + 1.0 - width).fract(), dt) - (2.0 * width - 1.0)
}

/// Goes round once a cycle.
#[derive(Default)]
struct Phase(f64);

impl Phase {
    fn next(&mut self, step: f64) -> f64 {
        let now = self.0;
        self.0 = (self.0 + step).fract();
        now
    }
}

/// A sine that dies away, turned one sample at a time (cheaper than a sine for each sample).
struct Partial {
    c: f64,
    s: f64,
    dc: f64,
    ds: f64,
    amp: f64,
    decay: f64,
}

impl Partial {
    fn new(freq: f64, amp: f64, tau: f64, rate: f64) -> Self {
        let w = TAU * freq / rate;
        Self { c: 1.0, s: 0.0, dc: w.cos(), ds: w.sin(), amp, decay: (-1.0 / (tau * rate)).exp() }
    }

    fn next(&mut self) -> f64 {
        let out = self.s * self.amp;
        let c = self.c * self.dc - self.s * self.ds;
        self.s = self.c * self.ds + self.s * self.dc;
        self.c = c;
        self.amp *= self.decay;
        out
    }

    fn steady(&mut self) {
        let r = 1.0 / (self.c * self.c + self.s * self.s).sqrt();
        self.c *= r;
        self.s *= r;
    }
}

fn ring(partials: &mut [Partial], len: usize, rate: f64, held: f64, damp: f64) -> Vec<f32> {
    let off = held * rate;
    let let_go = (-1.0 / (damp * rate)).exp();
    let mut damper = 1.0;
    let mut out = Vec::with_capacity(len);
    for i in 0..len {
        if i % 512 == 0 {
            partials.iter_mut().for_each(Partial::steady);
        }
        if i as f64 >= off {
            damper *= let_go;
        }
        let sum: f64 = partials.iter_mut().map(Partial::next).sum();
        out.push((sum * damper) as f32);
    }
    out
}

/// Attack (linear), decay to sustain, and release (both exponential, as time constants), in seconds.
struct Envelope {
    attack: f64,
    decay: f64,
    sustain: f64,
    release: f64,
}

impl Envelope {
    fn level(&self, t: f64, held: f64) -> f64 {
        let on = |t: f64| {
            if t < self.attack {
                t / self.attack
            } else {
                self.sustain + (1.0 - self.sustain) * (-(t - self.attack) / self.decay).exp()
            }
        };
        if t < held { on(t) } else { on(held) * (-(t - held) / self.release).exp() }
    }

    /// How long a note lasts: held, then let go until it is 60 dB down.
    fn len(&self, held: f64, rate: f64) -> usize {
        samples(held + 7.0 * self.release, rate)
    }
}

/// One note, from the moment it starts: `held` seconds down, then let go. `velocity`, from 0 to 1, is how hard it
/// is played: it changes the tone as well as the loudness. It ends when it has died away.
pub fn note(instrument: Instrument, midi: u8, held: f64, velocity: f32, rate: f64) -> Vec<f32> {
    let f = hz(midi);
    let held = held.max(0.03);
    let vel = f64::from(velocity.clamp(0.05, 1.0));
    let mut noise = Noise::new(u32::from(midi) * 7919 + instrument as u32 * 104_729);
    let mut out = match instrument {
        Instrument::Piano | Instrument::Feltpiano => piano(f, midi, held, vel, rate, &mut noise),
        Instrument::Epiano => epiano(f, midi, held, vel, rate),
        Instrument::Organ | Instrument::Churchorgan => organ(f, held, rate, &mut noise),
        Instrument::Guitar | Instrument::Acoustic | Instrument::Nylon | Instrument::Harp | Instrument::Harpsichord => {
            let t60 = (4.0 * 2f64.powf(-(f64::from(midi) - 52.0) / 24.0)).clamp(0.8, 6.0);
            pluck(f, held, rate, &mut noise, t60, 1500.0 + 4000.0 * vel, 0.14)
        }
        Instrument::Bass | Instrument::Uprightbass => {
            let mut out = pluck(f, held, rate, &mut noise, 5.0, 500.0 + 1500.0 * vel, 0.2);
            darken(&mut out, 2500.0, rate);
            out
        }
        Instrument::Strings | Instrument::Violin | Instrument::Viola | Instrument::Cello | Instrument::Doublebass => {
            strings(f, held, vel, rate)
        }
        Instrument::Pad => pad(f, held, rate),
        Instrument::Flute | Instrument::Piccolo | Instrument::Clarinet | Instrument::Oboe | Instrument::Bassoon => {
            flute(f, held, rate, &mut noise)
        }
        Instrument::Marimba | Instrument::Xylophone => {
            let tau = (0.5 * 2f64.powf(-(f64::from(midi) - 60.0) / 24.0)).clamp(0.12, 1.2);
            bar(f, held, vel, rate, &mut noise, &[(1.0, 1.0, 1.0), (4.0, 0.35, 4.0), (10.0, 0.12, 10.0)], tau, None)
        }
        Instrument::Vibes | Instrument::Glockenspiel => {
            let tau = (2.5 * 2f64.powf(-(f64::from(midi) - 60.0) / 30.0)).clamp(0.8, 4.0);
            bar(f, held, vel, rate, &mut noise, &[(1.0, 1.0, 1.0), (4.0, 0.25, 5.0), (10.0, 0.05, 15.0)], tau, Some(0.12))
        }
        Instrument::Timpani => {
            // A kettledrum's air and head tune its main modes near 1 : 1.5 : 2; the first is the note heard.
            let tau = (1.2 * 2f64.powf(-(f64::from(midi) - 48.0) / 24.0)).clamp(0.7, 1.5);
            bar(f, held, vel, rate, &mut noise, &[(1.0, 1.0, 1.0), (1.5, 0.45, 1.6), (1.98, 0.25, 2.2)], tau, None)
        }
        Instrument::Lead
        | Instrument::Trumpet
        | Instrument::Trombone
        | Instrument::Horn
        | Instrument::Tuba
        | Instrument::Sax => lead(f, held, vel, rate),
        Instrument::Chip => {
            let envelope = Envelope { attack: 0.002, decay: 0.15, sustain: 0.75, release: 0.03 };
            let dt = f / rate;
            let mut phase = Phase::default();
            synth(&envelope, held, rate, || pulse(phase.next(dt), dt, 0.25))
        }
        Instrument::Soft => {
            let envelope = Envelope { attack: 0.015, decay: 0.15, sustain: 0.7, release: 0.06 };
            let dt = f / rate;
            let mut phase = Phase::default();
            synth(&envelope, held, rate, || {
                let p = phase.next(dt);
                1.0 - 4.0 * (p - 0.5).abs()
            })
        }
        Instrument::Synthbass => synthbass(f, held, vel, rate),
    };
    finish(&mut out, rate, velocity);
    out
}

/// Loudness by how hard, and a 5 ms fade at the very end so a note never stops with a click.
fn finish(out: &mut [f32], rate: f64, velocity: f32) {
    let fade = samples(0.005, rate).min(out.len());
    let len = out.len();
    for (i, s) in out.iter_mut().enumerate() {
        *s *= velocity;
        let left = len - i - 1;
        if left < fade {
            *s *= left as f32 / fade as f32;
        }
    }
}

fn darken(out: &mut [f32], cutoff: f64, rate: f64) {
    let a = (-TAU * cutoff / rate).exp() as f32;
    let mut low = 0.0;
    for s in out.iter_mut() {
        low = (1.0 - a) * *s + a * low;
        *s = low;
    }
}

/// A sustained synthesizer voice: one sample of the wave at a time, through an envelope.
fn synth(envelope: &Envelope, held: f64, rate: f64, mut wave: impl FnMut() -> f64) -> Vec<f32> {
    (0..envelope.len(held, rate)).map(|i| (wave() * envelope.level(i as f64 / rate, held)) as f32).collect()
}

/// A struck string: the partials of a stiff string (each a little sharper than a whole multiple, more so toward
/// the treble), weakest near the eighth where the hammer strikes, the higher ones dying sooner, two strings a
/// fraction of a cent apart, and the felt damper when the key comes up.
fn piano(f: f64, midi: u8, held: f64, vel: f64, rate: f64, noise: &mut Noise) -> Vec<f32> {
    let m = f64::from(midi);
    let stiffness = 0.0004 * 2f64.powf((m - 60.0) / 18.0);
    let tau = (2.0 * 2f64.powf(-(m - 60.0) / 24.0)).clamp(0.3, 6.0);
    let damp = (0.3 * 2f64.powf(-(m - 36.0) / 24.0)).clamp(0.06, 0.3);
    let bright = 1200.0 + 3500.0 * vel;
    let top = (rate * 0.45).min(14_000.0);
    let mut partials = Vec::new();
    for n in 1..=24 {
        let n = f64::from(n);
        // Scaled so the first partial is exactly the note.
        let freq = f * n * ((1.0 + stiffness * n * n) / (1.0 + stiffness)).sqrt();
        if freq > top {
            break;
        }
        let amp = (PI * n * 0.12).sin().abs() / n * (-(freq - f) / bright).exp();
        let tau_n = tau / (1.0 + 0.3 * (n - 1.0));
        if n <= 8.0 && midi >= 34 {
            partials.push(Partial::new(freq * 0.9997, amp / 2.0, tau_n, rate));
            partials.push(Partial::new(freq * 1.0003, amp / 2.0, tau_n, rate));
        } else {
            partials.push(Partial::new(freq, amp, tau_n, rate));
        }
    }
    let len = samples((held + 7.0 * damp).min(7.0 * tau), rate);
    let mut out = ring(&mut partials, len, rate, held, damp);
    // The hammer's knock, and a 2 ms rise as the felt meets the string.
    let mut knock = Svf::default();
    let g = tune(4.0 * f + 400.0, rate);
    let rise = 0.002 * rate;
    for (i, s) in out.iter_mut().enumerate() {
        let t = i as f64 / rate;
        let thump = if t < 0.03 { knock.run(f64::from(noise.next()), g, 2.0)[0] * 0.3 * vel * (-t / 0.004).exp() } else { 0.0 };
        *s = ((f64::from(*s) + thump) * (i as f64 / rise).min(1.0)) as f32;
    }
    out
}

/// An electric piano's tine and tone bar, as two-operator FM: the bark of a hard strike fades to a near-sine.
fn epiano(f: f64, midi: u8, held: f64, vel: f64, rate: f64) -> Vec<f32> {
    let tau = (1.6 * 2f64.powf(-(f64::from(midi) - 60.0) / 24.0)).clamp(0.4, 4.0);
    let damp = 0.08;
    let len = samples((held + 7.0 * damp).min(7.0 * tau), rate);
    let tine = 14.0 * f < rate * 0.45;
    let w = TAU * f / rate;
    (0..len)
        .map(|i| {
            let t = i as f64 / rate;
            let theta = w * i as f64;
            let index = vel * (1.4 * (-t / 0.25).exp() + 0.25);
            let mut y = (theta + index * theta.sin()).sin();
            if tine {
                y += 0.12 * vel * (-t / 0.012).exp() * (14.0 * theta).sin();
            }
            let level = (-t / tau).exp() * if t < held { 1.0 } else { (-(t - held) / damp).exp() };
            (y * level * (t / 0.001).min(1.0)) as f32
        })
        .collect()
}

/// A tonewheel organ's drawbars (16', 8', 5 1/3', 4', 2 2/3', 2'), with the key click.
fn organ(f: f64, held: f64, rate: f64, noise: &mut Noise) -> Vec<f32> {
    let bars = [(0.5, 0.45), (1.0, 1.0), (1.5, 0.6), (2.0, 0.5), (3.0, 0.3), (4.0, 0.3)];
    let bars: Vec<(f64, f64)> = bars.into_iter().filter(|(ratio, _)| ratio * f < rate * 0.45).collect();
    let envelope = Envelope { attack: 0.005, decay: 1.0, sustain: 1.0, release: 0.03 };
    let mut click = Svf::default();
    let g = tune(2000.0, rate);
    let mut i = 0usize;
    synth(&envelope, held, rate, || {
        let t = i as f64 / rate;
        i += 1;
        let tone: f64 = bars.iter().map(|(ratio, level)| level * (TAU * ratio * f * t).sin()).sum();
        let key = if t < 0.005 { click.run(f64::from(noise.next()), g, 1.0)[1] * 0.5 } else { 0.0 };
        tone * 0.4 + key
    })
}

/// A plucked string (Karplus-Strong): a burst of noise shaped by where the string is plucked goes round a loop one
/// period long, losing its highs each time; an all-pass filter tunes the loop to a fraction of a sample.
fn pluck(f: f64, held: f64, rate: f64, noise: &mut Noise, t60: f64, bright: f64, pick: f64) -> Vec<f32> {
    let period = rate / f;
    // The two-point average delays half a sample and the all-pass `frac`, kept between 0.1 and 1.1.
    let n = (period - 0.6).floor().max(1.0) as usize;
    let frac = period - 0.5 - n as f64;
    let c = ((1.0 - frac) / (1.0 + frac)) as f32;
    let lossy = (PI * f / rate).cos();
    let gain = (10f64.powf(-3.0 / (t60 * f)) / lossy).min(0.99995) as f32;
    let muted = (10f64.powf(-3.0 / (0.12 * f)) / lossy).min(0.999) as f32;
    let len = samples((held + 0.2).min(t60 * 1.1), rate);
    let off = (held * rate) as usize;

    let a = (-TAU * bright / rate).exp() as f32;
    let mut low = 0.0f32;
    let mut burst: Vec<f32> = (0..=n)
        .map(|_| {
            low = (1.0 - a) * noise.next() + a * low;
            low
        })
        .collect();
    let mean = burst.iter().sum::<f32>() / burst.len() as f32;
    burst.iter_mut().for_each(|s| *s -= mean);
    let p = ((pick * period).round() as usize).clamp(1, n);
    let excite: Vec<f32> = (0..burst.len() + p)
        .map(|i| burst.get(i).copied().unwrap_or(0.0) - i.checked_sub(p).and_then(|j| burst.get(j)).copied().unwrap_or(0.0))
        .collect();

    let mut y = vec![0f32; len];
    let (mut v_last, mut a_last) = (0f32, 0f32);
    for i in 0..len {
        let back = |k: usize, y: &[f32]| i.checked_sub(k).map_or(0.0, |j| y[j]);
        let v = 0.5 * (back(n, &y) + back(n + 1, &y));
        let ap = c * v + v_last - c * a_last;
        v_last = v;
        a_last = ap;
        let g = if i < off { gain } else { muted };
        y[i] = excite.get(i).copied().unwrap_or(0.0) + g * ap;
    }
    y
}

/// A tuned bar (marimba, vibraphone): partials at the ratios the bar is cut to, each dying at its own rate, and
/// the mallet's tap. `damp` is the vibraphone's damper pedal, lifted when the note ends; a marimba just rings.
#[allow(clippy::too_many_arguments)]
fn bar(f: f64, held: f64, vel: f64, rate: f64, noise: &mut Noise, modes: &[(f64, f64, f64)], tau: f64, damp: Option<f64>) -> Vec<f32> {
    let mut partials: Vec<Partial> = modes
        .iter()
        .filter(|(ratio, _, _)| ratio * f < rate * 0.45)
        .map(|&(ratio, amp, slower)| Partial::new(ratio * f, amp * if ratio > 1.0 { vel } else { 1.0 }, tau / slower, rate))
        .collect();
    let (held, damp) = match damp {
        Some(damp) => (held, damp),
        None => (7.0 * tau, 1.0),
    };
    let len = samples((held + 7.0 * damp).min(7.0 * tau), rate);
    let mut out = ring(&mut partials, len, rate, held, damp);
    let mut tap = Svf::default();
    let g = tune(3000.0, rate);
    for (i, s) in out.iter_mut().enumerate().take(samples(0.004, rate)) {
        let t = i as f64 / rate;
        *s += (tap.run(f64::from(noise.next()), g, 2.0)[0] * 0.2 * vel * (-t / 0.001).exp()) as f32;
    }
    out
}

/// Vibrato that starts after `delay` seconds and grows over `grow`: `depth` is a fraction of the frequency.
fn vibrato(t: f64, delay: f64, grow: f64, speed: f64, depth: f64) -> f64 {
    let amount = ((t - delay) / grow).clamp(0.0, 1.0);
    1.0 + depth * amount * (TAU * speed * t).sin()
}

/// Voices a few cents either side of one on the note, quieter, as in an ensemble: the ear hears the middle one.
const CHORUS: [f64; 3] = [0.6, 1.0, 0.6];

/// A string section: three bowed voices a few cents apart, softened above the tone, slow to start, with vibrato.
fn strings(f: f64, held: f64, vel: f64, rate: f64) -> Vec<f32> {
    let envelope = Envelope { attack: 0.18, decay: 0.5, sustain: 0.85, release: 0.25 };
    let detune = [2f64.powf(-6.0 / 1200.0), 1.0, 2f64.powf(6.0 / 1200.0)];
    let mut phases = [Phase(0.0), Phase(0.37), Phase(0.71)];
    let mut filter = Svf::default();
    let g = tune((f * 6.0 + 800.0).min(7000.0) * (0.7 + 0.3 * vel), rate);
    let mut i = 0usize;
    synth(&envelope, held, rate, || {
        let t = i as f64 / rate;
        i += 1;
        let bend = vibrato(t, 0.3, 0.4, 5.5, 0.0025);
        let sum: f64 = detune.iter().zip(&mut phases).zip(CHORUS).map(|((d, p), level)| {
            let dt = f * d * bend / rate;
            level * saw(p.next(dt), dt)
        }).sum();
        filter.run(sum / 2.2, g, 1.4)[0]
    })
}

/// A warm pad: two detuned saws through a soft filter, swelling in and fading out slowly.
fn pad(f: f64, held: f64, rate: f64) -> Vec<f32> {
    let envelope = Envelope { attack: 0.6, decay: 1.0, sustain: 0.9, release: 0.6 };
    let detune = [2f64.powf(-10.0 / 1200.0), 1.0, 2f64.powf(10.0 / 1200.0)];
    let mut phases = [Phase(0.0), Phase(0.3), Phase(0.5)];
    let mut filter = Svf::default();
    let g = tune(900.0 + f, rate);
    synth(&envelope, held, rate, || {
        let sum: f64 = detune.iter().zip(&mut phases).zip(CHORUS).map(|((d, p), level)| {
            let dt = f * d / rate;
            level * saw(p.next(dt), dt)
        }).sum();
        filter.run(sum / 2.2, g, 1.2)[0]
    })
}

/// A flute: a strong fundamental with a few soft harmonics, breath around the tone, and vibrato once the note
/// settles.
fn flute(f: f64, held: f64, rate: f64, noise: &mut Noise) -> Vec<f32> {
    let envelope = Envelope { attack: 0.05, decay: 0.2, sustain: 0.9, release: 0.08 };
    let mut phase = Phase::default();
    let mut breath = Svf::default();
    let g = tune(2.0 * f, rate);
    let mut i = 0usize;
    synth(&envelope, held, rate, || {
        let t = i as f64 / rate;
        i += 1;
        let p = TAU * phase.next(f * vibrato(t, 0.2, 0.3, 5.0, 0.005) / rate);
        let tone = p.sin() + 0.35 * (2.0 * p).sin() + 0.12 * (3.0 * p).sin() + 0.05 * (4.0 * p).sin();
        let air = breath.run(f64::from(noise.next()), g, 1.0)[1] * (0.08 + 0.3 * (-t / 0.03).exp());
        tone * 0.7 + air
    })
}

/// A synthesizer lead: two saws a few cents apart through a filter that opens with each note and closes a little.
fn lead(f: f64, held: f64, vel: f64, rate: f64) -> Vec<f32> {
    let envelope = Envelope { attack: 0.004, decay: 0.3, sustain: 0.85, release: 0.07 };
    let detune = [2f64.powf(-4.0 / 1200.0), 1.0, 2f64.powf(4.0 / 1200.0)];
    let mut phases = [Phase(0.0), Phase(0.6), Phase(0.25)];
    let mut filter = Svf::default();
    let mut i = 0usize;
    synth(&envelope, held, rate, || {
        let t = i as f64 / rate;
        let sum: f64 = detune.iter().zip(&mut phases).zip(CHORUS).map(|((d, p), level)| {
            let dt = f * d / rate;
            level * saw(p.next(dt), dt)
        }).sum();
        let cutoff = f * 2.0 + 1500.0 * vel + 5000.0 * (-t / 0.3).exp();
        i += 1;
        filter.run(sum / 2.2, tune(cutoff, rate), 1.0)[0]
    })
}

/// A synthesizer bass: a saw and a sine through a resonant filter that snaps shut after each note starts.
fn synthbass(f: f64, held: f64, vel: f64, rate: f64) -> Vec<f32> {
    let envelope = Envelope { attack: 0.003, decay: 0.4, sustain: 0.8, release: 0.05 };
    let mut phase = Phase::default();
    let mut filter = Svf::default();
    let dt = f / rate;
    let mut i = 0usize;
    synth(&envelope, held, rate, || {
        let t = i as f64 / rate;
        i += 1;
        let p = phase.next(dt);
        let cutoff = 120.0 + f + 2200.0 * vel * (-t / 0.12).exp();
        filter.run(saw(p, dt) * 0.7 + (TAU * p).sin() * 0.6, tune(cutoff, rate), 0.6)[0]
    })
}

/// How much to turn an instrument up or down so they are all about as loud: one over its loudness in the first
/// half-second of a note in the middle of its range.
pub fn balance(instrument: Instrument, rate: f64) -> f32 {
    let (low, high) = instrument.range();
    let middle = (((u16::from(low) + u16::from(high)) / 2) as u8).clamp(40, 72);
    let sound = note(instrument, middle, 1.0, 1.0, rate);
    let window = &sound[..samples(0.5, rate).min(sound.len())];
    let rms = (window.iter().map(|s| f64::from(*s).powi(2)).sum::<f64>() / window.len() as f64).sqrt();
    if rms > 0.0 { (0.15 / rms) as f32 } else { 1.0 }
}

/// Each drum's loudest moment, as its usual place in a mix: kick, snare, hi-hat, clap.
pub const DRUM_PEAK: [f32; 4] = [0.9, 0.7, 0.3, 0.6];

/// One drum of a kit (kick, snare, hi-hat, clap), scaled so its loudest moment is the
/// drum's usual place in a mix.
pub fn drum(kit: Kit, drum: usize, velocity: f32, rate: f64) -> Vec<f32> {
    let mut noise = Noise::new(drum as u32 * 31 + kit as u32 * 977 + 5);
    let mut out = match (kit, drum) {
        (Kit::Studio, 0) => kick(rate, &mut noise, 52.0, 90.0, 0.03, 0.28, 0.3),
        (Kit::Electronic, 0) => kick(rate, &mut noise, 50.0, 120.0, 0.02, 0.5, 0.0),
        (Kit::Chip, 0) => {
            let mut phase = Phase::default();
            shaped(0.5, rate, |t| {
                let freq = 40.0 + 160.0 * (-t / 0.03).exp();
                let square = if phase.next(freq / rate) < 0.5 { 1.0 } else { -1.0 };
                square * (-t / 0.1).exp()
            })
        }
        (Kit::Studio, 1) => snare(rate, &mut noise, [180.0, 330.0], 0.06, 3500.0, 0.12),
        (Kit::Electronic, 1) => snare(rate, &mut noise, [238.0, 476.0], 0.05, 5000.0, 0.1),
        (Kit::Chip, 1) => chip_noise(rate, &mut noise, 8000.0, 0.08, 220.0),
        (Kit::Studio, 2) => hat(rate, &mut noise, 0.04, 0.5),
        (Kit::Electronic, 2) => hat(rate, &mut noise, 0.025, 0.0),
        (Kit::Chip, 2) => chip_noise(rate, &mut noise, 22_000.0, 0.02, 0.0),
        (Kit::Studio, _) => clap(rate, &mut noise, 1200.0, 0.09),
        (Kit::Electronic, _) => clap(rate, &mut noise, 1000.0, 0.15),
        (Kit::Chip, _) => chip_noise(rate, &mut noise, 6000.0, 0.06, 0.0),
    };
    let peak = out.iter().fold(0f32, |m, s| m.max(s.abs()));
    let target = DRUM_PEAK[drum.min(3)] * velocity;
    if peak > 0.0 {
        out.iter_mut().for_each(|s| *s *= target / peak);
    }
    finish(&mut out, rate, 1.0);
    out
}

fn shaped(seconds: f64, rate: f64, mut at: impl FnMut(f64) -> f64) -> Vec<f32> {
    (0..samples(seconds, rate)).map(|i| at(i as f64 / rate) as f32).collect()
}

/// A drum head: a sine whose pitch falls fast from `from` above `base`, with a beater click.
fn kick(rate: f64, noise: &mut Noise, base: f64, from: f64, fall: f64, tau: f64, click: f64) -> Vec<f32> {
    let mut phase = Phase::default();
    let mut lp = Svf::default();
    let g = tune(3000.0, rate);
    shaped(7.0 * tau, rate, |t| {
        let freq = base + from * (-t / fall).exp();
        let body = (TAU * phase.next(freq / rate)).sin() * (-t / tau).exp();
        let tap = if t < 0.004 { lp.run(f64::from(noise.next()), g, 2.0)[0] * click } else { 0.0 };
        (1.5 * (body + tap)).tanh()
    })
}

/// A snare: the head's two lowest modes, and the wires' rattle.
fn snare(rate: f64, noise: &mut Noise, modes: [f64; 2], tau: f64, wires: f64, rattle: f64) -> Vec<f32> {
    let mut band = Svf::default();
    let g = tune(wires, rate);
    shaped(7.0 * rattle, rate, |t| {
        let head = ((TAU * modes[0] * t).sin() * 0.5 + (TAU * modes[1] * t).sin() * 0.3) * (-t / tau).exp();
        head + band.run(f64::from(noise.next()), g, 0.8)[1] * 0.8 * (-t / rattle).exp()
    })
}

/// A closed hi-hat: six square waves at clashing pitches (the classic drum machine's), plus noise for a real kit's
/// shimmer, high-passed.
fn hat(rate: f64, noise: &mut Noise, tau: f64, air: f64) -> Vec<f32> {
    let tones = [205.3, 304.4, 369.6, 522.7, 540.0, 800.0];
    let mut phases: Vec<Phase> = (0..6).map(|_| Phase::default()).collect();
    let mut high = Svf::default();
    let g = tune(7000.0, rate);
    shaped(7.0 * tau, rate, |t| {
        let metal: f64 = tones.iter().zip(&mut phases).map(|(f, p)| if p.next(f / rate) < 0.5 { 1.0 } else { -1.0 }).sum();
        let x = metal / 6.0 * (1.0 - air) + f64::from(noise.next()) * air;
        high.run(x, g, 1.0)[2] * (-t / tau).exp()
    })
}

/// A clap: three quick slaps of filtered noise and the room after them.
fn clap(rate: f64, noise: &mut Noise, center: f64, tail: f64) -> Vec<f32> {
    let mut band = Svf::default();
    let g = tune(center, rate);
    shaped(0.03 + 7.0 * tail, rate, |t| {
        let level = if t < 0.03 { (-(t % 0.01) / 0.004).exp() } else { (-(t - 0.03) / tail).exp() };
        band.run(f64::from(noise.next()), g, 1.0)[1] * level
    })
}

/// A game console's noise channel: noise held for steps of `clock`, with an optional falling square.
fn chip_noise(rate: f64, noise: &mut Noise, clock: f64, tau: f64, tone: f64) -> Vec<f32> {
    let hold = (rate / clock).max(1.0);
    let mut held = 0.0;
    let mut phase = Phase::default();
    let mut count = 0.0;
    shaped(7.0 * tau, rate, |t| {
        if count <= 0.0 {
            held = f64::from(noise.next());
            count += hold;
        }
        count -= 1.0;
        let square = if tone > 0.0 && phase.next(tone / rate) < 0.5 { 0.3 } else if tone > 0.0 { -0.3 } else { 0.0 };
        held * (-t / tau).exp() + square * (-t / 0.03).exp()
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    const RATE: f64 = 44_100.0;

    /// The strongest frequency within half a semitone of `near`, in cents from it: a Hann-windowed DFT scanned a
    /// tenth of a cent at a time.
    pub(crate) fn cents_off(sound: &[f32], near: f64, rate: f64, seconds: f64) -> f64 {
        strongest_near(sound, near, rate, seconds).0
    }

    /// [`cents_off`], with how strong that frequency is.
    pub(crate) fn strongest_near(sound: &[f32], near: f64, rate: f64, seconds: f64) -> (f64, f64) {
        let start = samples(0.05, rate);
        let len = samples(seconds, rate).min(sound.len() - start);
        let window = &sound[start..start + len];
        let windowed: Vec<f64> = window
            .iter()
            .enumerate()
            .map(|(i, x)| f64::from(*x) * (0.5 - 0.5 * (TAU * i as f64 / len as f64).cos()))
            .collect();
        // Goertzel's recurrence: the same power as a DFT at one frequency, without a sine and cosine per sample.
        let power = |freq: f64| {
            let turn = 2.0 * (TAU * freq / rate).cos();
            let (last, before) = windowed.iter().fold((0.0, 0.0), |(s1, s2), x| (x + turn * s1 - s2, s1));
            last * last + before * before - turn * last * before
        };
        let mut best = (0.0, 0.0);
        let mut cents = -50.0;
        while cents <= 50.0 {
            let p = power(near * 2f64.powf(cents / 1200.0));
            if p > best.1 {
                best = (cents, p);
            }
            cents += if (cents - best.0).abs() < 6.0 { 0.1 } else { 2.0 };
        }
        best
    }

    #[test]
    fn every_instrument_is_in_tune_across_its_range() {
        let mut wrong = Vec::new();
        for instrument in Instrument::ALL {
            let (low, high) = instrument.range();
            let mut notes = vec![low, high];
            notes.extend((low..=high).step_by(7));
            for midi in notes.into_iter().filter(|m| (36..=96).contains(m)) {
                // Voices a few cents apart need a long look to tell apart.
                let ensemble = matches!(
                    instrument,
                    Instrument::Strings
                        | Instrument::Violin
                        | Instrument::Viola
                        | Instrument::Cello
                        | Instrument::Doublebass
                        | Instrument::Pad
                        | Instrument::Lead
                );
                let seconds = if ensemble { 1.5 } else { 0.5 };
                let sound = note(instrument, midi, seconds + 0.5, 0.8, RATE);
                // Low down, voices a few cents apart are a fraction of a hertz apart, too close to tell apart in
                // any short look, so an ensemble is measured at its first harmonic above 400 Hz, where they part.
                let harmonic = if ensemble { (400.0 / hz(midi)).ceil().max(1.0) } else { 1.0 };
                let off = cents_off(&sound, harmonic * hz(midi), RATE, seconds);
                if off.abs() > 3.0 {
                    wrong.push(format!("{} at MIDI {midi} is {off:.1} cents off", instrument.name()));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn every_sound_is_finite_ends_in_silence_and_fades_out() {
        for instrument in Instrument::ALL {
            let (low, high) = instrument.range();
            for midi in [low, high] {
                for vel in [0.2, 1.0] {
                    let sound = note(instrument, midi, 0.4, vel, RATE);
                    assert!(sound.iter().all(|s| s.is_finite()), "{} {midi}", instrument.name());
                    assert!(sound.iter().all(|s| s.abs() < 8.0), "{} {midi} runs away", instrument.name());
                    assert_eq!(*sound.last().unwrap(), 0.0);
                    assert!(sound.len() < samples(12.0, RATE), "{} {midi} never ends", instrument.name());
                }
            }
        }
        for kit in Kit::ALL {
            for which in 0..4 {
                let sound = drum(kit, which, 1.0, RATE);
                assert!(sound.iter().all(|s| s.is_finite() && s.abs() <= 0.91));
                assert!(sound.len() < samples(4.0, RATE));
                assert!(sound.iter().any(|s| s.abs() > 0.1), "{} drum {which} is silent", kit.name());
            }
        }
    }

    #[test]
    fn letting_go_stops_a_held_sound_but_not_a_marimba() {
        let short = note(Instrument::Organ, 60, 0.2, 0.8, RATE);
        assert!(short.len() < samples(0.5, RATE));
        let piano = note(Instrument::Piano, 60, 0.2, 0.8, RATE);
        assert!(piano.len() < samples(2.5, RATE));
        let marimba = note(Instrument::Marimba, 60, 0.05, 0.8, RATE);
        assert!(marimba.len() > samples(1.0, RATE));
    }

    #[test]
    fn the_same_note_renders_the_same_every_time() {
        assert_eq!(note(Instrument::Guitar, 64, 0.5, 0.7, RATE), note(Instrument::Guitar, 64, 0.5, 0.7, RATE));
        assert_eq!(drum(Kit::Studio, 1, 1.0, RATE), drum(Kit::Studio, 1, 1.0, RATE));
    }

    #[test]
    fn instruments_are_balanced() {
        for instrument in Instrument::ALL {
            let gain = balance(instrument, RATE);
            assert!(gain.is_finite() && gain > 0.0 && gain < 40.0, "{} {gain}", instrument.name());
        }
    }

    #[test]
    fn general_midi_programs_match_the_instruments() {
        // From the General MIDI 1 sound set, numbered from 1 there.
        let numbered_from_one = [
            1, 1, 5, 7, 17, 20, 26, 25, 28, 34, 33, 47, 49, 41, 42, 43, 44, 57, 58, 61, 59, 73, 74, 72, 69, 71, 67, 13, 12, 14, 10, 48, 90,
            82, 81, 80, 39,
        ];
        let programs: Vec<u8> = Instrument::ALL.iter().map(|i| i.program() + 1).collect();
        assert_eq!(programs, numbered_from_one);
    }
}
