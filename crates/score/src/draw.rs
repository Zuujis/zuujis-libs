use super::*;
use super::value::value;
use acorde_core as a;
use acorde_render_svg::{SvgRenderConfig, SvgRenderOptions, render_svg_with_config};

const STEPS_OF_C: [a::Step; 7] = [a::Step::C, a::Step::D, a::Step::E, a::Step::F, a::Step::G, a::Step::A, a::Step::B];

fn clef(name: &str) -> a::Clef {
    match name {
        "F" => a::Clef::Bass,
        "C3" => a::Clef::Alto,
        "C4" => a::Clef::Tenor,
        "G8" => a::Clef::Treble8vb,
        "F8" => a::Clef::Bass8vb,
        "P" => a::Clef::Percussion,
        _ => a::Clef::Treble,
    }
}

fn pitch(p: Pitch) -> a::Pitch {
    a::Pitch::with_alter(STEPS_OF_C[p.step as usize].clone(), p.octave, p.alter)
}

fn engraved(n: &Note, ppq: u32, whole_rest: bool) -> a::Note {
    use a::{Articulation as A, Duration as D, HairpinKind};
    let (index, dots) = value(n, ppq);
    let durations = [D::Whole, D::Half, D::Quarter, D::Eighth, D::Sixteenth, D::ThirtySecond, D::SixtyFourth];
    let duration = durations[index].clone();
    let mut note = match n.pitch {
        Some(p) => a::Note::new(pitch(p), duration),
        None if whole_rest => a::Note::rest(D::Whole),
        None => a::Note::rest(duration),
    };
    note.dot_count = if whole_rest { 0 } else { dots };
    note.tie_start = n.tie;
    note.tie_end = n.stop;
    note.slur_start = n.slur;
    note.slur_end = n.end_slur;
    note.is_grace = n.grace;
    note.dynamic = a::Dynamic::from_musicxml_str(&n.dynamic);
    note.tuplet = n.ratio.map(|(actual_notes, normal_notes)| a::TupletInfo { actual_notes, normal_notes });
    note.hairpin_start = match n.wedge {
        1 => Some(HairpinKind::Crescendo),
        -1 => Some(HairpinKind::Decrescendo),
        _ => None,
    };
    note.hairpin_end = n.wedge == 2;
    for (on, mark) in [(n.accent, A::Accent), (n.staccato, A::Staccato), (n.tenuto, A::Tenuto), (n.fermata, A::Fermata)] {
        if on {
            note.articulations.push(mark);
        }
    }
    for (&verse, word) in &n.lyrics {
        let syllabic = if word.ends_with('-') { "begin" } else { "single" };
        let lyric = a::Lyric { text: word.trim_end_matches('-').to_owned(), syllabic: syllabic.into(), extend: false, placement_above: None };
        if verse == 1 {
            note.lyric = Some(lyric);
        } else {
            note.additional_lyrics.push(a::VerseLyric { verse, lyric });
        }
    }
    note
}

fn measure(bar: &Bar, staff: usize, ppq: u32, number: u32, previous: Option<&Bar>) -> a::Measure {
    let mut m = a::Measure::empty(bar.beats, bar.unit);
    m.voices[0].clear();
    m.number = number;
    if previous.is_none_or(|b| (b.beats, b.unit) != (bar.beats, bar.unit)) {
        m.time_sig = Some(a::TimeSignature { numerator: bar.beats, denominator: bar.unit });
    } else {
        m.time_sig = None;
    }
    if previous.is_none_or(|b| (b.minor, b.fifths) != (bar.minor, bar.fifths)) {
        m.key_sig = Some(a::KeySignature { fifths: bar.fifths, mode: if bar.minor { "minor" } else { "major" }.into() });
    }
    if previous.is_some_and(|p| p.clefs.get(staff) != bar.clefs.get(staff)) {
        m.clef = bar.clefs.get(staff).map(|s| clef(s));
    }
    if bar.meter(ppq).ok() != Some(bar.len) {
        m.actual_length = Some(a::MeasureLength { numerator: bar.len, denominator: ppq * 4 });
    }
    if bar.nav.forward {
        m.barline_left = a::Barline::RepeatStart;
    }
    if bar.nav.repeat > 0 {
        m.barline_right = a::Barline::RepeatEnd;
    }
    if bar.nav.ending > 0 {
        m.volta = Some(a::VoltaBracket { number: bar.nav.ending, kind: "begin_end".into(), numbers: vec![] });
    }
    let mut last = None;
    for n in bar.notes.iter().filter(|n| n.staff as usize == staff) {
        let line = &mut m.voices[n.voice as usize];
        if last == Some((n.voice, n.at)) && !n.grace && let (Some(p), Some(chord)) = (n.pitch, line.last_mut()) {
            if chord.pitch_tie_starts.is_empty() {
                chord.pitch_tie_starts.push(chord.tie_start);
                chord.pitch_tie_ends.push(chord.tie_end);
            }
            chord.pitches.push(pitch(p));
            chord.pitch_tie_starts.push(n.tie);
            chord.pitch_tie_ends.push(n.stop);
        } else {
            line.push(engraved(n, ppq, n.pitch.is_none() && n.len == bar.len));
        }
        last = (!n.grace).then_some((n.voice, n.at));
    }
    m
}

/// Engraves the score as one SVG system per screen width, numbering bars from `first`. Pass a few bars at a
/// time; the score must have passed [`Score::check`].
pub fn system(score: &Score, width: f32, first: u32) -> std::result::Result<String, String> {
    let b = &score.parts[0].bars[0];
    let count = score.parts[0].bars.len();
    let mut sheet = a::Score::new("", 120, b.beats, b.unit, b.fifths, 0);
    sheet.parts.clear();
    for part in &score.parts {
        let mut output = a::Part::new(&part.name, &part.name);
        let staves = part.bars.iter().map(|b| b.clefs.len()).max().unwrap_or(1);
        for si in 0..staves {
            let mut staff = a::Staff::new(part.bars[0].clefs.get(si).map_or(a::Clef::Bass, |s| clef(s)));
            for (i, bar) in part.bars.iter().enumerate() {
                let mut m = measure(bar, si, score.ppq, first.saturating_add(i as u32), i.checked_sub(1).map(|j| &part.bars[j]));
                if i == 0 && si == 0 {
                    let mut label = a::StyledText::new(a::TextStyle::Generic, part.name.clone());
                    label.position_beats = Some(0.0);
                    label.placement = Some("above".into());
                    m.texts.push(label);
                }
                staff.measures.push(m);
            }
            output.staves.push(staff);
        }
        sheet.parts.push(output);
    }
    let options = SvgRenderOptions { width: width.clamp(320.0, 2400.0), staff_size: 10.0, measures_per_system: count, interactive: true };
    let config = SvgRenderConfig::new(options).with_auto_beams().with_notation_density_breaks();
    render_svg_with_config(&sheet, &config).map_err(|_| "Could not draw these bars.".into())
}
