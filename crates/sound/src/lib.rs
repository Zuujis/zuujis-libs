//! Synthesized and recorded instruments for Zuujis apps.
//!
//! The crate turns a note into samples and never opens an audio device: each app plays the buffers its own way.
//!
//! ```
//! use zuujis_sound::synth::{self, Instrument};
//!
//! let samples = synth::note(Instrument::Piano, 60, 0.5, 0.8, 44_100.0);
//! assert!(!samples.is_empty());
//! ```
//!
//! [`synth`] needs nothing else. With the `recorded` feature (on by default), `recorded` plays real notes from CC0
//! sample sets once the app has handed it their files, and the synthesizer until then.

#![cfg_attr(test, allow(clippy::unwrap_used))]

#[cfg(feature = "recorded")]
pub mod banks;
#[cfg(feature = "recorded")]
pub mod recorded;
pub mod synth;
