//! Building Standard MIDI Files, one track at a time.

fn vlq(mut value: u32, out: &mut Vec<u8>) {
    let mut bytes = vec![(value & 0x7f) as u8];
    value >>= 7;
    while value > 0 {
        bytes.push((value & 0x7f) as u8 | 0x80);
        value >>= 7;
    }
    out.extend(bytes.iter().rev());
}

/// A meta event: `ff`, its kind, its length and its bytes.
pub fn meta(kind: u8, data: &[u8]) -> Vec<u8> {
    let mut event = vec![0xff, kind];
    vlq(data.len() as u32, &mut event);
    event.extend_from_slice(data);
    event
}

/// One track's events: (tick, whether it ends a note, bytes). Note ends sort before note starts at the same tick.
pub struct Track(Vec<(u32, bool, Vec<u8>)>);

impl Track {
    /// A track named `name`.
    pub fn new(name: &str) -> Self {
        Self(vec![(0, false, meta(0x03, name.as_bytes()))])
    }

    /// Adds an event at `tick`.
    pub fn at(&mut self, tick: u32, bytes: Vec<u8>) {
        self.0.push((tick, false, bytes));
    }

    /// Adds a note's start and end.
    pub fn note(&mut self, channel: u8, key: u8, start: u32, len: u32, velocity: u8) {
        self.0.push((start, false, vec![0x90 | channel, key, velocity]));
        self.0.push((start + len, true, vec![0x80 | channel, key, 0]));
    }

    /// The track as an `MTrk` chunk.
    pub fn bytes(mut self) -> Vec<u8> {
        // Stable, so events at one tick keep the order they were added in.
        self.0.sort_by_key(|(tick, ends, _)| (*tick, !*ends));
        let mut data = Vec::new();
        let mut last = 0;
        for (tick, _, bytes) in &self.0 {
            vlq(tick - last, &mut data);
            data.extend_from_slice(bytes);
            last = *tick;
        }
        vlq(0, &mut data);
        data.extend(meta(0x2f, &[]));
        let mut chunk = b"MTrk".to_vec();
        chunk.extend((data.len() as u32).to_be_bytes());
        chunk.extend(data);
        chunk
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variable_length_numbers() {
        for (value, bytes) in [(0, vec![0]), (0x7f, vec![0x7f]), (0x80, vec![0x81, 0]), (0x3fff, vec![0xff, 0x7f])] {
            let mut out = Vec::new();
            vlq(value, &mut out);
            assert_eq!(out, bytes, "{value}");
        }
    }
}
