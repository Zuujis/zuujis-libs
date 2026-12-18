//! Bounded SMF reader. Keep track and channel separate even for format 0.
use super::*;

const BAD: &str = "This MIDI file is damaged or incomplete. Choose a type 0 or 1 file with beats.";

struct Input<'a>(&'a [u8]);

impl<'a> Input<'a> {
    fn take(&mut self, len: usize) -> Result<&'a [u8]> {
        let (head, rest) = self.0.split_at_checked(len).ok_or(BAD)?;
        self.0 = rest;
        Ok(head)
    }

    fn byte(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    fn word(&mut self) -> Result<u16> {
        Ok(u16::from_be_bytes(self.take(2)?.try_into().map_err(|_| BAD)?))
    }

    fn chunk(&mut self, name: &[u8]) -> Result<Self> {
        if self.take(4)? != name {
            return Err(BAD);
        }
        let size = u32::from_be_bytes(self.take(4)?.try_into().map_err(|_| BAD)?);
        Ok(Self(self.take(size as usize)?))
    }

    fn variable(&mut self) -> Result<u32> {
        let mut value = 0;
        for _ in 0..4 {
            let b = self.byte()?;
            value = value * 128 + u32::from(b & 127);
            if b < 128 {
                return Ok(value);
            }
        }
        Err(BAD)
    }
}

#[derive(Default)]
struct Song {
    channels: BTreeMap<(u16, u8), Channel>,
    meters: BTreeMap<u32, (u8, u8)>,
    keys: BTreeMap<u32, (i8, bool)>,
    tempo: BTreeMap<u32, f64>,
    warnings: BTreeSet<String>,
    count: usize,
    /// The first track's name, which the MIDI standard uses as the song's title.
    title: String,
}

#[derive(Default)]
struct Channel {
    program: u8,
    name: String,
    notes: Vec<(u32, u32, u8, u8)>,
}

fn track(mut data: Input, track: u16, song: &mut Song) -> Result<()> {
    let mut running = None;
    let mut held = BTreeMap::new();
    let mut tick = 0u32;
    let mut name = String::new();
    while !data.0.is_empty() {
        tick = tick.checked_add(data.variable()?).filter(|t| *t <= 268_435_455).ok_or(LIMIT)?;
        let status = if data.0.first().is_some_and(|b| *b >= 128) {
            data.byte()?
        } else {
            running.ok_or(BAD)?
        };
        if status >= 240 {
            running = None;
            let kind = match status {
                255 => data.byte()?,
                240 | 247 => 255,
                _ => return Err(BAD),
            };
            let length = data.variable()?;
            let bytes = data.take(length as usize)?;
            match (kind, bytes) {
                (3, _) => {
                    name = String::from_utf8_lossy(&bytes[..bytes.len().min(200)]).trim().to_owned();
                    if track == 0 && song.title.is_empty() {
                        song.title.clone_from(&name);
                    }
                }
                (47, []) => {
                    release(held, tick, track, &name, song);
                    return Ok(());
                }
                (47, _) => return Err(BAD),
                (81, &[a, b, c]) => {
                    let micros = u32::from_be_bytes([0, a, b, c]);
                    song.tempo.insert(tick, 60_000_000.0 / f64::from(micros));
                }
                (88, &[n, d @ 1..=4, ..]) if n > 0 => {
                    song.meters.insert(tick, (n, 1 << d));
                }
                (89, &[f, mode]) => {
                    song.keys.insert(tick, (f as i8, mode == 1));
                }
                _ => {
                    song.warnings.insert("Other MIDI text, system or meta events".into());
                }
            }
            if song.tempo.len() + song.keys.len() + song.meters.len() > 16384 {
                return Err(LIMIT);
            }
            continue;
        }
        running = Some(status);
        let channel = status & 15;
        let kind = status >> 4;
        let a = data.byte()?;
        let b = if matches!(kind, 12 | 13) { 0 } else { data.byte()? };
        if a >= 128 || b >= 128 {
            return Err(BAD);
        }
        let part = song.channels.entry((track, channel)).or_default();
        match (kind, b) {
            (12, _) if part.notes.is_empty() => part.program = a,
            (8, _) | (9, 0) => {
                if let Some((start, velocity)) = held.remove(&(channel, a)) {
                    if part.name.is_empty() {
                        part.name.clone_from(&name);
                    }
                    part.notes.push((start, tick, a, velocity));
                }
            }
            (9, _) => {
                song.count += 1;
                if song.count > NOTES {
                    return Err(LIMIT);
                }
                if let Some((start, velocity)) = held.insert((channel, a), (tick, b)) {
                    part.notes.push((start, tick, a, velocity));
                }
            }
            _ => {
                song.warnings.insert("MIDI controllers, program changes, pressure and pitch bends".into());
            }
        }
    }
    // A track that stops without its end marker still holds playable notes.
    release(held, tick, track, &name, song);
    song.warnings.insert("A MIDI track without its end marker".into());
    Ok(())
}

