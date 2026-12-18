use super::*;
use roxmltree::{Document, Node, ParsingOptions};

const BAD: &str = "This is not readable MusicXML. Check the file and save it as UTF-8 without a DTD or entities.";
const NUMBER: &str = "This file has a missing or out-of-range music number.";

pub(super) fn document(bytes: &[u8]) -> Result<Document<'_>> {
    let text = std::str::from_utf8(bytes).map_err(|_| BAD)?;
    let options = ParsingOptions { nodes_limit: 2_000_000, allow_dtd: false, entity_resolver: None };
    let doc = Document::parse_with_options(text, options).map_err(|_| BAD)?;
    if doc.descendants().any(|n| n.ancestors().nth(64).is_some()) {
        return Err("This file has too many nested elements.");
    }
    Ok(doc)
}

type Element<'a> = Node<'a, 'a>;

fn child<'a>(node: Element<'a>, tag: &str) -> Option<Element<'a>> {
    node.children().find(|n| n.has_tag_name(tag))
}

fn text<'a>(node: Element<'a>, tag: &str) -> &'a str {
    child(node, tag).and_then(|n| n.text()).unwrap_or("").trim()
}

fn number<T: std::str::FromStr>(value: &str) -> Result<T> {
    value.parse().map_err(|_| NUMBER)
}

fn optional<T: std::str::FromStr>(value: &str, default: T) -> Result<T> {
    if value.is_empty() { Ok(default) } else { number(value) }
}

fn common(a: u32, b: u32) -> Result<u32> {
    if b == 0 || b > 4_000_000 {
        return Err(NUMBER);
    }
    let (mut x, mut y) = (a, b);
    while y != 0 {
        (x, y) = (y, x % y);
    }
    (a / x).checked_mul(b).filter(|v| *v <= 4_000_000).ok_or(NUMBER)
}

fn attributes(node: Element, bar: &mut Bar, divisions: &mut u32) -> Result<()> {
    *divisions = optional(text(node, "divisions"), *divisions)?;
    if let Some(time) = child(node, "time") {
        bar.beats = number(text(time, "beats"))?;
        bar.unit = number(text(time, "beat-type"))?;
    }
    if let Some(key) = child(node, "key") {
        bar.fifths = number(text(key, "fifths"))?;
        bar.minor = text(key, "mode") == "minor";
    }
    if let Some(transpose) = child(node, "transpose") {
        let octave: i8 = optional(text(transpose, "octave-change"), 0)?;
        let shift: i8 = number(text(transpose, "chromatic"))?;
        bar.shift = octave.checked_mul(12).and_then(|v| v.checked_add(shift)).ok_or(NUMBER)?;
    }
    let count = optional(text(node, "staves"), bar.clefs.len())?;
    if !(1..=2).contains(&count) {
        return Err("Each part can have one or two staves.");
    }
    bar.clefs.resize(count, "F".into());
    for clef in node.children().filter(|n| n.has_tag_name("clef")) {
        let staff: usize = number(clef.attribute("number").unwrap_or("1"))?;
        if !(1..=2).contains(&staff) {
            return Err(NUMBER);
        }
        if staff > bar.clefs.len() {
            bar.clefs.push("F".into());
        }
        bar.clefs[staff - 1] = match (text(clef, "sign"), text(clef, "line"), text(clef, "clef-octave-change")) {
            ("C", "4", _) => "C4",
            ("C", _, _) => "C3",
            ("G", _, "-1") => "G8",
            ("F", _, "-1") => "F8",
            ("F", _, _) => "F",
            ("percussion", _, _) => "P",
            _ => "G",
        }.into();
    }
    Ok(())
}

fn pitch(node: Element) -> Result<Option<Pitch>> {
    if child(node, "rest").is_some() {
        return Ok(None);
    }
    let pitched = child(node, "pitch");
    let p = pitched.or_else(|| child(node, "unpitched")).ok_or(INVALID)?;
    let step = text(p, if pitched.is_some() { "step" } else { "display-step" });
    let octave = text(p, if pitched.is_some() { "octave" } else { "display-octave" });
    let letter = STEPS.iter().position(|v| step.as_bytes() == [*v]).ok_or(INVALID)?;
    Ok(Some(Pitch { step: letter as u8, alter: optional(text(p, "alter"), 0)?, octave: number(octave)? }))
}

