//! Automatic tags of samples, read from their file names (the sample browser's filter chips and colour stripes).
//!
//! The libraries a user imports name their files after what is in them (`SAP3_E_Kick_23`, `LK_6AMS_one-shot_HiHat_02`,
//! `EO_90sDT_124_G_Synth_Chord_Stab`), so a word in the name is a good enough guess; there is no index to keep and
//! nothing is written to disk. A sample that matches no word has no tag. A tag is looked for in the order of [`Tag::ALL`],
//! so a `Kick_Loop` is a kick, and `one-shot`/`loop` are a second, independent kind ([`Shape`]).

/// What a sample is, by its name (or by the user's choice, [`TagIndex`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Tag {
    Kick,
    Snare,
    Clap,
    Hat,
    Cymbal,
    Tom,
    Perc,
    Sub808,
    Bass,
    Vocal,
    Lead,
    Pad,
    Pluck,
    Keys,
    Guitar,
    Strings,
    Brass,
    Wavetable,
    Synth,
    Riser,
    Noise,
    Ambient,
    Fx,
}

impl Tag {
    /// Every tag, in the order a name is tried and the chips are listed.
    pub(crate) const ALL: [Tag; 23] = [
        Tag::Kick,
        Tag::Snare,
        Tag::Clap,
        Tag::Hat,
        Tag::Cymbal,
        Tag::Tom,
        Tag::Perc,
        Tag::Sub808,
        Tag::Bass,
        Tag::Vocal,
        Tag::Lead,
        Tag::Pad,
        Tag::Pluck,
        Tag::Keys,
        Tag::Guitar,
        Tag::Strings,
        Tag::Brass,
        Tag::Wavetable,
        Tag::Synth,
        Tag::Riser,
        Tag::Noise,
        Tag::Ambient,
        Tag::Fx,
    ];

    /// The chip's text.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Tag::Kick => "Kick",
            Tag::Snare => "Snare",
            Tag::Clap => "Clap",
            Tag::Hat => "Hat",
            Tag::Cymbal => "Cymbal",
            Tag::Tom => "Tom",
            Tag::Perc => "Perc",
            Tag::Sub808 => "808",
            Tag::Bass => "Bass",
            Tag::Vocal => "Vocal",
            Tag::Lead => "Lead",
            Tag::Pad => "Pad",
            Tag::Pluck => "Pluck",
            Tag::Keys => "Keys",
            Tag::Guitar => "Guitar",
            Tag::Strings => "Strings",
            Tag::Brass => "Brass",
            Tag::Wavetable => "Wavetable",
            Tag::Synth => "Synth",
            Tag::Riser => "Riser",
            Tag::Noise => "Noise",
            Tag::Ambient => "Ambient",
            Tag::Fx => "FX",
        }
    }

    /// The tag a chip's text (as saved in the index) names.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub(crate) fn from_label(label: &str) -> Option<Tag> {
        Tag::ALL.into_iter().find(|t| t.label() == label)
    }

    /// The words (lower case) that give a name this tag. Short ones only count between separators ([`words`]).
    fn words(self) -> &'static [&'static str] {
        match self {
            Tag::Kick => &["kick", "bd", "bassdrum"],
            Tag::Snare => &["snare", "snr", "rim", "rimshot"],
            Tag::Clap => &["clap", "claps"],
            Tag::Hat => &["hat", "hihat", "hh", "openhat", "closedhat"],
            Tag::Cymbal => &["cymbal", "ride", "crash", "splash"],
            Tag::Tom => &["tom", "toms"],
            Tag::Perc => &[
                "perc",
                "conga",
                "bongo",
                "shaker",
                "tamb",
                "cowbell",
                "percussion",
                "clave",
            ],
            Tag::Sub808 => &["808", "808s"],
            Tag::Bass => &["bass", "sub", "reese"],
            Tag::Vocal => &["vox", "vocal", "voice", "acapella", "choir"],
            Tag::Lead => &["lead"],
            Tag::Pad => &["pad", "pads"],
            Tag::Pluck => &["pluck"],
            Tag::Keys => &["keys", "piano", "organ", "rhodes", "epiano"],
            Tag::Guitar => &["guitar", "gtr"],
            Tag::Strings => &["strings", "violin", "cello", "orchestra"],
            Tag::Brass => &["brass", "trumpet", "sax", "trombone"],
            Tag::Wavetable => &["wavetable", "wavetables"],
            Tag::Synth => &["synth", "chord", "stab", "arp"],
            Tag::Riser => &["riser", "sweep", "uplifter", "downlifter"],
            Tag::Noise => &["noise"],
            Tag::Ambient => &["ambient", "atmos", "drone"],
            Tag::Fx => &["fx", "impact", "laser", "whoosh", "glitch"],
        }
    }
}

