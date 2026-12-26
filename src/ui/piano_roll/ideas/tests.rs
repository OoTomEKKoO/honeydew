use super::*;
use crate::song::scales::SCALE_MASKS;

const C_MINOR: (u8, u16) = (0, SCALE_MASKS[12]);

fn at(scale: (u8, u16)) -> Place<'static> {
    Place {
        scale,
        bpb: 4.0,
        kicks: &[],
        mine: None,
    }
}

fn all(brief: &Brief, n: u32, scale: (u8, u16)) -> Vec<Event> {
    write(brief, &Idea::new(n, None), at(scale)).concat()
}

/// (start in ticks, end, key, velocity).
fn flat(events: &[Event]) -> Vec<(u32, f64, u8)> {
    (events.iter())
        .filter_map(|e| match e {
            Event::Note {
                pos,
                len_beats,
                key,
                ..
            } => Some((*pos, f64::from(*pos) + len_beats * f64::from(PPQ), *key)),
            _ => None,
        })
        .collect()
}

fn melody(brief: &Brief, n: u32) -> Vec<(u32, f64, u8)> {
    flat(&write(brief, &Idea::new(n, None), at(C_MINOR))[MELODY])
}

fn with(rules: u32) -> Brief {
    Brief {
        parts: [false, true, false],
        rules,
        ..Brief::default()
    }
}

/// Whatever the style, the bars, the speed and the rules: every note is of the scale, inside the bars and of some
/// length, and there are notes at all.
#[test]
fn every_note_is_of_the_scale_and_within_the_bars() {
    for (i, (_, style)) in STYLES.into_iter().enumerate() {
        for n in 0..24u32 {
            let mut brief = Brief::of(style);
            brief.parts = [true, true, true];
            brief.bars = BARS[n as usize % 4];
            brief.speed = (n / 4) as usize % 4;
            brief.rules ^= n.wrapping_mul(0x9e37) & ALL;
            brief.octave = (n % 5) as i8 - 2;
            let scale = ((n % 12) as u8, SCALE_MASKS[[0, 12, 18][i % 3]]);
            let notes = flat(&all(&brief, n, scale));
            assert!(!notes.is_empty(), "{style:?} {n}");
            let end = f64::from(brief.bars) * 4.0 * f64::from(PPQ);
            for (from, to, key) in notes {
                let place = format!("{style:?} {n}: {from}..{to} key {key}");
                assert!(to <= end + 1e-6 && to > f64::from(from), "{place}");
                let step = (i32::from(key) - i32::from(scale.0)).rem_euclid(12);
                assert!(scale.1 >> (11 - step) & 1 == 1, "{place}");
            }
        }
    }
}

#[test]
fn an_idea_is_always_the_same_and_its_number_makes_it() {
    let brief = Brief::default();
    assert_eq!(all(&brief, 128, C_MINOR), all(&brief, 128, C_MINOR));
    let others: Vec<_> = (0..40).map(|n| melody(&brief, n)).collect();
    let mut unlike = others.clone();
    unlike.sort_by(|a, b| a.partial_cmp(b).unwrap());
    unlike.dedup();
    assert!(unlike.len() >= 38, "{} of 40", unlike.len());
}

#[test]
fn the_rules_for_the_notes_hold() {
    for n in 0..60 {
        let line = melody(&with(START_ROOT | END_ROOT | FIFTH | NO_TWICE), n);
        assert_eq!(line[0].2 % 12, 0, "{n}: starts on the root");
        assert_eq!(line[line.len() - 1].2 % 12, 0, "{n}: ends on it");
        for w in line.windows(2) {
            let leap = (i32::from(w[0].2) - i32::from(w[1].2)).abs();
            assert!((1..=7).contains(&leap), "{n}: {w:?}");
        }
        // i, VI, III and VII of C minor under the strong beats.
        let chords = [[0, 3, 7], [8, 0, 3], [3, 7, 10], [10, 2, 5]];
        for (pos, _, key) in melody(&with(STRONG_CHORD), n) {
            if pos % (2 * PPQ) == 0 {
                let chord = chords[(pos / (4 * PPQ)) as usize];
                assert!(chord.contains(&(key % 12)), "{n}: {key} at {pos}");
            }
        }
        assert!(melody(&with(ROOM), n).iter().all(|l| l.2 >= 48));
    }
}

#[test]
fn the_rules_for_the_rhythm_hold() {
    let end = f64::from(16 * PPQ);
    for n in 0..40 {
        let rest = melody(&with(REST), n);
        assert!(rest.iter().all(|l| l.1 <= end - f64::from(PPQ)), "{n}");
        let thirds = melody(&with(TRIPLETS), n);
        let cell = f64::from(PPQ) / 6.0;
        for l in thirds {
            let k = f64::from(l.0) / cell;
            assert!((k - k.round()).abs() * cell <= 0.51, "{n}: {}", l.0);
        }
    }
    // An answer has its call's rhythm.
    let mut brief = with(CALL);
    brief.knobs[REPEAT] = 0.0;
    let bar = 4 * PPQ;
    let line = melody(&brief, 7);
    let starts = |b: u32| -> Vec<u32> {
        (line.iter())
            .filter(|l| l.0 / bar == b)
            .map(|l| l.0 % bar)
            .collect()
    };
    let (call, answer) = (starts(0), starts(1));
    assert!(
        call.iter().all(|c| answer.contains(c)),
        "{call:?} {answer:?}"
    );
    assert!(call.iter().all(|c| *c < bar * 3 / 4), "it breathes");
    // Every kick has a note.
    let kicks: Vec<f64> = (0..16)
        .map(|k| f64::from(k) + 0.25 * f64::from(k % 2))
        .collect();
    let place = Place {
        kicks: &kicks,
        ..at(C_MINOR)
    };
    let mut brief = with(KICK);
    brief.knobs[SWING] = 0.0;
    let line = flat(&write(&brief, &Idea::new(3, None), place)[MELODY]);
    for k in kicks {
        let tick = (k * f64::from(PPQ)) as u32;
        assert!(line.iter().any(|l| l.0 == tick), "the kick at {k}");
    }
}