fn sign(node: Element, bar: &mut Bar, at: u32, pending: &mut (String, i8), warnings: &mut BTreeSet<String>) -> Result<()> {
    let nav = &mut bar.nav;
    let mut tempo = None;
    for mark in node.descendants().filter(Node::is_element) {
        match mark.tag_name().name() {
            "sound" => {
                if let Some(value) = mark.attribute("tempo") {
                    tempo = Some(number(value)?);
                }
                nav.dc |= mark.attribute("dacapo") == Some("yes");
                nav.ds |= mark.has_attribute("dalsegno");
                nav.fine |= mark.has_attribute("fine");
                nav.segno |= mark.has_attribute("segno");
                nav.coda |= mark.has_attribute("coda");
                nav.to_coda |= mark.has_attribute("tocoda");
            }
            "metronome" => {
                if let Some(index) = TYPES.iter().position(|s| *s == text(mark, "beat-unit")) {
                    let dots = mark.children().filter(|n| n.has_tag_name("beat-unit-dot")).count().min(2);
                    let per: f64 = number(text(mark, "per-minute"))?;
                    tempo = Some(per * [1.0, 1.5, 1.75][dots] * 4.0 / (1 << index) as f64);
                }
            }
            "words" => {
                let words = mark.text().unwrap_or("").to_lowercase().replace(['.', ' '], "");
                if words.starts_with("dc") || words.starts_with("dacapo") {
                    nav.dc = true;
                } else if words.starts_with("ds") || words.starts_with("dalsegno") {
                    nav.ds = true;
                } else if words == "fine" {
                    nav.fine = true;
                } else if words == "tocoda" || words == "alcoda" {
                    nav.to_coda = true;
                } else {
                    warnings.insert("Text directions without playback marks".into());
                }
            }
            "segno" => nav.segno = true,
            "coda" => nav.coda = true,
            "wedge" => pending.1 = match mark.attribute("type") {
                Some("crescendo") => 1,
                Some("diminuendo") => -1,
                _ => 2,
            },
            name if DYNAMICS.contains(&name) => pending.0 = name.to_owned(),
            _ => {}
        }
    }
    if let Some(bpm) = tempo {
        bar.tempos.push((at, bpm));
    }
    Ok(())
}

fn marks(node: Element, n: &mut Note) -> Result<()> {
    if let Some(t) = child(node, "time-modification") {
        n.ratio = Some((number(text(t, "actual-notes"))?, number(text(t, "normal-notes"))?));
    }
    for item in node.descendants().filter(Node::is_element) {
        let start = item.attribute("type") == Some("start");
        match item.tag_name().name() {
            "tie" | "tied" if start => n.tie = true,
            "tie" | "tied" => n.stop = true,
            "slur" if start => n.slur = true,
            "slur" => n.end_slur = true,
            "staccato" => n.staccato = true,
            "accent" => n.accent = true,
            "tenuto" => n.tenuto = true,
            "fermata" => n.fermata = true,
            "lyric" => {
                let verse = number(item.attribute("number").unwrap_or("1"))?;
                let mut word = text(item, "text").to_owned();
                if matches!(text(item, "syllabic"), "begin" | "middle") {
                    word.push('-');
                }
                n.lyrics.insert(verse, word);
            }
            name if DYNAMICS.contains(&name) => n.dynamic = name.to_owned(),
            _ => {}
        }
    }
    Ok(())
}

