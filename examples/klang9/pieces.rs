const PLAY: Play = Play {
    bpm: 138.0,
    times: 3,
    oct: 0,
    gate: 0.78,
};

/// Today's knobs in the draft's words.
fn knobs(d: &Sound) -> Vec<(usize, f32)> {
    vec![
        (1, d.wave),
        (2, d.cutoff),
        (3, d.reso),
        (4, d.env),
        (5, d.decay),
        (6, d.accent),
        (11, d.pw),
        (s::SLIDE_TIME, d.slide),
    ]
}

fn bank(name: &str) -> (usize, f32) {
    let banks = honeydew_audio::transistor_bass::BANKS;
    let i = banks.iter().position(|b| *b == name).expect("a bank");
    (s::BANK, i as f32 / (banks.len() - 1) as f32)
}

fn table(name: &str) -> Option<usize> {
    let all = fm_tables::OFFERED;
    Some(*all.iter().find(|&&n| fm_tables::name(n) == name).expect("a table"))
}

fn fine(k: usize) -> (usize, f32) {
    (s::DIST_MODE, k as f32 / 5.0)
}

const ACID: &str = "0! 0 12~ 0 - 3 0! 10~ 12 0 - 0! 3~ 5 0 12!";
const ROLL: &str = "- 0 0! 0 - 0 0 0' - 0 0! 0 - 0 3 0'";
const HIGHS: &str = "0! 12 7~ 12 0 15! 12~ 10 0 12 19!~ 17 12 0! 10~ 12";
const LONG: &str = "0! 0= 0 12~ 15 - 0! - 7= 7~ 5 - 0! 0 - 10";
const ROW: &str = "0 0 0! 0! 0! 0! 0! 0! 0 0 0 0 0! 0 0 0";
const SPARE: &str = "0! - - 0 - - 12! - 0 - 3 - - 7!~ 5 -";

fn main() {
    let folder = std::env::args().nth(1).expect("a folder");
    let only = std::env::args().nth(2);
    let mut jobs: Jobs = vec![];
    pieces(&mut jobs);
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|sc| {
        for _ in 0..4 {
            sc.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some((name, job)) = jobs.get(i) else { break };
                    if only.as_ref().is_some_and(|o| !name.starts_with(o.as_str())) {
                        continue;
                    }
                    let b: Vec<u8> = job().iter().flat_map(|v| v.to_le_bytes()).collect();
                    std::fs::write(format!("{folder}/{name}.st"), b).unwrap();
                }
            });
        }
    });
}

type Jobs = Vec<(String, Box<dyn Fn() -> Vec<f32> + Send + Sync>)>;

