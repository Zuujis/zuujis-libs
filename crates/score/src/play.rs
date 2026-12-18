use super::*;

/// How a score plays: repeats unrolled, in seconds.
#[derive(Serialize)]
pub struct Plan {
    /// The bars in the order they are played.
    pub visits: Vec<Visit>,
    /// The notes, by start time.
    pub events: Vec<Event>,
    /// The whole length.
    pub seconds: f64,
}

/// One playing of one bar.
#[derive(Serialize)]
pub struct Visit {
    /// Index of the bar.
    pub bar: usize,
    /// When it starts, in seconds.
    pub at: f64,
    /// When it ends.
    pub end: f64,
    /// (tick, seconds, tempo) wherever the pace changes.
    pub changes: Vec<(u32, f64, f64)>,
}

/// One sounding note.
#[derive(Serialize)]
pub struct Event {
    /// Index of the part.
    pub part: usize,
    /// The note's id.
    pub id: u32,
    /// MIDI key, or the drum's key.
    pub midi: u8,
    /// Start, in seconds.
    pub at: f64,
    /// End, in seconds.
    pub end: f64,
    /// Loudness from dynamics and accents.
    pub gain: f64,
}

pub(super) fn order(bars: &[Bar]) -> Result<Vec<usize>> {
    let segno = bars.iter().position(|b| b.nav.segno);
    let coda = bars.iter().position(|b| b.nav.coda);
    let mut order = Vec::new();
    let mut stack = Vec::new();
    let mut pass = 1;
    let mut jumped = false;
    let mut taken_coda = false;
    let mut i = 0;
    let mut steps = 0;
    while i < bars.len() {
        steps += 1;
        if steps > 32768 {
            return Err("This piece has too many repeats.");
        }
        let nav = &bars[i].nav;
        if nav.forward && !jumped && stack.last().is_none_or(|&(start, _)| start != i) {
            stack.push((i, 1));
            pass = 1;
        }
        if nav.ending == 0 || nav.ending == pass {
            order.push(i);
            if nav.fine && jumped {
                break;
            }
            if nav.to_coda && jumped && !taken_coda {
                taken_coda = true;
                i = coda.ok_or("The jump to the coda has no coda mark.")?;
                continue;
            }
            if (nav.dc || nav.ds) && !jumped {
                jumped = true;
                pass = 1;
                i = if nav.dc { 0 } else { segno.ok_or("The D.S. jump has no segno mark.")? };
                continue;
            }
        }
        if nav.repeat > 0 && !jumped {
            let (start, played) = stack.pop().unwrap_or((0, 1));
            if played < nav.repeat {
                pass = played + 1;
                stack.push((start, pass));
                i = start;
                continue;
            }
            pass = played;
        }
        i += 1;
    }
    Ok(order)
}

impl Visit {
    fn time(&self, ppq: u32, tick: u32) -> f64 {
        let index = self.changes.partition_point(|c| c.0 <= tick);
        let (start, at, bpm) = self.changes[index - 1];
        at + f64::from(tick - start) * 60.0 / (bpm * f64::from(ppq))
    }
}