fn read_part(nodes: &[Element], score: &mut Score, part: &mut Part, kit: &BTreeMap<&str, u8>) -> Result<()> {
    let mut state = Bar { beats: 4, unit: 4, clefs: vec!["G".into()], ..Bar::default() };
    let mut divisions = 1;
    let mut ending = 0;
    let mut pending = (String::new(), 0);
    let mut voices = [BTreeMap::new(), BTreeMap::new()];
    for (index, &measure) in nodes.iter().enumerate() {
        let mut bar = state.clone();
        bar.id = index as u32 + 1;
        bar.nav.ending = ending;
        let mut cursor = 0u32;
        let mut furthest = 0;
        let mut last = None;
        for item in measure.children().filter(Node::is_element) {
            let scale = score.ppq.checked_div(divisions).ok_or(NUMBER)?;
            let duration = || number::<u32>(text(item, "duration"))?.checked_mul(scale).ok_or(NUMBER);
            match item.tag_name().name() {
                "attributes" => {
                    if cursor > 0 {
                        score.warnings.insert("Changes to clef, key or meter inside a bar apply to that whole bar".into());
                    }
                    attributes(item, &mut bar, &mut divisions)?;
                }
                "backup" => cursor = cursor.checked_sub(duration()?).ok_or(RHYTHM)?,
                "forward" => cursor = cursor.checked_add(duration()?).ok_or(RHYTHM)?,
                "direction" | "sound" => {
                    let offset: i32 = optional(text(item, "offset"), 0)?;
                    let at = cursor.checked_add_signed(offset.checked_mul(scale as i32).ok_or(NUMBER)?).ok_or(NUMBER)?;
                    sign(item, &mut bar, at, &mut pending, &mut score.warnings)?;
                }
                "barline" => {
                    if let Some(rep) = child(item, "repeat") {
                        if rep.attribute("direction") == Some("forward") {
                            bar.nav.forward = true;
                        } else {
                            bar.nav.repeat = number(rep.attribute("times").unwrap_or("2"))?;
                        }
                    }
                    if let Some(volta) = child(item, "ending") {
                        if volta.attribute("type") == Some("start") {
                            ending = number(volta.attribute("number").unwrap_or("1").split(',').next().unwrap_or("1"))?;
                            bar.nav.ending = ending;
                        } else {
                            ending = 0;
                        }
                    }
                }
                "note" => {
                    if bar.notes.len() >= 1024 {
                        return Err(LIMIT);
                    }
                    let staff = optional::<u8>(text(item, "staff"), 1)?.checked_sub(1).ok_or(NUMBER)?;
                    let map = voices.get_mut(staff as usize).ok_or(NUMBER)?;
                    let name = text(item, "voice");
                    let voice = if name.is_empty() { "1" } else { name };
                    let next = map.len() as u8;
                    let voice = *map.entry(voice).or_insert(next);
                    if voice >= 4 {
                        return Err("Each staff can have up to four voices.");
                    }
                    let grace = child(item, "grace").is_some();
                    let len = if grace { 0 } else { duration()? };
                    let at = if child(item, "chord").is_some() {
                        last.ok_or(RHYTHM)?
                    } else {
                        last = Some(cursor);
                        let start = cursor;
                        cursor = cursor.checked_add(len).ok_or(NUMBER)?;
                        start
                    };
                    let dynamics: f64 = optional(item.attribute("dynamics").unwrap_or(""), 0.0)?;
                    if !(0.0..=1000.0).contains(&dynamics) {
                        return Err(NUMBER);
                    }
                    let mut note = Note {
                        staff, voice, at, len, grace, pitch: pitch(item)?,
                        dynamic: std::mem::take(&mut pending.0), wedge: std::mem::take(&mut pending.1),
                        velocity: (dynamics * 0.9).round().min(127.0) as u8, ..Note::default()
                    };
                    let named = child(item, "instrument").and_then(|i| i.attribute("id")).and_then(|id| kit.get(id));
                    let only = (kit.len() == 1 && child(item, "unpitched").is_some()).then(|| kit.values().next()).flatten();
                    note.drum = named.or(only).copied();
                    marks(item, &mut note)?;
                    bar.notes.push(note);
                }
                _ => {}
            }
            furthest = furthest.max(cursor);
        }
        bar.len = bar.meter(score.ppq)?;
        let implicit = measure.attribute("implicit") == Some("yes") || measure.parent().is_some_and(|m| m.attribute("implicit") == Some("yes"));
        if (index == 0 || implicit) && furthest > 0 && furthest < bar.len {
            bar.len = furthest;
        }
        if furthest > bar.len {
            return Err(RHYTHM);
        }
        state = Bar {
            beats: bar.beats, unit: bar.unit, clefs: bar.clefs.clone(), shift: bar.shift,
            fifths: bar.fifths, minor: bar.minor, ..Bar::default()
        };
        part.bars.push(bar);
    }
    Ok(())
}

fn collect_warnings(root: Element, score: &mut Score) -> Result<()> {
    let known = "score-partwise score-timewise work work-title movement-title identification creator part-list score-part part-name \
        score-instrument instrument-name midi-instrument midi-channel midi-program midi-unpitched instrument unpitched display-step display-octave part measure attributes divisions key fifths mode \
        time beats beat-type staves clef sign line clef-octave-change transpose chromatic octave-change backup forward duration note \
        pitch step alter octave rest chord voice type dot accidental time-modification actual-notes normal-notes staff grace tie tied \
        notations articulations accent tenuto staccato fermata slur lyric syllabic text direction direction-type dynamics ppp pp p mp \
        mf f ff fff sound wedge barline repeat ending segno coda words metronome beat-unit beat-unit-dot per-minute offset";
    let names: BTreeSet<_> = known.split_whitespace().collect();
    let attributes = "id number version type implicit measure dynamics location times direction tempo segno coda dacapo dalsegno tocoda fine";
    let allowed: BTreeSet<_> = attributes.split_whitespace().collect();
    let mut notes = 0;
    for n in root.descendants().filter(Node::is_element) {
        let tag = n.tag_name().name();
        if tag == "note" {
            notes += 1;
            if notes > NOTES {
                return Err(LIMIT);
            }
        }
        if tag == "divisions" {
            score.ppq = common(score.ppq, number(n.text().unwrap_or("").trim())?)?;
        }
        for attr in n.attributes() {
            if !allowed.contains(attr.name()) && score.warnings.len() < 100 {
                let attr: String = attr.name().chars().take(48).collect();
                score.warnings.insert(format!("Attribute {attr}"));
            }
        }
        if score.warnings.len() == 100 {
            score.warnings.insert("Further unsupported marks".into());
        }
        if !names.contains(tag) && score.warnings.len() < 100 {
            score.warnings.insert(tag.chars().take(80).collect());
        }
        if tag == "clef" && (!matches!(text(n, "sign"), "C" | "F" | "G" | "percussion")
            || !matches!(text(n, "clef-octave-change"), "" | "0" | "-1"))
        {
            score.warnings.insert("Unusual clefs or octave marks".into());
        }
        if tag == "ending" && n.attribute("number").is_some_and(|v| v.contains(',')) {
            score.warnings.insert("Multiple ending numbers use the first number".into());
        }
        if tag == "mode" && !matches!(n.text(), Some("major" | "minor")) {
            score.warnings.insert("Modes other than major or minor".into());
        }
    }
    Ok(())
}