/// More density keeps every note's place and adds others; the curve moves the notes and leaves the rhythm.
#[test]
fn a_knob_shapes_the_idea_and_does_not_replace_it() {
    let starts = |b: &Brief| -> Vec<u32> { melody(b, 21).iter().map(|l| l.0).collect() };
    let brief = with(START_ROOT);
    let mut more = brief;
    more.knobs[DENSITY] = 0.9;
    let (few, many) = (starts(&brief), starts(&more));
    assert!(few.iter().all(|s| many.contains(s)) && many.len() > few.len());
    let mut up = brief;
    up.curve = [0.0, 0.3, 0.7, 1.0];
    let mut down = brief;
    down.curve = [1.0, 0.7, 0.3, 0.0];
    assert_eq!(starts(&up), starts(&down));
    let mean = |line: &[(u32, f64, u8)]| {
        line.iter().map(|l| f32::from(l.2)).sum::<f32>() / line.len() as f32
    };
    let line = melody(&up, 21);
    let (a, b) = line.split_at(line.len() / 2);
    assert!(mean(b) > mean(a) + 3.0, "{} {}", mean(a), mean(b));
}

/// `LOCK` holds its side; `EVOLVE` changes a little at a time.
#[test]
fn what_is_locked_stays_and_evolving_changes_a_little() {
    let brief = with(START_ROOT);
    let first = Idea::new(5, None);
    let line = |i: &Idea| flat(&write(&brief, i, at(C_MINOR))[MELODY]);
    let next = Idea::new(6, Some((first, Lock::Rhythm)));
    let starts = |i: &Idea| line(i).iter().map(|l| l.0).collect::<Vec<_>>();
    assert_eq!(starts(&first), starts(&next));
    assert_ne!(line(&first), line(&next));
    let (mut idea, mut changed) = (first, 0);
    let before = line(&first);
    for _ in 0..12 {
        let old = line(&idea);
        idea.age += 1;
        let new = line(&idea);
        let same = new.iter().filter(|l| old.contains(l)).count();
        assert!(
            same * 2 >= old.len().min(new.len()),
            "{same} of {}",
            old.len()
        );
        changed += usize::from(new != old);
    }
    assert!(changed >= 6, "{changed} of 12");
    assert_ne!(line(&idea), before);
}

/// With the clip's own notes as the melody, they stay, and the chords fit them, in any key.
#[test]
fn chords_are_written_to_my_notes() {
    let note = |pos: u32, key: u8| Event::Note {
        pos,
        len_beats: 1.0,
        key,
        velocity: 200,
        pan: Event::DEFAULT_PAN,
        slide: false,
    };
    // D minor: D F A, then C E G.
    let mine: Vec<Event> = [62, 65, 69, 60, 64, 67]
        .into_iter()
        .zip([0, 1, 2, 4, 5, 6])
        .map(|(key, beat)| note(beat * PPQ, key))
        .collect();
    let mut brief = Brief::of(Style::Pop);
    brief.bars = 2;
    let place = Place {
        mine: Some(&mine),
        ..at((2, SCALE_MASKS[12]))
    };
    let [chords, melody, bass] = write(&brief, &Idea::new(1, None), place);
    assert_eq!(melody, mine);
    assert!(bass.is_empty());
    let mut tones: [Vec<u8>; 2] = Default::default();
    for (pos, _, key) in flat(&chords) {
        tones[(pos / (4 * PPQ)) as usize].push(key % 12);
    }
    tones.iter_mut().for_each(|t| t.sort_unstable());
    assert_eq!(tones, [vec![2, 5, 9], vec![0, 4, 7]]);
}

#[test]
fn chords_have_their_names() {
    let names = |b: &Brief| {
        (0..4)
            .map(|i| chord_name(b, i, C_MINOR).1)
            .collect::<Vec<_>>()
    };
    assert_eq!(names(&Brief::default()), ["Cm9", "Abmaj7", "Ebmaj7", "Bb7"]);
    let plain = Brief {
        rules: 0,
        ..Brief::default()
    };
    assert_eq!(names(&plain), ["Cm", "Ab", "Eb", "Bb"]);
    let numerals: Vec<_> = (0..4).map(|i| chord_name(&plain, i, C_MINOR).0).collect();
    assert_eq!(numerals, ["i", "VI", "III", "VII"]);
}

#[test]
fn the_curve_goes_through_its_points_and_not_beyond() {
    let points = [0.1, 0.9, 0.2, 0.6];
    for (i, p) in points.into_iter().enumerate() {
        assert!((curve_at(&points, i as f32 / 3.0) - p).abs() < 1e-3);
    }
    for k in 0..=100 {
        let v = curve_at(&points, k as f32 / 100.0);
        assert!((0.1 - 1e-3..=0.9 + 1e-3).contains(&v), "{v}");
    }
}
