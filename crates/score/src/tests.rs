use super::*;

const VOICES: &[u8] = include_bytes!("../tests/fixtures/voices.musicxml");
const ORDER: &[u8] = include_bytes!("../tests/fixtures/order.xml");
const EXAMPLE: &[u8] = include_bytes!("../tests/fixtures/lanterns.musicxml");

#[test]
fn grand_staff_pickup_voices_and_spelling() {
    let score = open(VOICES).unwrap();
    let bars = &score.parts[0].bars;
    assert_eq!(score.title, "Steps & skips");
    assert_eq!(score.composer, "M");
    assert_eq!(score.lyricist, "L");
    assert_eq!(bars[0].len, PPQ);
    assert_eq!(bars[0].clefs, ["G", "F"]);
    assert_eq!(bars[1].clefs, ["G", "C4"]);
    assert_eq!((bars[0].beats, bars[0].unit, bars[0].fifths, bars[0].minor), (3, 4, -2, true));
    assert_eq!((bars[1].beats, bars[1].unit, bars[1].fifths, bars[1].minor), (6, 8, 1, false));
    let pickup = &bars[0].notes[0];
    assert_eq!(pickup.lyrics[&1], "Oh");
    assert_eq!(pickup.lyrics[&2], "Go");
    let notes = &bars[1].notes;
    assert!(pickup.tie && notes[0].stop);
    assert_eq!(notes[0].at, notes[1].at);
    assert_eq!(notes[1].pitch.unwrap().alter, 1);
    assert_eq!(notes[2].ratio, Some((3, 2)));
    assert_eq!(notes[2].len, PPQ / 3);
    assert!(notes[2].accent && notes[2].slur && notes[4].end_slur);
    assert_eq!(notes[2].dynamic, "p");
    assert!(notes.iter().any(|n| n.voice == 1 && n.len == 3 * PPQ));
    assert!(notes.iter().any(|n| n.staff == 1));
}

#[test]
fn timewise_first_second_endings_ds_and_coda() {
    let score = open(ORDER).unwrap();
    assert_eq!(play::order(&score.parts[0].bars).unwrap(), [0, 1, 0, 2, 3, 4, 5, 3, 4, 6]);
    assert_eq!(play::plan(&score).unwrap().events[0].midi, 58);
}

#[test]
fn da_capo_al_fine() {
    let mut bars = vec![Bar::default(); 3];
    bars[1].nav.fine = true;
    bars[2].nav.dc = true;
    assert_eq!(play::order(&bars).unwrap(), [0, 1, 2, 0, 1]);
}

#[test]
fn tempo_inside_bar_and_tied_notes() {
    let plan = play::plan(&open(VOICES).unwrap()).unwrap();
    assert_eq!(plan.visits[1].at, 0.5);
    assert_eq!(plan.seconds, 3.0);
    let joined: Vec<_> = plan.events.iter().filter(|e| e.midi == 62).collect();
    assert_eq!(joined.len(), 1);
    assert!((joined[0].end - 0.98).abs() < 1e-10);
    assert_eq!(plan.events.iter().find(|e| e.midi == 67).unwrap().at, 1.0);
}

#[test]
fn expression_changes_the_performance() {
    let mut score = open(EXAMPLE).unwrap();
    let base = play::plan(&score).unwrap();
    let bar = &mut score.parts[0].bars[0];
    bar.notes[0].accent = true;
    bar.notes[0].staccato = true;
    bar.notes[1].fermata = true;
    bar.notes[2].wedge = -1;
    let changed = play::plan(&score).unwrap();
    assert!(changed.events[0].gain > base.events[0].gain);
    assert!(changed.events[0].end < base.events[0].end);
    assert!(changed.seconds > base.seconds);
}

#[test]
fn musicxml_round_trip_and_engraving() {
    for fixture in [VOICES, ORDER, EXAMPLE] {
        let score = open(fixture).unwrap();
        let exported = to_musicxml(&score);
        assert_eq!(open(exported.as_bytes()).unwrap(), score);
        #[cfg(feature = "draw")]
        {
            let svg = system(&score, 1200.0, 1).unwrap();
            assert!(svg.contains("data-note-addr"));
            assert!(svg.contains("acorde-measure-hit-region"));
        }
    }
}

