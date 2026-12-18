use super::*;
use super::smf::{Track, meta};
use std::fmt::Write;

/// Text made safe for XML elements and attributes.
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
}

fn channel(index: usize, sound: &str) -> u8 {
    let n = (index % 15) as u8;
    if drums(sound) { 9 } else { n + u8::from(n >= 9) }
}

/// The score as a type 1 MIDI file.
pub fn to_midi(score: &Score) -> Result<Vec<u8>> {
    let plan = play::plan(score)?;
    let mut tracks = vec![Track::new(&score.title)];
    let mut channels = Vec::new();
    let mut times = Vec::new();
    let mut tick = 0.0;
    for visit in &plan.visits {
        let b = &score.parts[0].bars[visit.bar];
        tracks[0].at(tick as u32, meta(88, &[b.beats, b.unit.trailing_zeros() as u8, 24, 8]));
        tracks[0].at(tick as u32, meta(89, &[b.fifths as u8, u8::from(b.minor)]));
        let mut time = visit.at;
        let mut rate = 0.0;
        for &(_, at, bpm) in &visit.changes {
            tick += (at - time) * rate;
            time = at;
            rate = 960.0 * bpm / 60.0;
            times.push((time, tick, rate));
            let tempo = ((60_000_000.0 / bpm).round() as u32).to_be_bytes();
            tracks[0].at(tick.round() as u32, meta(81, &tempo[1..]));
        }
        tick += (visit.end - time) * rate;
        if tick > 268_435_454.0 {
            return Err(LIMIT);
        }
    }
    let position = |at: f64| {
        let index = times.partition_point(|v| v.0 <= at);
        let (time, tick, rate) = times[index.saturating_sub(1)];
        (tick + (at - time) * rate).round() as u32
    };
    for (i, p) in score.parts.iter().enumerate() {
        let mut track = Track::new(&p.name);
        let ch = channel(i, &p.sound);
        track.at(0, vec![0xc0 | ch, program(&p.sound)]);
        tracks.push(track);
        channels.push(ch);
    }
    for e in plan.events {
        let start = position(e.at);
        let len = position(e.end).saturating_sub(start).max(1);
        let velocity = (e.gain * 127.0).round().clamp(1.0, 127.0) as u8;
        tracks[e.part + 1].note(channels[e.part], e.midi, start, len, velocity);
    }
    let mut file = b"MThd\0\0\0\x06\0\x01".to_vec();
    file.extend((tracks.len() as u16).to_be_bytes());
    file.extend(960u16.to_be_bytes());
    for track in tracks {
        file.extend(track.bytes());
    }
    Ok(file)
}

