//! Automatic tags of samples, read from their file names (the sample browser's filter chips and colour stripes).
//!
//! The libraries a user imports name their files after what is in them (`SAP3_E_Kick_23`, `LK_6AMS_one-shot_HiHat_02`,
//! `EO_90sDT_124_G_Synth_Chord_Stab`), so a word in the name is a good enough guess; there is no index to keep and
//! nothing is written to disk. A sample that matches no word has no tag. A tag is looked for in the order of [`Tag::ALL`],
//! so a `Kick_Loop` is a kick, and `one-shot`/`loop` are a second, independent kind ([`Shape`]).

/// What a sample is, by its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Tag {
    Kick,
    Snare,
    Hat,
    Perc,
    Bass,
    Synth,
    Vocal,
    Fx,
}

impl Tag {
    /// Every tag, in the order a name is tried and the chips are listed.
    pub(crate) const ALL: [Tag; 8] = [
        Tag::Kick,
        Tag::Snare,
        Tag::Hat,
        Tag::Perc,
        Tag::Bass,
        Tag::Synth,
        Tag::Vocal,
        Tag::Fx,
    ];

    /// The chip's text.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Tag::Kick => "Kick",
            Tag::Snare => "Snare",
            Tag::Hat => "Hat",
            Tag::Perc => "Perc",
            Tag::Bass => "Bass",
            Tag::Synth => "Synth",
            Tag::Vocal => "Vocal",
            Tag::Fx => "FX",
        }
    }

    /// The words (lower case) that give a name this tag. Short ones only count between separators ([`words`]).
    fn words(self) -> &'static [&'static str] {
        match self {
            Tag::Kick => &["kick", "bd", "bassdrum"],
            Tag::Snare => &["snare", "snr", "clap", "rim"],
            Tag::Hat => &["hat", "hihat", "hh", "cymbal", "ride", "crash"],
            Tag::Perc => &[
                "perc",
                "tom",
                "conga",
                "bongo",
                "shaker",
                "tamb",
                "cowbell",
                "percussion",
            ],
            Tag::Bass => &["bass", "808", "sub", "reese"],
            Tag::Synth => &[
                "synth",
                "chord",
                "stab",
                "pad",
                "lead",
                "pluck",
                "arp",
                "keys",
                "piano",
                "wavetable",
                "organ",
            ],
            Tag::Vocal => &["vox", "vocal", "voice", "acapella", "choir"],
            Tag::Fx => &[
                "fx",
                "riser",
                "sweep",
                "impact",
                "laser",
                "noise",
                "downlifter",
                "uplifter",
                "whoosh",
            ],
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_of_the_imported_libraries_get_their_tag() {
        let cases = [
            ("SAP3_E_Kick_23_4392026.wav", Some(Tag::Kick)),
            ("LK_6AMS_one-shot_HiHat_02_5205505.wav", Some(Tag::Hat)),
            ("EDMGP_UP_E_Bass_Multi_06_4135783.wav", Some(Tag::Bass)),
            ("EO_90sDT_124_G_Synth_Chord_Stab_01.wav", Some(Tag::Synth)),
            ("PSA1_Laser_2_5202810.wav", Some(Tag::Fx)),
            ("LA_ALT_FD_140_Bm_FX_Psy_Oracle.wav", Some(Tag::Fx)),
            ("BERLÍN FELICITÀ [QmA3dSZk3ow].mp3", None),
            ("Kick_Loop_01.wav", Some(Tag::Kick)),
            ("Snare Rim 3.wav", Some(Tag::Snare)),
            ("Vocal_Chop_Am.flac", Some(Tag::Vocal)),
        ];
        for (name, tag) in cases {
            assert_eq!(tag_of(name), tag, "{name}");
        }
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
}