/// Ends notes still sounding when a track ends, as players do.
fn release(held: BTreeMap<(u8, u8), (u32, u8)>, tick: u32, track: u16, name: &str, song: &mut Song) {
    if held.is_empty() {
        return;
    }
    song.warnings.insert("Notes still sounding at the end of a track (ended there)".into());
    for ((channel, note), (start, velocity)) in held {
        let part = song.channels.entry((track, channel)).or_default();
        if part.name.is_empty() {
            part.name = name.to_owned();
        }
        if tick > start {
            part.notes.push((start, tick, note, velocity));
        }
    }
}

fn guess(song: &Song) -> (i8, bool) {
    let mut weights = [0i64; 12];
    for ((_, channel), part) in &song.channels {
        if *channel != 9 {
            for &(start, end, note, _) in &part.notes {
                weights[note as usize % 12] += i64::from(end - start);
            }
        }
    }
    let mut best = (0, false);
    let mut high = i64::MIN;
    for fifths in -7i16..=7 {
        for minor in [false, true] {
            let tonic = (fifths * 7 + if minor { 9 } else { 0 }).rem_euclid(12) as usize;
            let profile = if minor { [64, 27, 35, 54, 26, 35, 25, 47, 40, 27, 33, 32] } else { [64, 22, 35, 23, 44, 41, 25, 52, 24, 37, 23, 29] };
            let rank = (0..12).map(|i| weights[(tonic + i) % 12] * profile[i]).sum::<i64>() - i64::from(fifths.abs());
            if rank > high {
                high = rank;
                best = (fifths as i8, minor);
            }
        }
    }
    best
}

fn grid(part: &Channel, division: u32) -> u32 {
    // A recurring long-short pair is written as two thirds plus one third of a beat.
    // Allow a little more variation than for isolated triplet attacks.
    let mut swing = 0;
    let mut straight = 0;
    for &(tick, ..) in &part.notes {
        let phase = (tick % division) * 100 / division;
        if (60..=73).contains(&phase) {
            swing += 1;
        } else if (9..=91).contains(&phase) {
            straight += 1;
        }
    }
    if swing >= 3 && swing > 8 * straight {
        return PPQ / 3;
    }
    // Prefer the coarsest subdivision explaining 95% of attacks within 1/32 of a beat.
    for count in [1, 2, 3, 4, 6, 8, 12, 16, 24, 48] {
        let near = part.notes.iter().filter(|(at, ..)| {
            let phase = (u64::from(*at) * count) % u64::from(division);
            phase.min(u64::from(division) - phase) * 32 <= u64::from(division) * count
        }).count();
        if near * 20 >= part.notes.len() * 19 {
            return PPQ / count as u32;
        }
    }
    PPQ / 48
}