fn write_note(x: &mut String, n: &Note, chord: bool, bar: &Bar, ppq: u32, part: usize) {
    if !n.dynamic.is_empty() {
        let _ = write!(x, "<direction><direction-type><dynamics><{}/></dynamics></direction-type></direction>", n.dynamic);
    }
    if n.wedge != 0 {
        let kind = match n.wedge {
            1 => "crescendo",
            -1 => "diminuendo",
            _ => "stop",
        };
        let _ = write!(x, r#"<direction><direction-type><wedge type="{kind}"/></direction-type></direction>"#);
    }
    if n.velocity > 0 {
        let _ = write!(x, r#"<note dynamics="{:.3}">"#, f64::from(n.velocity) / 0.9);
    } else {
        x.push_str("<note>");
    }
    if n.grace {
        x.push_str("<grace/>");
    }
    if chord {
        x.push_str("<chord/>");
    }
    let full = n.pitch.is_none() && n.len == bar.len;
    if let Some(p) = n.pitch {
        let step = STEPS[p.step as usize] as char;
        let _ = write!(x, "<pitch><step>{step}</step><alter>{}</alter><octave>{}</octave></pitch>", p.alter, p.octave);
    } else if full {
        x.push_str(r#"<rest measure="yes"/>"#);
    } else {
        x.push_str("<rest/>");
    }
    if !n.grace {
        let _ = write!(x, "<duration>{}</duration>", n.len);
    }
    if n.stop {
        x.push_str(r#"<tie type="stop"/>"#);
    }
    if n.tie {
        x.push_str(r#"<tie type="start"/>"#);
    }
    if let Some(drum) = n.drum {
        let _ = write!(x, r#"<instrument id="I{part}-{drum}"/>"#);
    }
    let _ = write!(x, "<voice>{}</voice>", n.staff * 4 + n.voice + 1);
    if !full {
        let (index, dots) = value::value(n, ppq);
        let _ = write!(x, "<type>{}</type>", TYPES[index]);
        for _ in 0..dots {
            x.push_str("<dot/>");
        }
    }
    if let Some((actual, normal)) = n.ratio {
        x.push_str("<time-modification>");
        let _ = write!(x, "<actual-notes>{actual}</actual-notes><normal-notes>{normal}</normal-notes></time-modification>");
    }
    let _ = write!(x, "<staff>{}</staff><notations>", n.staff + 1);
    for (on, tag, kind) in [(n.stop, "tied", "stop"), (n.tie, "tied", "start"), (n.end_slur, "slur", "stop"), (n.slur, "slur", "start")] {
        if on {
            let _ = write!(x, r#"<{tag} type="{kind}"/>"#);
        }
    }
    if n.fermata {
        x.push_str("<fermata/>");
    }
    if n.accent || n.staccato || n.tenuto {
        x.push_str("<articulations>");
        for (on, name) in [(n.accent, "accent"), (n.staccato, "staccato"), (n.tenuto, "tenuto")] {
            if on {
                let _ = write!(x, "<{name}/>");
            }
        }
        x.push_str("</articulations>");
    }
    x.push_str("</notations>");
    for (verse, word) in &n.lyrics {
        let syllable = if word.ends_with('-') { "begin" } else { "single" };
        let content = escape(word.strip_suffix('-').unwrap_or(word));
        let _ = write!(x, r#"<lyric number="{verse}"><syllabic>{syllable}</syllabic><text>{content}</text></lyric>"#);
    }
    x.push_str("</note>");
}

fn write_bar(x: &mut String, bar: &Bar, ppq: u32, number: usize, part: usize) {
    let pickup = if bar.meter(ppq).ok() != Some(bar.len) { " implicit=\"yes\"" } else { "" };
    let _ = write!(x, r#"<measure number="{number}"{pickup}>"#);
    let nav = &bar.nav;
    if nav.forward || nav.ending > 0 {
        x.push_str(r#"<barline location="left">"#);
        if nav.ending > 0 {
            let _ = write!(x, r#"<ending number="{}" type="start"/>"#, nav.ending);
        }
        if nav.forward {
            x.push_str(r#"<repeat direction="forward"/>"#);
        }
        x.push_str("</barline>");
    }
    let mode = if bar.minor { "minor" } else { "major" };
    let _ = write!(x, "<attributes><divisions>{ppq}</divisions><key><fifths>{}</fifths><mode>{mode}</mode></key>", bar.fifths);
    let _ = write!(x, "<time><beats>{}</beats><beat-type>{}</beat-type></time><staves>{}</staves>", bar.beats, bar.unit, bar.clefs.len());
    for (i, name) in bar.clefs.iter().enumerate() {
        let (sign, line) = match name.as_str() {
            "F" | "F8" => ("F", 4),
            "C3" => ("C", 3),
            "C4" => ("C", 4),
            "P" => ("percussion", 2),
            _ => ("G", 2),
        };
        let _ = write!(x, r#"<clef number="{}"><sign>{sign}</sign><line>{line}</line>"#, i + 1);
        if name.ends_with('8') {
            x.push_str("<clef-octave-change>-1</clef-octave-change>");
        }
        x.push_str("</clef>");
    }
    let _ = write!(x, "<transpose><chromatic>{}</chromatic></transpose></attributes>", bar.shift);
    for (at, tempo) in &bar.tempos {
        x.push_str("<direction><direction-type><metronome><beat-unit>quarter</beat-unit>");
        let _ = write!(x, "<per-minute>{tempo}</per-minute></metronome></direction-type><offset>{at}</offset>");
        let _ = write!(x, r#"<sound tempo="{tempo}"/></direction>"#);
    }
    let signs = [(nav.segno, "segno"), (nav.coda, "coda"), (nav.ds, "dalsegno"), (nav.dc, "dacapo"), (nav.to_coda, "tocoda"), (nav.fine, "fine")];
    for (on, name) in signs {
        if on {
            let _ = write!(x, r#"<sound {name}="yes"/>"#);
        }
    }
    let mut line = None;
    let mut last = None;
    for n in &bar.notes {
        if line.is_some() && line != Some((n.staff, n.voice)) {
            let _ = write!(x, "<backup><duration>{}</duration></backup>", bar.len);
            last = None;
        }
        line = Some((n.staff, n.voice));
        write_note(x, n, last == Some(n.at) && !n.grace, bar, ppq, part);
        last = (!n.grace).then_some(n.at);
    }
    if nav.repeat > 0 || nav.ending > 0 {
        x.push_str(r#"<barline location="right">"#);
        if nav.ending > 0 {
            let _ = write!(x, r#"<ending number="{}" type="stop"/>"#, nav.ending);
        }
        if nav.repeat > 0 {
            let _ = write!(x, r#"<repeat direction="backward" times="{}"/>"#, nav.repeat);
        }
        x.push_str("</barline>");
    }
    x.push_str("</measure>\n");
}

/// The score as uncompressed MusicXML.
pub fn to_musicxml(score: &Score) -> String {
    let mut x = String::from(r#"<?xml version="1.0" encoding="UTF-8"?><score-partwise version="4.0">"#);
    let _ = write!(x, "<work><work-title>{}</work-title></work><identification>", escape(&score.title));
    let _ = write!(x, r#"<creator type="composer">{}</creator><creator type="lyricist">{}</creator>"#, escape(&score.composer), escape(&score.lyricist));
    x.push_str("</identification><part-list>");
    for (i, part) in score.parts.iter().enumerate() {
        let name = escape(&part.name);
        let ch = channel(i, &part.sound) + 1;
        let program = program(&part.sound) + 1;
        let _ = write!(x, r#"<score-part id="P{i}"><part-name>{name}</part-name>"#);
        let _ = write!(x, r#"<score-instrument id="I{i}"><instrument-name>Zuujis {}</instrument-name></score-instrument>"#, part.sound);
        // Each drum the part's notes name, so the drum numbers come back when the file is opened again.
        let kit: BTreeSet<u8> = part.bars.iter().flat_map(|b| &b.notes).filter_map(|n| n.drum).collect();
        for drum in &kit {
            let _ = write!(x, r#"<score-instrument id="I{i}-{drum}"><instrument-name>Drum {drum}</instrument-name></score-instrument>"#);
        }
        let _ = write!(x, r#"<midi-instrument id="I{i}"><midi-channel>{ch}</midi-channel><midi-program>{program}</midi-program>"#);
        x.push_str("</midi-instrument>");
        for drum in &kit {
            let _ = write!(x, r#"<midi-instrument id="I{i}-{drum}"><midi-channel>{ch}</midi-channel><midi-unpitched>{}</midi-unpitched></midi-instrument>"#, drum + 1);
        }
        x.push_str("</score-part>");
    }
    x.push_str("</part-list>");
    for (i, part) in score.parts.iter().enumerate() {
        let _ = writeln!(x, r#"<part id="P{i}">"#);
        for (j, bar) in part.bars.iter().enumerate() {
            write_bar(&mut x, bar, score.ppq, j + 1, i);
        }
        x.push_str("</part>");
    }
    x.push_str("</score-partwise>");
    x
}