#[test]
fn reads_container_path_and_checks_crc() {
    let manifest = br#"<container><rootfiles><rootfile full-path="music/piece.xml"/></rootfiles></container>"#;
    let mut bytes = archive::zip(&[
        ("META-INF/container.xml".into(), manifest.to_vec()),
        ("music/piece.xml".into(), VOICES.to_vec()),
    ]);
    assert_eq!(open(&bytes).unwrap(), open(VOICES).unwrap());
    let first = bytes.windows(4).position(|v| v == b"<con").unwrap();
    bytes[first] = 0;
    assert!(open(&bytes).is_err());
}

#[test]
fn rejects_bombs_deep_xml_entities_and_huge_numbers() {
    let mut bomb = archive::zip(&[("x".into(), vec![0])]);
    let header = bomb.windows(4).position(|p| p == b"PK\x01\x02").unwrap();
    bomb[header + 24..header + 28].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(open(&bomb).is_err());
    let deep = format!("<score-partwise>{}{}</score-partwise>", "<x>".repeat(70), "</x>".repeat(70));
    assert!(xml::document(deep.as_bytes()).is_err());
    assert!(xml::document(br#"<!DOCTYPE x [<!ENTITY b SYSTEM "file:///etc/passwd">]><x>&b;</x>"#).is_err());
    assert!(open(&vec![0; FILE + 1]).is_err());
    let huge = String::from_utf8_lossy(VOICES).replace("<duration>12", "<duration>4294967295");
    assert!(open(huge.as_bytes()).is_err());
}

#[test]
fn midi_type_zero_triplets_running_status_grand_staff_and_tempo() {
    let data = [
        0, 255, 81, 3, 7, 161, 32, 0, 255, 88, 4, 3, 2, 24, 8,
        0, 144, 48, 76, 0, 60, 92, 32, 60, 0, 0, 62, 90, 32, 62, 0, 0, 64, 90, 32, 64, 0, 0, 48, 0,
        0, 255, 47, 0,
    ];
    let mut file = b"MThd\0\0\0\x06\0\0\0\x01\0\x60MTrk".to_vec();
    file.extend((data.len() as u32).to_be_bytes());
    file.extend(data);
    let score = open(&file).unwrap();
    let bar = &score.parts[0].bars[0];
    assert_eq!(bar.beats, 3);
    assert_eq!(bar.clefs.len(), 2);
    assert_eq!(bar.tempos[0], (0, 120.0));
    assert_eq!(bar.notes[1].at, PPQ / 3);
    assert_eq!(bar.notes[0].ratio, Some((3, 2)));
    let exported = to_midi(&score).unwrap();
    assert_eq!(open(&exported).unwrap().parts.len(), 1);
    for end in 0..file.len() {
        assert!(open(&file[..end]).is_err());
    }
}

#[test]
fn rejects_truncation_and_handles_mutations_without_panicking() {
    for end in (0..VOICES.len() - 2).step_by(13) {
        assert!(open(&VOICES[..end]).is_err());
    }
    for seed in [VOICES.to_vec(), to_midi(&open(EXAMPLE).unwrap()).unwrap(), archive::zip(&[("bad".into(), vec![0; 100])])] {
        for i in (0..seed.len()).step_by(11) {
            let mut bad = seed.clone();
            bad[i] ^= 255;
            if let Ok(score) = open(&bad) {
                let _ = play::plan(&score);
            }
        }
    }
}

#[test]
fn deflated_musicxml_and_unusual_meter() {
    let compressed = include_bytes!("../tests/fixtures/voices.mxl");
    assert_eq!(open(compressed).unwrap(), open(VOICES).unwrap());
    for end in (0..compressed.len()).step_by(7) {
        assert!(open(&compressed[..end]).is_err());
    }
    for (beats, unit) in [(3, 2), (5, 4), (7, 8), (11, 16)] {
        let bar = Bar { beats, unit, ..Bar::default() };
        assert_eq!(bar.meter(PPQ).unwrap(), PPQ * 4 * u32::from(beats) / u32::from(unit));
    }
}

#[test]
fn double_dot_grace_and_octave_clef() {
    let bytes = br#"<score-partwise><part id="P"><measure number="0">
        <attributes><divisions>16</divisions><clef><sign>G</sign><line>2</line><clef-octave-change>-1</clef-octave-change></clef></attributes>
        <note><grace/><pitch><step>G</step><octave>4</octave></pitch></note>
        <note><pitch><step>A</step><octave>4</octave></pitch><duration>28</duration><type>quarter</type><dot/><dot/></note>
        <note><pitch><step>B</step><octave>4</octave></pitch><duration>1</duration><type>64th</type></note>
        </measure></part></score-partwise>"#;
    let score = open(bytes).unwrap();
    let notes = &score.parts[0].bars[0].notes;
    assert!(notes[0].grace);
    assert_eq!(value::value(&notes[1], PPQ), (2, 2));
    assert_eq!(value::value(&notes[2], PPQ), (6, 0));
    assert_eq!(play::plan(&score).unwrap().events[1].midi, 57);
}

#[test]
fn meter_guard_fills_holes_and_rejects_overlap() {
    let mut score = open(EXAMPLE).unwrap();
    score.parts[0].bars[0].notes.remove(1);
    score.check().unwrap();
    assert!(score.parts[0].bars[0].notes[1].pitch.is_none());
    score.parts[0].bars[0].notes[0].len += 1;
    assert_eq!(score.check(), Err(RHYTHM));
}

#[test]
fn hundred_page_sized_ensemble_is_split_into_small_systems() {
    let mut score = open(EXAMPLE).unwrap();
    let template = score.parts[0].bars[0].clone();
    let mut id = 0;
    let mut parts = Vec::new();
    for i in 0..24 {
        let mut bars = Vec::new();
        for j in 0..400 {
            let mut bar = template.clone();
            bar.id = j + 1;
            for n in &mut bar.notes {
                id += 1;
                n.id = id;
            }
            bars.push(bar);
        }
        parts.push(Part { name: format!("Line {i}"), sound: "strings".into(), bars });
    }
    score.parts = parts;
    score.check().unwrap();
    assert_eq!(play::plan(&score).unwrap().visits.len(), 400);
    for p in &mut score.parts {
        p.bars.truncate(2);
    }
    #[cfg(feature = "draw")]
    assert!(system(&score, 1000.0, 1).unwrap().contains("data-part=\"23\""));
}

#[test]
fn midi_title_comes_from_the_first_track_and_held_notes_end_with_their_track() {
    let tempo = [0, 255, 3, 6, b'S', b'o', b'n', b'g', b' ', b'A', 0, 255, 47, 0];
    // Track two names its instrument, then ends with middle C still held.
    let notes = [0, 255, 3, 5, b'P', b'i', b'a', b'n', b'o', 0, 144, 60, 90, 96, 255, 47, 0];
    let mut file = b"MThd\0\0\0\x06\0\x01\0\x02\0\x60".to_vec();
    for data in [&tempo[..], &notes[..]] {
        file.extend(b"MTrk");
        file.extend((data.len() as u32).to_be_bytes());
        file.extend(data);
    }
    let score = open(&file).unwrap();
    assert_eq!(score.title, "Song A");
    assert_eq!(score.parts[0].name, "Piano");
    let note = &score.parts[0].bars[0].notes[0];
    assert_eq!((note.at, note.len), (0, PPQ));
    let again = open(&to_midi(&score).unwrap()).unwrap();
    assert_eq!(again.title, "Song A");
}

#[test]
fn orchestral_parts_get_their_own_instruments() {
    let by_name = [
        ("Violin I", "violin"),
        ("Viola", "viola"),
        ("Violoncello", "cello"),
        ("Contrabass", "doublebass"),
        ("Double Bass", "doublebass"),
        ("Upright Bass", "uprightbass"),
        ("Piccolo", "piccolo"),
        ("Flute 1", "flute"),
        ("Contrabassoon", "bassoon"),
        ("Timpani", "timpani"),
        ("Timp.", "timpani"),
        ("Bass Drum", "studio"),
    ];
    for (name, expected) in by_name {
        assert_eq!(sound(name, None, false), expected, "{name}");
    }
    // General MIDI programs, numbered from 0.
    let by_program = [(40, "violin"), (41, "viola"), (42, "cello"), (43, "doublebass"), (47, "timpani"), (72, "piccolo"), (73, "flute")];
    for (program, expected) in by_program {
        assert_eq!(sound("", Some(program), false), expected, "program {program}");
    }
    // A timpani part on the drum channel is still the drum kit's.
    assert_eq!(sound("", Some(47), true), "studio");
}

#[test]
fn drumline_parts_play_the_drum_each_note_names() {
    let by_name = [
        ("Snare Line", false, "marching-snare"),
        ("Marching Snare", true, "marching-snare"),
        ("Tenor Drums", true, "marching-tenors"),
        ("Quads", false, "marching-tenors"),
        ("Bass Drums", false, "marching-bass"),
        ("Marching Bass Drums", true, "marching-bass"),
        ("Snare Drum", true, "studio"),
        ("Tenor Sax", false, "sax"),
    ];
    for (name, percussion, expected) in by_name {
        assert_eq!(sound(name, None, percussion), expected, "{name}");
    }
    // As MuseScore writes a drumline: each drum is an instrument with its key, counted from 1, and every note
    // names one. The third note names none and is on the first one's line, so it plays that drum.
    let xml = r#"<score-partwise version="4.0"><part-list><score-part id="P1"><part-name>Snare Line</part-name>
        <score-instrument id="P1-I61"><instrument-name>Hit</instrument-name></score-instrument>
        <score-instrument id="P1-I62"><instrument-name>Rim shot</instrument-name></score-instrument>
        <midi-instrument id="P1-I61"><midi-channel>10</midi-channel><midi-unpitched>61</midi-unpitched></midi-instrument>
        <midi-instrument id="P1-I62"><midi-channel>10</midi-channel><midi-unpitched>62</midi-unpitched></midi-instrument>
        </score-part></part-list><part id="P1"><measure number="1"><attributes><divisions>1</divisions>
        <time><beats>3</beats><beat-type>4</beat-type></time><clef><sign>percussion</sign><line>2</line></clef></attributes>
        <note><unpitched><display-step>C</display-step><display-octave>5</display-octave></unpitched><duration>1</duration><instrument id="P1-I61"/><voice>1</voice><type>quarter</type></note>
        <note><unpitched><display-step>E</display-step><display-octave>5</display-octave></unpitched><duration>1</duration><instrument id="P1-I62"/><voice>1</voice><type>quarter</type></note>
        <note><unpitched><display-step>C</display-step><display-octave>5</display-octave></unpitched><duration>1</duration><voice>1</voice><type>quarter</type></note>
        </measure></part></score-partwise>"#;
    let score = open(xml.as_bytes()).unwrap();
    assert_eq!(score.parts[0].sound, "marching-snare");
    assert!(!score.warnings.iter().any(|w| w.contains("kit")), "{:?}", score.warnings);
    let drums: Vec<_> = score.parts[0].bars[0].notes.iter().map(|n| n.drum).collect();
    assert_eq!(drums, [Some(60), Some(61), None]);
    let keys: Vec<_> = play::plan(&score).unwrap().events.iter().map(|e| e.midi).collect();
    assert_eq!(keys, [60, 61, 60]);
    // Written out and opened again, the drums stay.
    let again = open(to_musicxml(&score).as_bytes()).unwrap();
    let drums: Vec<_> = again.parts[0].bars[0].notes.iter().map(|n| n.drum).collect();
    assert_eq!(drums, [Some(60), Some(61), None]);
    assert_eq!(again.parts[0].sound, "marching-snare");
}

mod stored_zip {
    use crate::archive::{crc32, zip};

    fn u16_at(b: &[u8], at: usize) -> u16 {
        u16::from_le_bytes([b[at], b[at + 1]])
    }

    fn u32_at(b: &[u8], at: usize) -> u32 {
        u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
    }

    /// Reads a stored zip as an unzip tool would, from the central directory, checking every entry's CRC.
    fn unzip(file: &[u8]) -> Vec<(String, Vec<u8>)> {
        let end = file.len() - 22;
        assert_eq!(u32_at(file, end), 0x0605_4b50);
        let count = usize::from(u16_at(file, end + 10));
        let mut at = u32_at(file, end + 16) as usize;
        let mut out = Vec::new();
        for _ in 0..count {
            assert_eq!(u32_at(file, at), 0x0201_4b50);
            let crc = u32_at(file, at + 16);
            let size = u32_at(file, at + 24) as usize;
            let name_len = usize::from(u16_at(file, at + 28));
            let local = u32_at(file, at + 42) as usize;
            let name = String::from_utf8(file[at + 46..at + 46 + name_len].to_vec()).unwrap();
            assert_eq!(u32_at(file, local), 0x0403_4b50);
            assert_eq!(u16_at(file, local + 8), 0, "stored");
            let data_at = local + 30 + usize::from(u16_at(file, local + 26)) + usize::from(u16_at(file, local + 28));
            let data = file[data_at..data_at + size].to_vec();
            assert_eq!(crc32(&data), crc, "{name}");
            out.push((name, data));
            at += 46 + name_len;
        }
        out
    }

    #[test]
    fn crc32_matches_the_standard_check_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn a_zip_opens_with_every_file_whole() {
        let files = vec![("Read me.txt".to_owned(), b"hello".to_vec()), ("Mélodie.wav".to_owned(), vec![7; 1000])];
        let back = unzip(&zip(&files));
        assert_eq!(back, files);
        assert_eq!(zip(&files), zip(&files));
    }
}