/// Plans the playing of a score that has passed [`Score::check`].
pub fn plan(score: &Score) -> Result<Plan> {
    let mut plan = Plan { events: Vec::new(), visits: Vec::new(), seconds: 0.0 };
    let mut tempo = 120.0;
    let mut level = vec![0.72f64; score.parts.len()];
    let mut wedges = vec![0.0; score.parts.len()];
    let mut ties = BTreeMap::new();
    let mut total = 0;
    // In a drum part a note without a drum number plays the drum other notes in the same place name.
    let learned: Vec<BTreeMap<_, u8>> = score.parts.iter().map(|p| {
        p.bars.iter().flat_map(|b| &b.notes)
            .filter_map(|n| Some(((n.staff, n.pitch?.step, n.pitch?.alter, n.pitch?.octave), n.drum?)))
            .collect()
    }).collect();
    for i in order(&score.parts[0].bars)? {
        let mut clock = Visit { bar: i, at: plan.seconds, end: 0.0, changes: vec![(0, plan.seconds, tempo)] };
        let mut marks = BTreeMap::new();
        let mut holds = BTreeMap::new();
        for part in &score.parts {
            let bar = &part.bars[i];
            total += bar.notes.len();
            if total > 800_000 {
                return Err(LIMIT);
            }
            for &(tick, bpm) in &bar.tempos {
                marks.insert(tick, bpm);
            }
            for note in bar.notes.iter().filter(|n| n.fermata) {
                holds.insert(note.at + note.len, note.len);
            }
        }
        let points: BTreeSet<_> = marks.keys().chain(holds.keys()).copied().collect();
        for tick in points {
            let mut at = clock.time(score.ppq, tick);
            if let Some(len) = holds.get(&tick) {
                at += f64::from(*len) * 30.0 / (tempo * f64::from(score.ppq));
            }
            if let Some(bpm) = marks.get(&tick) {
                tempo = *bpm;
            }
            clock.changes.push((tick, at, tempo));
        }
        clock.end = clock.time(score.ppq, score.parts[0].bars[i].len);
        for (pi, part) in score.parts.iter().enumerate() {
            let bar = &part.bars[i];
            let mut notes: Vec<_> = bar.notes.iter().collect();
            notes.sort_by_key(|n| (n.at, !n.grace));
            let mut previous = 0;
            for n in notes {
                let elapsed = f64::from(n.at - previous) / f64::from(score.ppq);
                level[pi] = (level[pi] + wedges[pi] * elapsed).clamp(0.1, 1.0);
                previous = n.at;
                if n.wedge != 0 {
                    wedges[pi] = if n.wedge == 2 { 0.0 } else { f64::from(n.wedge) * 0.09 };
                }
                if let Some(index) = DYNAMICS.iter().position(|v| *v == n.dynamic) && index > 0 {
                    level[pi] = 0.1 + index as f64 * 0.11;
                }
                let Some(pitch) = n.pitch else { continue };
                let midi = if drums(&score.parts[pi].sound) {
                    n.drum
                        .or_else(|| learned[pi].get(&(n.staff, pitch.step, pitch.alter, pitch.octave)).copied())
                        .or_else(|| zuujis_sound::recorded::marching(&score.parts[pi].sound).map(|m| m.1))
                        .unwrap_or(bar.sounding(n, pitch) as u8)
                } else {
                    bar.sounding(n, pitch) as u8
                };
                let key = (pi, n.staff, n.voice, midi);
                let at = clock.time(score.ppq, n.at);
                let end = clock.time(score.ppq, n.at + n.len);
                let fraction = if n.tie || n.tenuto || n.slur { 1.0 } else if n.staccato { 0.46 } else { 0.96 };
                let end = if n.grace { at.max(0.075) } else { at + (end - at) * fraction };
                let gain = if n.velocity > 0 { f64::from(n.velocity) / 127.0 } else { level[pi] };
                let gain = if n.accent { gain * 1.25 } else { gain };
                let join: Option<usize> = ties.remove(&key);
                let index = if let Some(index) = join && n.stop && (plan.events[index].end - at).abs() < 0.00001 {
                    plan.events[index].end = end;
                    index
                } else {
                    let at = if n.grace { (at - 0.075).max(0.0) } else { at };
                    plan.events.push(Event { part: pi, id: n.id, midi, at, end, gain });
                    plan.events.len() - 1
                };
                if n.tie {
                    ties.insert(key, index);
                }
            }
            level[pi] = (level[pi] + wedges[pi] * f64::from(bar.len - previous) / f64::from(score.ppq)).clamp(0.1, 1.0);
        }
        plan.seconds = clock.end;
        plan.visits.push(clock);
    }
    plan.events.sort_by(|a, b| a.at.total_cmp(&b.at));
    Ok(plan)
}