fn pieces(jobs: &mut Jobs) {
    // The voice that was built from the draft, beside the draft: `v_*_d` and `v_*_v` must be the same.
    {
        use honeydew_audio::{filter as o1, sting_voice as v};
        let high = Play { oct: 1, times: 4, ..PLAY };
        let acid = Some((o1::LOW_PASS, o1::ACID, o1::shape_rest(o1::LOW_PASS), 0.5));
        let base = Sound { cutoff: 0.58, env: 0.65, accent: 0.5, ..Sound::default() };
        let mine = v::Sound::default();
        for (name, d, n) in [
            ("ladder", base.clone(), v::Sound { filter: v::LADDER, ..mine }),
            ("acid", Sound { filter: acid, ..base.clone() }, mine),
            ("thick", Sound { thick: 0.7, sub: 0.5, ..base.clone() }, v::Sound { filter: v::LADDER, thick: 0.7, sub: 0.5, ..mine }),
            ("tube", Sound { drive: Some((d1::TUBE, 0.35, 0.4)), ..base.clone() }, v::Sound { filter: v::LADDER, drive: 1, ..mine }),
        ] {
            jobs.push((format!("v_{name}_d"), Box::new(move || draft(&line(ACID), high, &d, None))));
            jobs.push((format!("v_{name}_v"), Box::new(move || built(&line(ACID), high, &n))));
        }
    }
    // The sixth round: the grooves and the engines as they were built.
    {
        use honeydew_audio::sting_voice as v;
        const ALL: [bool; 5] = [true; 5];
        let dice = |engine: usize| sl::Dice { engine, wild: 0.25, density: 0.68, range: 0.35, accent: 0.4, slide: 0.25, octave: 7 };
        let empty = [sl::Step::REST; 16];
        let calm = v::Sound { accent: 0.5, decay: 0.35, ..Default::default() };
        // A full line without rolls, so that only the groove moves.
        let mut tune = sl::throw(&empty, [true, true, true, false, false], 11, sl::Dice { density: 0.8, accent: 0.25, ..dice(0) });
        tune[0].accent = 2;
        sl::clean(&mut tune);
        for (g, name) in sl::GROOVES.iter().enumerate() {
            let name = name.to_lowercase().replace(' ', "");
            jobs.push((format!("n_groove_{name}"), Box::new(move || played(&[tune], 4, 126.0, &calm, &|n| sl::feel(g, 0.0, 1.0, n)))));
        }
        jobs.push(("n_groove_morph".into(), Box::new(move || played(&[tune], 8, 126.0, &calm, &|n| sl::feel(0, (n / 16) as f32 / 7.0, 1.0, n)))));
        let straight = |_: i64| sl::Feel::PLAIN;
        jobs.push(("n_groove_long".into(), Box::new(move || played(&[tune], 8, 126.0, &calm, &straight))));
        for (e, name) in sl::ENGINES.iter().enumerate() {
            let name = name.to_lowercase();
            // Four throws in a row, two bars each.
            let four: [sl::Pattern; 8] = std::array::from_fn(|k| sl::throw(&empty, ALL, 40 + k as u64 / 2, dice(e)));
            let sound = match e {
                1 => v::Sound { cutoff: 0.48, reso: 0.45, decay: 0.25, drive: 1, ..calm },
                2 => v::Sound { wave: 5, shape: 0.15, cutoff: 0.7, reso: 0.5, thick: 0.4, ..calm },
                3 => v::Sound { wave: 4, shape: 0.2, cutoff: 0.66, reso: 0.4, decay: 0.3, ..calm },
                _ => calm,
            };
            jobs.push((format!("n_engine_{name}"), Box::new(move || played(&four, 8, 132.0, &sound, &straight))));
        }
        // One line, and what comes near it.
        let first = sl::throw(&empty, ALL, 41, dice(0));
        let near: [sl::Pattern; 8] = std::array::from_fn(|k| match k {
            0 | 1 => first,
            7 => sl::fill(&first, 3),
            _ => sl::vary(&first, ALL, k as u64 / 2, dice(0)),
        });
        jobs.push(("n_same".into(), Box::new(move || played(&[first], 8, 132.0, &calm, &straight))));
        jobs.push(("n_vary".into(), Box::new(move || played(&near, 8, 132.0, &calm, &straight))));
    }
    // Measures: one held note of every bank and table, and a plain line.
    for name in honeydew_audio::transistor_bass::BANKS {
        for w in [0.0, 0.5, 1.0] {
            let (at, v) = bank(name);
            jobs.push((
                format!("m_bank_{}_{w}", name.replace([' ', ':', '>'], "")),
                Box::new(move || {
                    let play = Play { times: 1, oct: 1, gate: 1.0, ..PLAY };
                    let set = [(at, v), (1, w), (2, 1.0), (3, 0.0), (4, 0.0), (5, 1.0), (s::BODY, 1.0)];
                    today(&line("7= 7= 7= 7= 7= 7= 7= 7"), play, &set, None)
                }),
            ));
        }
    }
    for n in fm_tables::OFFERED {
        for w in [0.0, 0.5, 1.0] {
            jobs.push((
                format!("m_table_{}_{w}", fm_tables::name(n).replace(' ', "")),
                Box::new(move || {
                    let play = Play { times: 1, oct: 1, gate: 1.0, ..PLAY };
                    let sound = Sound { table: Some(n), wave: w, cutoff: 1.0, reso: 0.0, env: 0.0, decay: 1.0, warm: 0.0, ..Sound::default() };
                    draft(&line("7= 7= 7= 7= 7= 7= 7= 7"), play, &sound, None)
                }),
            ));
        }
    }
    // The same note through each drive, two octaves up, for what folds back.
    for (name, was, kind) in [("clip", 3, d1::CLIP), ("fold", 4, d1::FOLD), ("bits", 5, d1::BITS), ("tube", 1, d1::TUBE)] {
        let sound = Sound { cutoff: 1.0, reso: 0.0, env: 0.8, decay: 1.0, drive: Some((kind, 0.6, 0.4)), ..Sound::default() };
        let mut set = knobs(&sound);
        set.extend([fine(was), (9, 0.6), (s::BODY, 1.0)]);
        let play = Play { times: 1, oct: 3, gate: 1.0, ..PLAY };
        const HELD: &str = "7= 7= 7= 7= 7= 7= 7= 7";
        jobs.push((format!("m_drive_{name}_o"), Box::new(move || today(&line(HELD), play, &set, None))));
        jobs.push((format!("m_drive_{name}_n"), Box::new(move || draft(&line(HELD), play, &sound, None))));
    }
    let both = |jobs: &mut Jobs, name: &str, text: &'static str, play: Play, sound: Sound, extra: Vec<(usize, f32)>| {
        let mut set = knobs(&sound);
        set.extend(extra);
        jobs.push((format!("{name}_o"), Box::new(move || today(&line(text), play, &set, None))));
        jobs.push((format!("{name}_n"), Box::new(move || draft(&line(text), play, &sound, None))));
    };
    let high = Play { oct: 1, ..PLAY };
    let base = Sound { cutoff: 0.6, reso: 0.8, env: 0.65, decay: 0.45, accent: 0.7, ..Sound::default() };
    let b = || base.clone();
    let k = |jobs: &mut Jobs, name: &str, text: &'static str, play: Play, sound: Sound| {
        jobs.push((name.into(), Box::new(move || draft(&line(text), play, &sound, None))));
    };
    let o = |jobs: &mut Jobs, name: &str, text: &'static str, play: Play, sound: &Sound, extra: Vec<(usize, f32)>| {
        let mut set = knobs(sound);
        set.extend(extra);
        jobs.push((name.into(), Box::new(move || today(&line(text), play, &set, None))));
    };
    // The plain sound.
    both(jobs, "saw", ACID, high, b(), vec![]);
    // Today's with its knobs further open, to be fair to it.
    o(jobs, "saw_f", ACID, high, &Sound { cutoff: 0.95, env: 0.85, ..b() }, vec![(s::BODY, 1.0)]);
    both(jobs, "square", ACID, high, Sound { wave: 0.0, ..b() }, vec![]);
    both(jobs, "high", HIGHS, Play { oct: 2, ..PLAY }, Sound { reso: 0.9, ..b() }, vec![]);
    both(jobs, "body", ROLL, high, Sound { cutoff: 0.5, ..b() }, vec![]);
    o(jobs, "body_f", ROLL, high, &Sound { cutoff: 0.5, ..b() }, vec![(s::BODY, 1.0)]);
    let sweep = |x: f32| 0.25 + 0.75 * (1.0 - (2.0 * x - 1.0).abs());
    let set = knobs(&Sound { reso: 1.0, env: 0.55, ..b() });
    let long = Play { times: 4, ..high };
    jobs.push(("sweep_o".into(), Box::new(move || today(&line(ACID), long, &set, Some(&|x| vec![(2, sweep(x))])))));
    for (name, warm) in [("sweep_n", 0.35), ("sweep_w", 1.0)] {
        let sound = Sound { reso: 1.0, env: 0.55, warm, ..b() };
        jobs.push((name.into(), Box::new(move || draft(&line(ACID), long, &sound, Some(&|x, s| s.cutoff = sweep(x))))));
    }
    // Two directions: round, and snappy.
    for (name, text, wave, oct) in [("saw", ACID, 1.0, 1), ("square", ACID, 0.0, 1), ("high", HIGHS, 1.0, 2), ("row", ROW, 1.0, 1)] {
        let cutoff = if name == "row" { 0.5 } else { 0.6 };
        k(jobs, &format!("{name}_b"), text, Play { oct, ..PLAY }, Sound { wave, cutoff, warm: 0.15, bite: 1.0, accent: 1.0, ..b() });
    }
    // Accents.
    both(jobs, "row", ROW, high, Sound { cutoff: 0.5, ..b() }, vec![]);
    both(jobs, "dark", ROLL, high, Sound { cutoff: 0.42, env: 0.45, accent: 1.0, ..b() }, vec![(s::BODY, 1.0)]);
    both(jobs, "bright", HIGHS, high, Sound { cutoff: 0.75, reso: 0.55, accent: 1.0, ..b() }, vec![]);
    const TWO: &str = "0! 0 0' 0 7! 0 0' 3 0! 0 0' 12 10! 0 0' 7'";
    both(jobs, "two", TWO, high, b(), vec![]);
    for (name, accent) in [("much_0", 0.0), ("much_5", 0.5), ("much_9", 1.0)] {
        k(jobs, name, ACID, high, Sound { accent, ..b() });
    }
    // Slides and rolls.
    const SLIDES: &str = "0!~ 12~ 0 0 7~ 10~ 12! - 0~ 19~ 7 0! 3~ 0~ 12~ 15";
    both(jobs, "slide", SLIDES, high, b(), vec![]);
    k(jobs, "slide_l", SLIDES, high, Sound { slide: 0.68, ..b() });
    const HITS: &str = "0! 0 0x2 0 7! 0 12x3 - 0! 0x2 3 0 10!x4 0 0x2 12x4";
    k(jobs, "roll_n", HITS, high, Sound { decay: 0.3, ..b() });
    o(jobs, "roll_o", HITS, high, &Sound { decay: 0.3, ..b() }, vec![(s::RATCHET, 0.45)]);
    // Envelopes.
    both(jobs, "pluck", ROLL, high, Sound { decay: 0.12, cutoff: 0.4, env: 0.8, ..b() }, vec![(s::BODY, 1.0)]);
    both(jobs, "swell", LONG, high, Sound { decay: 0.85, attack: 0.7, env: 0.8, cutoff: 0.4, ..b() }, vec![(s::ENV_ATTACK, 0.7)]);
    // Waves: today's bank nearest to the table, on the same line with the same knobs. The envelope moves both.
    let waves: [(&str, &str, &str, &'static str, i32, f32, f32); 10] = [
        ("w_lean", "SINE>SAW", "Lean", ROLL, 1, 0.3, 0.6),
        ("w_fold", "FOLD", "Fold", ACID, 1, 0.1, 0.7),
        ("w_talk", "VOWEL", "Vowels", LONG, 1, 0.1, 0.8),
        ("w_zap", "SYNC", "Zap", HIGHS, 1, 0.1, 0.8),
        ("w_deep", "FM CHAIN", "Deep", ACID, 1, 0.1, 0.8),
        ("w_growl", "GROWL", "Growl", LONG, 1, 0.1, 0.8),
        ("w_metal", "METAL", "Metal", HIGHS, 1, 0.2, 0.7),
        ("w_stack", "ORGAN", "Stack", SPARE, 1, 0.1, 0.8),
        ("w_kick", "PLUCK", "Kick", ROLL, 1, 0.3, 0.6),
        ("w_swirl", "SAW STACK", "Phase Scramble", LONG, 1, 0.0, 1.0),
    ];
    for (name, was, new, text, oct, wave, wave_env) in waves {
        let sound = Sound { table: table(new), wave, wave_env, cutoff: 0.72, reso: 0.45, env: 0.75, decay: 0.55, ..b() };
        both(jobs, name, text, Play { oct, ..PLAY }, sound, vec![bank(was), (s::ENV_WAVE, 0.5 + 0.5 * wave_env), (s::BODY, 1.0)]);
    }
    both(jobs, "thick", LONG, high, Sound { thick: 0.7, cutoff: 0.72, ..b() }, vec![(s::UNISON, 0.7), (s::DETUNE, 0.4), (s::BODY, 1.0)]);
    both(jobs, "sub", ROLL, high, Sound { sub: 0.7, cutoff: 0.4, ..b() }, vec![(s::SUB, 0.7), (s::BODY, 1.0)]);
    // Drive: today's nearest beside each kind.
    let drives = [
        ("d_acid", 2, 0.45, d1::TRANSISTOR, 0.5, 0.1),
        ("d_warm", 1, 0.35, d1::TUBE, 0.35, 0.4),
        ("d_hard", 3, 0.6, d1::CLIP, 0.6, 0.6),
        ("d_fold", 4, 0.45, d1::FOLD, 0.45, 0.2),
        ("d_bits", 5, 0.55, d1::BITS, 0.35, 0.7),
    ];
    for (name, was, amount, kind, much, shape) in drives {
        let sound = Sound { drive: Some((kind, much, shape)), cutoff: 0.55, ..b() };
        both(jobs, name, ACID, high, sound, vec![fine(was), (9, amount), (s::DRIVE_LP, 0.0), (s::BODY, 1.0)]);
    }
    k(jobs, "d_tear_n", ACID, high, Sound { drive: Some((d1::TEAR, 0.45, 0.4)), cutoff: 0.55, ..b() });
    k(jobs, "d_fuzz_n", ACID, high, Sound { drive: Some((d1::FUZZ, 0.4, 0.4)), cutoff: 0.55, ..b() });
    // Effects.
    let wide = [(s::BODY, 1.0)];
    let res = |mode: usize, freq: f32, fb: f32, mix: f32| {
        let mut v = wide.to_vec();
        v.extend([(s::RES_MODE, mode as f32 / 9.0), (s::RES_FREQ, freq), (s::RES_FB, fb), (s::RES_MIX, mix)]);
        v
    };
    let shift = |mode: usize, amt: f32, mix: f32| {
        let mut v = wide.to_vec();
        v.extend([(s::SHIFT_MODE, mode as f32 / 4.0), (s::SHIFT_AMT, amt), (s::SHIFT_MIX, mix)]);
        v
    };
    let space = |mode: usize, rate: f32, depth: f32, mix: f32| {
        let mut v = wide.to_vec();
        v.extend([(s::MOD_MODE, mode as f32 / 3.0), (s::MOD_RATE, rate), (s::MOD_DEPTH, depth), (s::MOD_MIX, mix)]);
        v
    };
    let f = |fx: Fx| Sound { fx: vec![fx], cutoff: 0.68, ..b() };
    both(jobs, "x_phase", LONG, high, f(Fx::Phase(6, 0.125, 0.55, 0.9)), res(3, 0.5, 0.55, 0.9));
    both(jobs, "x_comb", ACID, high, f(Fx::Tuned(12.0, 0.8, 0.5)), res(5, 0.45, 0.8, 0.5));
    both(jobs, "x_mouth", SLIDES, high, f(Fx::Mouth(0.1, 0.8, 0.9)), res(9, 0.4, 0.5, 0.9));
    both(jobs, "x_ring", HIGHS, high, f(Fx::Ring(3.0, 0.6)), shift(1, 0.5, 0.6));
    both(jobs, "x_shift", LONG, high, f(Fx::Shift(9.0, 0.8)), shift(2, 0.52, 0.8));
    both(jobs, "x_ens", LONG, high, f(Fx::Ensemble(0.6, 0.8)), space(1, 0.3, 0.6, 0.6));
    both(jobs, "x_wide", ACID, high, f(Fx::Wide(0.8)), space(3, 0.3, 0.5, 0.8));
    k(jobs, "x_throw_n", SPARE, high, f(Fx::Throw(3.0, 0.55, 0.8)));
    k(jobs, "x_throw_d", SPARE, high, Sound { cutoff: 0.68, ..b() });
    // The second round: what the notes strike.
    let struck = |kind: Struck, ring: f32, much: f32| Sound {
        body_kind: Some((kind, ring, much)),
        cutoff: 0.55,
        ..b()
    };
    const PLUCKS: &str = "0! - 7 - 12' - 10 7 0! - 3 - 15! - 12~ 10";
    k(jobs, "b_dry", PLUCKS, high, Sound { cutoff: 0.55, ..b() });
    for (name, kind, ring) in [("steel", Struck::Steel, 2.5), ("nylon", Struck::Nylon, 1.8), ("sitar", Struck::Sitar, 3.0), ("plate", Struck::Plate, 1.6), ("bell", Struck::Bell, 2.2), ("wood", Struck::Wood, 1.2)] {
        k(jobs, &format!("b_{name}"), PLUCKS, high, struck(kind, ring, 0.85));
    }
    k(jobs, "b_half", ACID, high, struck(Struck::Steel, 1.5, 0.45));
    k(jobs, "b_acid", ACID, high, Sound { cutoff: 0.55, ..b() });
    k(jobs, "b_short", ACID, high, struck(Struck::Steel, 0.35, 0.8));
    k(jobs, "b_long", ACID, high, struck(Struck::Steel, 4.0, 0.8));
    k(jobs, "b_drive", ACID, high, Sound { drive: Some((d1::TEAR, 0.35, 0.3)), ..struck(Struck::Steel, 1.5, 0.7) });
    for (name, roll) in [("r_even", Roll::Even), ("r_up", Roll::Rising), ("r_down", Roll::Falling)] {
        k(jobs, name, HITS, high, Sound { roll, decay: 0.25, cutoff: 0.5, ..b() });
    }
    // The third round: an accent is a second sound, the way back into the filter, today's waves made clean.
    let hot = |calm: Sound, change: &dyn Fn(&mut Sound)| {
        let mut to = calm.clone();
        change(&mut to);
        Sound { sting: Some(Box::new(to)), ..calm }
    };
    let of = |name: &str| Some(honeydew_audio::transistor_bass::BANKS.iter().position(|b| *b == name).expect("a bank") as u8);
    const DEEP: &str = "0 0 0! 0 - 0 3' 0 0! - 0 0 7' 0 0!~ 12";
    const PSY: &str = "- 0 0 0' - 0 0 0! - 0 0' 0 - 0! 3 0!";
    let tube = |much: f32| Some((d1::TUBE, much, 0.4));
    let deep = Sound { old: of("VOWEL"), wave: 0.1, cutoff: 0.5, reso: 0.35, env: 0.45, accent: 0.45, drive: tube(0.1), ..b() };
    let psy = Sound { old: of("SYNC"), wave: 0.0, cutoff: 0.5, reso: 0.4, env: 0.5, decay: 0.3, accent: 0.4, drive: tube(0.1), ..b() };
    let mini = Sound { old: of("ORGAN"), wave: 0.1, cutoff: 0.5, reso: 0.3, env: 0.45, decay: 0.3, accent: 0.4, drive: tube(0.05), ..b() };
    let acid = Sound { cutoff: 0.52, accent: 0.5, drive: tube(0.1), ..b() };
    k(jobs, "t_deep_a", DEEP, high, Sound { accent: 0.8, ..deep.clone() });
    k(jobs, "t_deep_n", DEEP, high, hot(deep.clone(), &|s| (s.wave, s.cutoff, s.thick, s.drive, s.decay) = (0.85, 0.72, 0.6, tube(0.35), 0.6)));
    k(jobs, "t_psy_a", PSY, high, Sound { accent: 0.8, ..psy.clone() });
    k(jobs, "t_psy_n", PSY, high, hot(psy.clone(), &|s| (s.wave, s.wave_env, s.cutoff, s.reso, s.decay, s.thick) = (0.9, -0.6, 0.8, 0.7, 0.6, 0.5)));
    k(jobs, "t_mini_a", DEEP, high, Sound { accent: 0.8, ..mini.clone() });
    k(jobs, "t_mini_n", DEEP, high, hot(mini.clone(), &|s| (s.wave, s.cutoff, s.ring, s.decay) = (0.7, 0.72, (12.0, 0.75, 0.1), 0.5)));
    // One line, one sound, four throws of what the accent does.
    k(jobs, "t_dice_0", ACID, high, Sound { accent: 0.8, ..acid.clone() });
    k(jobs, "t_dice_1", ACID, high, hot(acid.clone(), &|s| (s.wave, s.pw, s.reso, s.decay) = (0.0, 0.6, 0.95, 0.75)));
    k(jobs, "t_dice_2", ACID, high, hot(acid.clone(), &|s| (s.ring, s.reso, s.cutoff) = ((7.0, 0.9, 0.0), 0.4, 0.7)));
    k(jobs, "t_dice_3", ACID, high, hot(acid.clone(), &|s| (s.cutoff, s.reso, s.sub, s.drive, s.decay) = (0.36, 0.3, 0.1, tube(0.3), 0.6)));
    // The way back.
    let plain = Sound { cutoff: 0.6, reso: 0.45, env: 0.6, ..b() };
    let ring = |over: f32, much: f32, dark: f32| Sound { ring: (over, much, dark), ..plain.clone() };
    k(jobs, "l_off", ACID, high, plain.clone());
    for (name, over, much, dark) in [("l_low", -12.0, 0.9, 0.3), ("l_same", 0.0, 0.9, 0.0), ("l_fifth", 7.0, 0.9, 0.0), ("l_high", 24.0, 0.95, 0.0), ("l_some", 12.0, 0.5, 0.2), ("l_much", 12.0, 1.0, 0.0)] {
        k(jobs, name, ACID, high, ring(over, much, dark));
    }
    let sweep = Sound { ring: (0.0, 0.95, 0.0), ..plain.clone() };
    jobs.push(("l_turn".into(), Box::new(move || draft(&crate::line(ACID), Play { times: 4, ..high }, &sweep, Some(&|x, s| s.ring.0 = 24.0 * (1.0 - (2.0 * x - 1.0).abs()))))));
    // Today's waves: as they are, and made clean, with the envelope moving them.
    for (name, was, text, oct, wave, wave_env) in [
        ("vowel", "VOWEL", SLIDES, 1, 0.1, 0.8),
        ("growl", "GROWL", LONG, 1, 0.1, 0.8),
        ("sync", "SYNC", ACID, 1, 0.05, 0.9),
        ("reso", "RESO", ACID, 1, 0.05, 0.8),
        ("comb", "COMB SAW", LONG, 1, 0.05, 0.9),
        ("byte", "BYTEBEAT", ROLL, 1, 0.0, 0.9),
        ("spectra", "SPECTRA", HIGHS, 1, 0.0, 0.8),
        ("metal", "METAL", SPARE, 1, 0.1, 0.8),
        ("fb", "FB SAW", ACID, 1, 0.1, 0.8),
        ("pluck", "PLUCK", ROLL, 1, 0.1, 0.8),
    ] {
        let sound = Sound { old: of(was), wave, wave_env, cutoff: 0.66, reso: 0.45, env: 0.7, decay: 0.5, thick: 0.25, ..b() };
        both(jobs, &format!("o_{name}"), text, Play { oct, ..PLAY }, sound, vec![bank(was), (s::ENV_WAVE, 0.5 + 0.5 * wave_env), (s::BODY, 1.0)]);
    }
    // The fifth round: the same line turned over, with a beat.
    const FLIPS: &str = "0! 0 12 0 - 3 0! 10 12~ 0 - 0! 3 5 0 12!";
    let under = |jobs: &mut Jobs, name: &str, steps: Vec<Step>, times: usize, sound: Sound, turn: Option<[[(f32, f32); 16]; 4]>| {
        let play = Play { bpm: 128.0, times, oct: 1, gate: 0.7 };
        jobs.push((name.into(), Box::new(move || {
            let pass = times as f32;
            let morph = move |x: f32, s: &mut Sound| {
                if let Some(g) = turn {
                    // From one groove to the next, a little further with every pass.
                    let at = (x * pass).floor() / (pass - 1.0) * 3.0;
                    let (i, f) = ((at as usize).min(2), at - (at as usize).min(2) as f32);
                    s.groove = std::array::from_fn(|k| {
                        let (a, b) = (g[i][k], g[i + 1][k]);
                        (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f)
                    });
                }
            };
            let mut x = draft(&steps, play, &sound, Some(&morph));
            let rms = (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt().max(1e-6);
            x.iter_mut().for_each(|v| *v *= 0.13 / rms);
            beat(&mut x, play);
            x
        })));
    };
    let of_four = |late: [f32; 4], hard: [f32; 4]| -> [(f32, f32); 16] { std::array::from_fn(|k| (late[k % 4], hard[k % 4])) };
    let straight = [(0.0, 1.0); 16];
    let swing = of_four([0.0, 0.3, 0.0, 0.3], [1.0, 0.65, 0.9, 0.65]);
    let drag = of_four([0.0, 0.22, 0.16, 0.3], [1.0, 0.5, 0.85, 0.6]);
    let garage = {
        let late = [0.0, 0.38, -0.06, 0.3, 0.0, 0.4, 0.08, 0.34, 0.0, 0.34, -0.1, 0.38, 0.05, 0.3, 0.0, 0.42];
        let hard = [1.0, 0.45, 0.8, 0.9, 0.6, 0.5, 1.0, 0.55, 0.9, 0.45, 0.7, 1.0, 0.6, 0.5, 0.95, 0.7];
        std::array::from_fn(|k| (late[k], hard[k]))
    };
    let clave = {
        let hard = [1.0, 0.4, 0.45, 1.0, 0.4, 0.45, 1.0, 0.45, 1.0, 0.4, 0.45, 1.0, 0.4, 0.45, 1.0, 0.45];
        let late = [0.0, 0.05, 0.12, -0.05, 0.05, 0.12, -0.08, 0.1];
        std::array::from_fn(|k| (late[k % 8], hard[k]))
    };
    let triplet = of_four([0.0, 0.333, 0.667, 0.5], [1.0, 0.7, 0.85, 0.5]);
    let drunk = {
        let late = [0.0, 0.28, 0.1, -0.08, 0.14, 0.4, -0.06, 0.2, 0.05, 0.1, 0.3, 0.02, 0.2, 0.36, -0.1, 0.25];
        let hard = [1.0, 0.55, 0.9, 0.5, 0.75, 0.65, 1.0, 0.45, 0.85, 0.7, 0.5, 0.95, 0.6, 0.5, 0.9, 0.75];
        std::array::from_fn(|k| (late[k], hard[k]))
    };
    let tune = || line(FLIPS);
    let plain = || Sound { cutoff: 0.58, accent: 0.5, ..b() };
    for (name, groove) in [("g_straight", straight), ("g_swing", swing), ("g_drag", drag), ("g_garage", garage), ("g_clave", clave), ("g_triplet", triplet), ("g_drunk", drunk)] {
        under(jobs, name, tune(), 4, Sound { groove, ..plain() }, None);
    }
    under(jobs, "g_long", tune(), 8, plain(), None);
    under(jobs, "g_morph", tune(), 8, plain(), Some([straight, swing, garage, drunk]));
    // Other ways through the same steps.
    let walk = |order: [usize; 16]| -> Vec<Step> { let all = line(FLIPS); order.iter().map(|&k| all[k]).collect() };
    let zigzag = [0, 1, 2, 1, 2, 3, 2, 3, 6, 7, 8, 7, 8, 9, 8, 9];
    let three = [0, 1, 2, 0, 1, 2, 0, 1, 6, 7, 8, 6, 7, 8, 14, 15];
    let spiral = [0, 15, 1, 14, 2, 13, 3, 12, 0, 11, 5, 9, 6, 8, 7, 15];
    for (name, order) in [("p_zigzag", zigzag), ("p_three", three), ("p_spiral", spiral)] {
        under(jobs, name, walk(order), 4, plain(), None);
    }
    // The rhythm moves under the notes, the notes stand on their heads, the accents wander.
    let shifted = |steps: Vec<Step>, by: usize| -> Vec<Step> {
        let notes: Vec<Option<u8>> = steps.iter().filter(|s| s.note.is_some()).map(|s| s.note).collect();
        let mut next = notes.iter().cycle();
        (0..16).map(|k| {
            let from = steps[(k + by) % 16];
            Step { note: if from.note.is_some() { *next.next().unwrap() } else { None }, ..from }
        }).collect()
    };
    let turned = |steps: Vec<Step>| -> Vec<Step> {
        const MINOR: [u8; 7] = [0, 2, 3, 5, 7, 8, 10];
        steps.into_iter().map(|s| Step {
            note: s.note.map(|n| match MINOR.iter().position(|&m| m == n % 12) {
                // The roots stay, all else is as far under the octave as it was over the root.
                Some(d) if d > 0 => MINOR[7 - d],
                _ => n,
            }),
            ..s
        }).collect()
    };
    let wandering = |steps: Vec<Step>, by: usize| -> Vec<Step> { (0..16).map(|k| Step { accent: steps[(k + by) % 16].accent, ..steps[k] }).collect() };
    under(jobs, "f_shift", shifted(tune(), 3), 4, plain(), None);
    under(jobs, "f_turn", turned(tune()), 4, plain(), None);
    under(jobs, "f_accent", wandering(tune(), 3), 4, plain(), None);
    under(jobs, "f_all1", turned(shifted(tune(), 5)), 4, Sound { groove: swing, ..plain() }, None);
    under(jobs, "f_all2", wandering(walk(three), 2), 4, Sound { groove: drag, ..plain() }, None);
    under(jobs, "f_all3", turned(wandering(walk(zigzag), 5)), 4, Sound { groove: garage, ..plain() }, None);
    // Filter One's filters in the voice, with the envelope and the accents of Sting.
    use honeydew_audio::filter as o1;
    let with = |kind: usize, character: usize, option: f32| Sound { filter: Some((kind, character, o1::shape_rest(kind), option)), ..plain() };
    for (name, kind, character, option) in [
        ("c_clean", o1::LOW_PASS, o1::CLEAN, 0.5),
        ("c_warm", o1::LOW_PASS, o1::WARM, 0.5),
        ("c_acid", o1::LOW_PASS, o1::ACID, 0.5),
        ("c_scream", o1::LOW_PASS, o1::SCREAM, 0.5),
        ("c_band", o1::BAND_PASS, o1::WARM, 0.5),
        ("c_high", o1::HIGH_PASS, o1::WARM, 0.5),
        ("c_notch", o1::NOTCH, o1::CLEAN, 0.5),
        ("c_comb", o1::COMB, o1::WARM, 0.0),
        ("c_phaser", o1::PHASER, o1::WARM, 0.5),
        ("c_vowel", o1::VOWEL, o1::CLEAN, 0.5),
    ] {
        under(jobs, name, tune(), 4, with(kind, character, option), None);
    }
    // A quick wobble of the cutoff.
    {
        let at = s::LFO_TARGETS.iter().position(|t| t.0 == 2).expect("the cutoff");
        let calm = Sound { cutoff: 0.6, decay: 0.8, env: 0.4, reso: 0.85, ..b() };
        o(jobs, "lfo_o", LONG, high, &calm, vec![(s::lfo_amt(at), 0.8), (s::LFO_POLAR, 1.0), (s::LFO_SHAPE, 0.4), (s::LFO_SYNC, 1.0 / 7.0), (s::BODY, 1.0)]);
        let steps = (LONG.split_whitespace().count() * high.times) as f32;
        jobs.push(("lfo_n".into(), Box::new(move || {
            draft(&line(LONG), high, &calm, Some(&|x, s| s.cutoff = 0.6 + 0.3 * (1.0 - 2.0 * (x * steps).fract())))
        })));
    }
    // Whole lines with a beat.
    let whole = |jobs: &mut Jobs, name: &str, text: &'static str, play: Play, sound: Sound, extra: Vec<(usize, f32)>| {
        let mut set = knobs(&sound);
        set.extend(extra);
        // The line is brought to one level before the beat joins, so that both have the same.
        let join = move |mut x: Vec<f32>| {
            let rms = (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt().max(1e-6);
            x.iter_mut().for_each(|v| *v *= 0.13 / rms);
            beat(&mut x, play);
            x
        };
        jobs.push((format!("{name}_o"), Box::new(move || join(today(&line(text), play, &set, None)))));
        jobs.push((format!("{name}_n"), Box::new(move || join(draft(&line(text), play, &sound, None)))));
    };
    let four = |bpm: f32, oct: i32| Play { bpm, oct, times: 4, gate: 0.7 };
    whole(jobs, "z_psy", ROLL, four(145.0, 1), Sound { cutoff: 0.5, reso: 0.4, env: 0.7, decay: 0.2, accent: 0.6, drive: Some((d1::TUBE, 0.3, 0.3)), ..b() }, vec![fine(1), (9, 0.3), (s::BODY, 1.0)]);
    whole(jobs, "z_acid", ACID, four(136.0, 1), Sound { cutoff: 0.6, reso: 0.95, env: 0.65, drive: Some((d1::TRANSISTOR, 0.5, 0.1)), ..b() }, vec![fine(2), (9, 0.45), (s::BODY, 1.0)]);
    whole(jobs, "z_lead", HIGHS, four(145.0, 2), Sound { table: table("Zap"), wave: 0.15, wave_env: 0.7, cutoff: 0.75, reso: 0.6, thick: 0.4, fx: vec![Fx::Throw(3.0, 0.5, 0.5)], ..b() }, vec![bank("SYNC"), (s::ENV_WAVE, 0.85), (s::UNISON, 0.4), (s::BODY, 1.0)]);
    whole(jobs, "z_dark", LONG, four(132.0, 1), Sound { table: table("Growl"), wave: 0.1, wave_env: 0.8, cutoff: 0.6, reso: 0.5, drive: Some((d1::FOLD, 0.25, 0.2)), fx: vec![Fx::Ensemble(0.5, 0.5)], ..b() }, vec![bank("GROWL"), (s::ENV_WAVE, 0.9), fine(4), (9, 0.25), (s::MOD_MODE, 1.0 / 3.0), (s::MOD_MIX, 0.4), (s::BODY, 1.0)]);
    whole(jobs, "z_hard", SLIDES, four(150.0, 1), Sound { cutoff: 0.6, reso: 0.85, wave: 0.2, drive: Some((d1::CLIP, 0.6, 0.5)), fx: vec![Fx::Mouth(0.2, 0.8, 0.5)], ..b() }, vec![fine(3), (9, 0.6), (s::RES_MODE, 1.0), (s::RES_FREQ, 0.4), (s::RES_FB, 0.5), (s::RES_MIX, 0.5), (s::BODY, 1.0)]);
    whole(jobs, "z_minimal", SPARE, four(128.0, 1), Sound { table: table("Stack"), wave: 0.1, wave_env: 0.7, cutoff: 0.6, reso: 0.5, sub: 0.4, fx: vec![Fx::Tuned(12.0, 0.7, 0.3)], ..b() }, vec![bank("ORGAN"), (s::ENV_WAVE, 0.85), (s::SUB, 0.4), (s::RES_MODE, 5.0 / 9.0), (s::RES_MIX, 0.3), (s::RES_FB, 0.7), (s::BODY, 1.0)]);
}