/// The lower-case words of a file name: runs of letters and digits, and the same split at a change from lower to upper
/// case (`HiHat` is `hi`, `hat`), without the extension.
fn words(name: &str) -> Vec<String> {
    let stem = name.rsplit_once('.').map_or(name, |(stem, ext)| {
        // Only a short extension is cut: `Kick 1.5 hard` keeps its text.
        if ext.len() <= 4 { stem } else { name }
    });
    let mut out = Vec::new();
    let mut word = String::new();
    let mut previous: Option<char> = None;
    for c in stem.chars() {
        let boundary =
            !c.is_alphanumeric() || previous.is_some_and(|p| p.is_lowercase() && c.is_uppercase());
        if boundary && !word.is_empty() {
            out.push(std::mem::take(&mut word).to_lowercase());
        }
        if c.is_alphanumeric() {
            word.push(c);
        }
        previous = Some(c);
    }
    if !word.is_empty() {
        out.push(word.to_lowercase());
    }
    out
}

/// The tag of a sample named `name`: the first of [`Tag::ALL`] one of whose words is a word of the name (or, for
/// words of four letters and more, part of a word: `kicks`, `basslines`).
pub(crate) fn tag_of(name: &str) -> Option<Tag> {
    let words = words(name);
    // `HiHat` split to `hi`, `hat`; `hihat` and `hi-hat` also count whole.
    let joined = words.concat();
    Tag::ALL.into_iter().find(|tag| {
        tag.words().iter().any(|w| {
            words
                .iter()
                .any(|x| x == w || (w.len() >= 4 && x.contains(w)))
                || (w.len() >= 5 && joined.contains(w))
        })
    })
}

/// What else a name says of its sound, as a row's small line has it: its tempo (`120 BPM`) and its key (`F#m`).
pub(crate) fn facts(name: &str) -> Option<String> {
    let stem = name.rsplit_once('.').map_or(name, |(s, _)| s);
    let parts: Vec<&str> = (stem.split(|c: char| !c.is_alphanumeric() && c != '#'))
        .filter(|p| !p.is_empty())
        .collect();
    let number = |s: &str| s.parse::<u32>().ok().filter(|n| (50..=220).contains(n));
    let lower: Vec<String> = parts.iter().map(|p| p.to_lowercase()).collect();
    let mut bpm = None;
    for (i, p) in lower.iter().enumerate() {
        let next = lower.get(i + 1).is_some_and(|n| n == "bpm");
        let of = p.strip_suffix("bpm").and_then(number);
        bpm = bpm.or(of).or(number(p).filter(|_| next));
    }
    // A loop's lone number in that range is its tempo.
    if bpm.is_none() && shape_of(name) == Some(Shape::Loop) {
        let mut all = lower.iter().filter_map(|p| number(p));
        bpm = all.next().filter(|_| all.next().is_none());
    }
    let key = parts.iter().find(|p| {
        let mut rest = p.chars();
        let note = rest.next().is_some_and(|c| matches!(c, 'A'..='G'));
        let rest = rest.as_str();
        let bare = rest.trim_start_matches(['#', 'b']);
        let kind = matches!(bare, "m" | "min" | "maj" | "Min" | "Maj");
        note && rest.len() - bare.len() <= 1 && (kind || bare.is_empty() && !rest.is_empty())
    });
    let words: Vec<String> = (bpm.map(|n| format!("{n} BPM")).into_iter())
        .chain(key.map(|k| (*k).to_owned()))
        .collect();
    (!words.is_empty()).then(|| words.join("  "))
}

/// A sample played once or a loop, by its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Shape {
    OneShot,
    Loop,
}

impl Shape {
    pub(crate) const ALL: [Shape; 2] = [Shape::OneShot, Shape::Loop];

    /// The chip's text.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Shape::OneShot => "One-shot",
            Shape::Loop => "Loop",
        }
    }
}

/// Whether the name says `loop` or `one-shot`/`oneshot`/`one shot`; none of both: `None`.
pub(crate) fn shape_of(name: &str) -> Option<Shape> {
    let lower = name.to_lowercase();
    let compact: String = lower.chars().filter(|c| c.is_alphanumeric()).collect();
    if compact.contains("oneshot") || compact.contains("1shot") {
        Some(Shape::OneShot)
    } else if compact.contains("loop") {
        Some(Shape::Loop)
    } else {
        None
    }
}