pub(super) fn read(bytes: &[u8]) -> Result<Score> {
    let doc = document(bytes)?;
    let root = doc.root_element();
    let timewise = root.has_tag_name("score-timewise");
    if !timewise && !root.has_tag_name("score-partwise") {
        return Err(BAD);
    }
    let mut score = Score { ppq: PPQ, title: text(root, "movement-title").into(), ..Score::default() };
    collect_warnings(root, &mut score)?;
    if score.title.is_empty() && let Some(work) = child(root, "work") {
        score.title = text(work, "work-title").into();
    }
    for creator in root.descendants().filter(|n| n.has_tag_name("creator")) {
        let name = creator.text().unwrap_or_default().to_owned();
        match creator.attribute("type") {
            Some("composer") => score.composer = name,
            Some("lyricist") => score.lyricist = name,
            _ => { score.warnings.insert("Other credits".into()); }
        }
    }
    let mut groups: Vec<(&str, Vec<Element>)> = Vec::new();
    let containers = if timewise {
        root.children().filter(|n| n.has_tag_name("measure")).collect()
    } else {
        vec![root]
    };
    for container in containers {
        for part in container.children().filter(|n| n.has_tag_name("part")) {
            let id = part.attribute("id").unwrap_or("P1");
            let index = groups.iter().position(|g| g.0 == id).unwrap_or(groups.len());
            if index >= PARTS || id.len() > 128 {
                return Err(LIMIT);
            }
            if index == groups.len() {
                groups.push((id, Vec::new()));
            }
            let bars = &mut groups[index].1;
            if timewise {
                bars.push(part);
            } else {
                bars.extend(part.children().filter(|n| n.has_tag_name("measure")));
            }
            if bars.len() > BARS {
                return Err(LIMIT);
            }
        }
    }
    let list = child(root, "part-list");
    for (id, nodes) in groups {
        let info = list.and_then(|l| l.children().find(|n| n.has_tag_name("score-part") && n.attribute("id") == Some(id)));
        let mut part = Part { name: info.map_or(id, |n| text(n, "part-name")).to_owned(), ..Part::default() };
        // Each drum of a drum part is an instrument of its own, named on its notes; midi-unpitched counts from 1.
        let mut kit = BTreeMap::new();
        for m in info.iter().flat_map(|n| n.children()).filter(|n| n.has_tag_name("midi-instrument")) {
            let key = optional::<u8>(text(m, "midi-unpitched"), 0)?;
            if let (Some(id), Some(key)) = (m.attribute("id"), key.checked_sub(1)) && key <= 127 {
                kit.insert(id, key);
            }
        }
        read_part(&nodes, &mut score, &mut part, &kit)?;
        let midi = info.and_then(|n| child(n, "midi-instrument"));
        let program = midi.map(|m| optional::<u8>(text(m, "midi-program"), 0)).transpose()?.and_then(|v| v.checked_sub(1));
        let percussion = midi.is_some_and(|m| text(m, "midi-channel") == "10") || part.bars.iter().any(|b| b.clefs[0] == "P");
        let instrument = info.and_then(|n| child(n, "score-instrument")).map(|n| text(n, "instrument-name")).unwrap_or("");
        part.sound = sound(&format!("{} {instrument}", part.name), program, percussion);
        if let Some(saved) = instrument.strip_prefix("Zuujis ")
            && (drums(saved) || crate::instrument(saved).is_some())
        {
            part.sound = saved.into();
        }
        if percussion && !part.sound.starts_with("marching-") {
            score.warnings.insert("Percussion uses four kit sounds".into());
        }
        if program.is_none() && part.sound == "piano" && !part.name.to_lowercase().contains("piano")
            && part.bars.first().is_some_and(|b| b.clefs[0] == "F") && part.bars.iter().flat_map(|b| &b.notes)
                .filter_map(|n| n.pitch).all(|p| p.step < 7 && p.midi() <= 67)
        {
            part.sound = "bass".into();
        }
        score.parts.push(part);
    }
    Ok(score)
}