pub(super) fn read(bytes: &[u8]) -> Result<Score> {
    let mut file = Input(bytes);
    let mut header = file.chunk(b"MThd")?;
    let format = header.word()?;
    let tracks = header.word()?;
    let division = u32::from(header.word()?);
    if format > 1 || (format == 0 && tracks != 1) || tracks > 256 || !(1..32768).contains(&division) {
        return Err(BAD);
    }
    let mut song = Song::default();
    for index in 0..tracks {
        track(file.chunk(b"MTrk")?, index, &mut song)?;
    }
    song.channels.retain(|_, c| !c.notes.is_empty());
    if song.channels.is_empty() || song.channels.len() > PARTS {
        return Err("Choose MIDI with notes in 1 to 64 parts.");
    }
    let key = guess(&song);
    let ticks = |t: u32| u64::from(t) * u64::from(PPQ) / u64::from(division);
    let last = song.channels.values().flat_map(|c| &c.notes).map(|n| ticks(n.1)).max().unwrap_or(0);
    let mut starts = Vec::new();
    let mut bars = Vec::new();
    let mut at = 0;
    while at < last {
        if starts.len() >= BARS || (starts.len() + 1) * song.channels.len() > 65536 {
            return Err(LIMIT);
        }
        let tick = (at * u64::from(division) / u64::from(PPQ)) as u32;
        let (beats, unit) = song.meters.range(..=tick).next_back().map_or((4, 4), |(_, v)| *v);
        let (fifths, minor) = song.keys.range(..=tick).next_back().map_or(key, |(_, v)| *v);
        let mut bar = Bar { id: starts.len() as u32 + 1, beats, unit, fifths, minor, ..Bar::default() };
        bar.len = bar.meter(PPQ)?;
        starts.push(at);
        at += u64::from(bar.len);
        bars.push(bar);
    }
    for (tick, tempo) in song.tempo {
        let time = ticks(tick);
        if time < at {
            let i = starts.partition_point(|v| *v <= time) - 1;
            bars[i].tempos.push(((time - starts[i]) as u32, tempo));
        }
    }
    let mut score = Score { ppq: PPQ, warnings: song.warnings, ..Score::default() };
    score.warnings.insert("MIDI timing is rounded to a grid. Spelling and voices are estimates.".into());
    let mut total = 0;
    for ((_, channel), mut line) in song.channels {
        let sound = sound(&line.name, Some(line.program), channel == 9);
        let split = matches!(sound.as_str(), "piano" | "epiano") && line.notes.iter().any(|n| n.2 < 60);
        let mut part = Part { name: line.name.clone(), sound, bars: bars.clone() };
        if part.name.is_empty() {
            part.name = format!("Part {}", score.parts.len() + 1);
        }
        let low = line.notes.iter().all(|n| n.2 < 60);
        for bar in &mut part.bars {
            bar.clefs = if split {
                vec!["G".into(), "F".into()]
            } else if channel == 9 {
                vec!["P".into()]
            } else if low {
                vec!["F".into()]
            } else {
                vec!["G".into()]
            };
        }
        let step = u64::from(grid(&line, division));
        let release = if (u64::from(PPQ) / step).is_multiple_of(3) { step } else { step.min(u64::from(PPQ / 4)) };
        let snap = |value: u32, grid: u64| (ticks(value) + grid / 2) / grid * grid;
        line.notes.sort_unstable();
        let mut used = [[(0, 0); 4]; 2];
        for (on, off, key, velocity) in line.notes {
            let start = snap(on, step);
            let end = snap(off, release).max(start + release);
            let staff = usize::from(split && key < 60);
            let voice = used[staff].iter().position(|&(a, b)| b <= start || (a, b) == (start, end))
                .ok_or("These MIDI notes need more than four voices on a staff.")?;
            used[staff][voice] = (start, end);
            let mut cursor = start;
            while cursor < end && cursor < at {
                let i = starts.partition_point(|s| *s <= cursor) - 1;
                let bar = &mut part.bars[i];
                let offset = (cursor - starts[i]) as u32;
                let len = (end - cursor).min(u64::from(bar.len - offset)) as u32;
                let next = cursor + u64::from(len);
                total += 1;
                if total > NOTES {
                    return Err(LIMIT);
                }
                bar.notes.push(Note {
                    at: offset, len, pitch: Some(Pitch::spell(key, bar.fifths)), velocity,
                    staff: staff as u8, voice: voice as u8, stop: cursor > start, tie: next < end,
                    ratio: (!len.is_multiple_of(PPQ / 16) && len.is_multiple_of(PPQ / 48)).then_some((3, 2)),
                    ..Note::default()
                });
                cursor = next;
            }
        }
        score.parts.push(part);
    }
    score.title = song.title;
    Ok(score)
}