/// Whether the sample at `path` named `name` is a one-shot or a loop: what its name says ([`shape_of`]), else the
/// folders it lies in, the nearest first, else its tempo (`128bpm`), which only a loop has. Most single sounds do not
/// say that they are one, so what nothing calls a loop is a one-shot.
pub(crate) fn shape_of_file(path: &std::path::Path, name: &str) -> Shape {
    let folders = (path.ancestors().skip(1).take(3))
        .filter_map(|dir| dir.file_name())
        .find_map(|dir| shape_of(&dir.to_string_lossy()));
    let tempo = || {
        let lower = name.to_lowercase();
        let digit = |s: &str| {
            s.trim_end_matches([' ', '_', '-'])
                .ends_with(|c: char| c.is_ascii_digit())
        };
        lower.match_indices("bpm").any(|(at, _)| {
            digit(&lower[..at]) || lower[at + 3..].starts_with(|c: char| c.is_ascii_digit())
        })
    };
    (shape_of(name).or(folders)).unwrap_or_else(|| match tempo() {
        true => Shape::Loop,
        false => Shape::OneShot,
    })
}

/// The user's own choices of tag, by file path, kept in `sample_tags.json` in the user's folder (the names stay the
/// automatic guess for every other sample, which costs next to nothing to work out, so nothing else is cached).
#[derive(Default)]
pub(crate) struct TagIndex {
    manual: std::collections::HashMap<std::path::PathBuf, Tag>,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    file: Option<std::path::PathBuf>,
}

/// The index file's name.
const INDEX_FILE: &str = "sample_tags.json";

impl TagIndex {
    /// The index kept in folder `dir` (`None`: kept nowhere, for the session only), read now.
    pub(crate) fn load(dir: Option<&std::path::Path>) -> Self {
        let file = dir.map(|d| d.join(INDEX_FILE));
        #[cfg_attr(target_arch = "wasm32", allow(unused_mut))]
        let mut manual = std::collections::HashMap::new();
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(text) = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok())
            && let Ok(map) =
                serde_json::from_str::<std::collections::BTreeMap<String, String>>(&text)
        {
            for (path, label) in map {
                if let Some(tag) = Tag::from_label(&label) {
                    manual.insert(path.into(), tag);
                }
            }
        }
        Self { manual, file }
    }

    /// The tag of the sample at `path` named `name`: the user's choice, else a folder of wavetables has nothing else in
    /// it, else the name's guess.
    pub(crate) fn tag(&self, path: &std::path::Path, name: &str) -> Option<Tag> {
        let folder = || {
            let folder = path.parent()?.file_name()?.to_str()?.to_lowercase();
            matches!(folder.as_str(), "wavetable" | "wavetables").then_some(Tag::Wavetable)
        };
        (self.manual.get(path).copied())
            .or_else(folder)
            .or_else(|| tag_of(name))
    }

    /// What the user said the sample at `path` is.
    pub(crate) fn said(&self, path: &std::path::Path) -> Option<Tag> {
        self.manual.get(path).copied()
    }

    /// The user's choice for `paths`; `None` goes back to the names' guess. Saved at once.
    pub(crate) fn set_all(&mut self, paths: &[std::path::PathBuf], tag: Option<Tag>) {
        for path in paths {
            match tag {
                Some(tag) => drop(self.manual.insert(path.clone(), tag)),
                None => drop(self.manual.remove(path)),
            }
        }
        self.save();
    }

    /// A file or a folder moved or was renamed (`to`), or deleted (`None`): the choices for it and what is in it go along.
    pub(crate) fn moved(&mut self, from: &std::path::Path, to: Option<&std::path::Path>) {
        let gone: Vec<_> = (self.manual.keys())
            .filter(|path| path.starts_with(from))
            .cloned()
            .collect();
        for path in &gone {
            let tag = self.manual.remove(path);
            let rest = path.strip_prefix(from).unwrap_or(path);
            if let Some((tag, to)) = tag.zip(to) {
                let to = match rest.as_os_str().is_empty() {
                    true => to.to_owned(),
                    false => to.join(rest),
                };
                self.manual.insert(to, tag);
            }
        }
        if !gone.is_empty() {
            self.save();
        }
    }

    fn save(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(file) = &self.file {
            let map: std::collections::BTreeMap<String, &str> = self
                .manual
                .iter()
                .map(|(p, t)| (p.to_string_lossy().into_owned(), t.label()))
                .collect();
            if let Ok(text) = serde_json::to_string_pretty(&map) {
                // A failure to write loses the choice at the next start only.
                let _ = std::fs::write(file, text);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sample_is_a_loop_by_its_name_its_folder_or_its_tempo_else_a_one_shot() {
        let of = |path: &str| {
            let path = std::path::Path::new(path);
            shape_of_file(path, &path.file_name().unwrap().to_string_lossy())
        };
        assert_eq!(of("My Samples/Kick 01.wav"), Shape::OneShot);
        assert_eq!(of("My Samples/Top Loops/Hats 3.wav"), Shape::Loop);
        assert_eq!(of("Loops/One Shots/Hat.wav"), Shape::OneShot);
        assert_eq!(of("Pack/Rumble 145bpm F.wav"), Shape::Loop);
        assert_eq!(of("Pack/Rumble_145 BPM.wav"), Shape::Loop);
        assert_eq!(of("Loops/Hat one-shot.wav"), Shape::OneShot);
    }

    #[test]
    fn names_of_the_imported_libraries_get_their_tag() {
        let cases = [
            ("SAP3_E_Kick_23_4392026.wav", Some(Tag::Kick)),
            ("LK_6AMS_one-shot_HiHat_02_5205505.wav", Some(Tag::Hat)),
            ("EDMGP_UP_E_Bass_Multi_06_4135783.wav", Some(Tag::Bass)),
            ("EO_90sDT_124_G_Synth_Chord_Stab_01.wav", Some(Tag::Synth)),
            ("Glass_Wavetable_Synth.wav", Some(Tag::Wavetable)),
            ("PSA1_Laser_2_5202810.wav", Some(Tag::Fx)),
            ("LA_ALT_FD_140_Bm_FX_Psy_Oracle.wav", Some(Tag::Fx)),
            ("BERLÍN FELICITÀ [QmA3dSZk3ow].mp3", None),
            ("Kick_Loop_01.wav", Some(Tag::Kick)),
            ("Snare Rim 3.wav", Some(Tag::Snare)),
            ("Big_Clap_02.wav", Some(Tag::Clap)),
            ("808_Long_C.wav", Some(Tag::Sub808)),
            ("Warm_Pad_Cm.wav", Some(Tag::Pad)),
            ("Riser_Epic_8bars.wav", Some(Tag::Riser)),
            ("Vocal_Chop_Am.flac", Some(Tag::Vocal)),
        ];
        for (name, tag) in cases {
            assert_eq!(tag_of(name), tag, "{name}");
        }
    }

    #[test]
    fn a_manual_choice_wins_and_goes_along_with_a_moved_file() {
        let dir = std::env::temp_dir().join(format!("hd_tags_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (a, b) = (dir.join("Kick_1.wav"), dir.join("sub").join("Kick_1.wav"));
        let mut index = TagIndex::load(Some(&dir));
        assert_eq!(index.tag(&a, "Kick_1.wav"), Some(Tag::Kick));
        index.set_all(std::slice::from_ref(&a), Some(Tag::Perc));
        assert_eq!(index.tag(&a, "Kick_1.wav"), Some(Tag::Perc));
        // It was written: a new index reads it back.
        assert_eq!(TagIndex::load(Some(&dir)).tag(&a, "x"), Some(Tag::Perc));
        index.moved(&a, Some(&b));
        assert_eq!(index.tag(&b, "Kick_1.wav"), Some(Tag::Perc));
        assert_eq!(index.tag(&a, "Kick_1.wav"), Some(Tag::Kick));
        index.set_all(std::slice::from_ref(&b), None);
        assert_eq!(index.tag(&b, "Kick_1.wav"), Some(Tag::Kick));
        // A folder takes the choices for its samples along.
        let (old, new) = (dir.join("Pack"), dir.join("Moved"));
        index.set_all(&[old.join("x.wav"), old.join("y.wav")], Some(Tag::Pad));
        index.moved(&old, Some(&new));
        assert_eq!(index.tag(&old.join("x.wav"), "x.wav"), None);
        assert_eq!(index.tag(&new.join("y.wav"), "y.wav"), Some(Tag::Pad));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_short_word_counts_only_as_a_whole_word() {
        // `sub` is no part of `subtle`, `bd` none of `abdomen`.
        assert_eq!(tag_of("Subtle_Texture.wav"), None);
        assert_eq!(tag_of("Sub_Drop.wav"), Some(Tag::Bass));
        assert_eq!(tag_of("abdomen.wav"), None);
    }

    #[test]
    fn loops_and_one_shots_are_told_apart() {
        assert_eq!(
            shape_of("LK_6AMS_one-shot_HiHat_02.wav"),
            Some(Shape::OneShot)
        );
        assert_eq!(shape_of("Drum_Loop_124.wav"), Some(Shape::Loop));
        assert_eq!(shape_of("SAP3_E_Kick_23.wav"), None);
    }

    #[test]
    fn a_name_says_its_tempo_and_its_key() {
        let of = |name: &str| facts(name).unwrap_or_default();
        assert_eq!(of("Loop shuffle 132.wav"), "132 BPM");
        assert_eq!(of("Bass_120bpm_F#m.wav"), "120 BPM  F#m");
        assert_eq!(of("Pad 90 BPM Cmaj.wav"), "90 BPM  Cmaj");
        // A number that is no loop's, a year, a lone capital: none of these is a tempo or a key.
        assert_eq!(of("Kick 120.wav"), "");
        assert_eq!(of("A Kick 1999.wav"), "");
    }
}
