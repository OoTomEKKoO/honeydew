//! What the app costs, for SETTINGS' performance page (owner, 29.12.: which part of it eats the battery): the audio
//! thread's load over the last minute, the frames drawn, and who asked for them. Always counted, as the page itself hides
//! what it is about: a handful of numbers a frame.

use eframe::egui::{Context, Event};

use crate::ui::performance::FrameCount;

/// The minute's bars, and how long one is, s.
pub const BINS: usize = 120;
const BIN_S: f64 = 60.0 / BINS as f64;

/// A track's load and those of its modules, as shares of the time there is.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrackLoad {
    pub id: i32,
    pub name: String,
    pub color: eframe::egui::Color32,
    pub load: f32,
    pub modules: Vec<(String, f32)>,
}

/// Who asked for frames: the frames of each of the last 60 seconds.
#[derive(Clone, Debug)]
struct Asker {
    name: &'static str,
    seconds: [u8; 60],
}

#[derive(Debug)]
pub struct Usage {
    /// The highest load of each bar, the last one now, and the time it stands for, in bars.
    bins: [f32; BINS],
    bin: i64,
    askers: Vec<Asker>,
    second: i64,
    pub frames: FrameCount,
    pub underruns: u64,
    pub load: f32,
    pub tracks: Vec<TrackLoad>,
}

impl Default for Usage {
    fn default() -> Self {
        Self {
            bins: [0.0; BINS],
            bin: 0,
            askers: Vec::new(),
            second: 0,
            frames: FrameCount::default(),
            underruns: 0,
            load: 0.0,
            tracks: Vec::new(),
        }
    }
}

/// The source files that do not say well enough by their name what moves.
const NAMES: [(&str, &str); 16] = [
    ("clips", "Selected clips or notes"),
    ("deck", "Clock and meters"),
    ("leaving", "Closing windows"),
    ("sheet", "Windows"),
    ("popup", "Menus"),
    ("arc", "Knobs"),
    ("main_screen", "Playlist"),
    ("mod_bar", "MOD row"),
    ("mod_window", "Modulator window"),
    ("housed", "Mixer"),
    ("pads", "Drum pads"),
    ("drums", "Drum pads"),
    ("window", "Sample display"),
    ("views", "Windows"),
    ("mod", "Editor"),
    ("anim", "Animations"),
];

/// What the source `file` is called on the page: a card by its module's name.
fn called(file: &str) -> Option<String> {
    let mut parts = file.rsplit(['/', '\\']);
    let stem = parts.next()?.trim_end_matches(".rs");
    // egui's own, and the page itself.
    if !file.replace('\\', "/").starts_with("src/") || matches!(stem, "app" | "performance") {
        return None;
    }
    let stem = match stem {
        // `piano_roll/mod.rs` goes by its folder.
        "mod" => parts.next()?,
        other => other,
    };
    if let Some((_, name)) = NAMES.iter().find(|(s, _)| *s == stem) {
        return Some((*name).to_owned());
    }
    let mut name = stem.replace('_', " ");
    let first = name.get(..1)?.to_uppercase();
    name.replace_range(..1, &first);
    Some(name)
}

/// The names the app gives its own reasons, beside the files' ([`Usage::frame`]).
pub const TOUCH: &str = "Your touch";
pub const PLAYS: &str = "Playhead";
pub const SOUNDS: &str = "Meters after the sound";

impl Usage {
    /// A frame at `now` that took `work_s`, with the audio at `load`. `why`: the app's own reason for the next one;
    /// `moved`: the files of what moves with the sound ([`crate::ui::anim::take_moved`]).
    pub fn frame(
        &mut self,
        ctx: &Context,
        (now, work_s, load): (f64, f64, f32),
        why: Option<&'static str>,
        moved: &[&'static str],
    ) {
        self.frames.frame(now, work_s);
        self.load = load;
        let bin = (now / BIN_S) as i64;
        // The bars slept through (the app was in the background) are empty.
        for _ in 0..(bin - self.bin).clamp(0, BINS as i64) {
            self.bins.rotate_left(1);
            self.bins[BINS - 1] = 0.0;
        }
        self.bin = bin;
        let last = &mut self.bins[BINS - 1];
        *last = last.max(load.clamp(0.0, 1.0));
        let second = now as i64;
        let gone = (second - self.second).clamp(0, 60) as usize;
        if gone > 0 {
            self.second = second;
            for a in &mut self.askers {
                a.seconds.rotate_left(gone % 60);
                a.seconds[60 - gone..].fill(0);
            }
            self.askers.retain(|a| a.seconds.iter().any(|&n| n > 0));
        }
        let touched = ctx.input(|i| {
            let any = |e: &Event| !matches!(e, Event::WindowFocused(_));
            i.pointer.any_down() || i.events.iter().any(any)
        });
        if touched {
            return self.count(TOUCH);
        }
        let causes = ctx.repaint_causes();
        let mut files: Vec<&'static str> = causes.iter().map(|c| c.file).collect();
        files.extend(moved);
        files.extend(why);
        files.sort_unstable();
        files.dedup();
        files.into_iter().for_each(|f| self.count(f));
    }

    fn count(&mut self, name: &'static str) {
        let at = self.askers.iter().position(|a| a.name == name);
        let at = at.unwrap_or_else(|| {
            let seconds = [0; 60];
            self.askers.push(Asker { name, seconds });
            self.askers.len() - 1
        });
        let now = &mut self.askers[at].seconds[59];
        *now = now.saturating_add(1);
    }

    /// The load's bars over the last minute, `now` at the right.
    pub fn minute(&self, now: f64) -> impl Iterator<Item = f32> + '_ {
        let gone = ((now / BIN_S) as i64 - self.bin).clamp(0, BINS as i64) as usize;
        // The bar just begun, which no frame has counted yet, stands where the sound is.
        let empty = std::iter::repeat_n(if gone == 1 { self.load } else { 0.0 }, gone);
        self.bins[gone..].iter().copied().chain(empty)
    }

    /// Who asked for the most frames over the last minute, the most first: a name, the frames and the most in one second.
    pub fn askers(&self) -> Vec<(String, u32, u8)> {
        let mut all: Vec<(String, u32, u8)> = Vec::new();
        for a in &self.askers {
            let name = match [TOUCH, PLAYS, SOUNDS].contains(&a.name) {
                true => a.name.to_owned(),
                false => match called(a.name) {
                    Some(name) => name,
                    None => continue,
                },
            };
            let sum = a.seconds.iter().map(|&n| u32::from(n)).sum();
            let most = a.seconds.iter().copied().max().unwrap_or(0);
            match all.iter_mut().find(|x| x.0 == name) {
                Some(x) => (x.1, x.2) = (x.1.max(sum), x.2.max(most)),
                None => all.push((name, sum, most)),
            }
        }
        all.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(u: &mut Usage, now: f64, load: f32, why: Option<&'static str>, moved: &[&'static str]) {
        u.frame(&Context::default(), (now, 0.004, load), why, moved);
    }

    #[test]
    fn a_file_is_called_by_what_it_draws() {
        let name = |f| called(f).unwrap_or_default();
        assert_eq!(name("src/panels/fx/filter_one.rs"), "Filter one");
        assert_eq!(name("src\\panels\\fx\\compressor.rs"), "Compressor");
        assert_eq!(name("src/ui/piano_roll/mod.rs"), "Piano roll");
        assert_eq!(name("src/ui/clips.rs"), "Selected clips or notes");
        assert_eq!(name("src/app.rs"), "");
        assert_eq!(name("/registry/egui-0.33.3/src/context.rs"), "");
    }

    #[test]
    fn the_askers_of_the_last_minute_come_the_busiest_first_and_go_after_it() {
        let mut u = Usage::default();
        for k in 0..120 {
            let card: &[&str] = if k % 4 == 0 {
                &["src/panels/fx/gate.rs"]
            } else {
                &[]
            };
            at(&mut u, 10.0 + f64::from(k) / 60.0, 0.1, Some(PLAYS), card);
        }
        let named = u.askers();
        assert_eq!((named[0].0.as_str(), named[0].1), (PLAYS, 120));
        assert_eq!((named[1].0.as_str(), named[1].1), ("Gate", 30));
        assert!((59..=61).contains(&named[0].2), "{}", named[0].2);
        at(&mut u, 80.0, 0.0, None, &[]);
        assert!(u.askers().is_empty());
    }

    #[test]
    fn the_minute_moves_on_with_the_time_and_keeps_the_highest_load_of_a_bar() {
        let mut u = Usage::default();
        at(&mut u, 100.0, 0.2, None, &[]);
        at(&mut u, 100.1, 0.5, None, &[]);
        at(&mut u, 100.2, 0.3, None, &[]);
        at(&mut u, 105.0, 0.1, None, &[]);
        let bars: Vec<f32> = u.minute(105.0).collect();
        assert_eq!(
            (bars.len(), bars[BINS - 1], bars[BINS - 11]),
            (BINS, 0.1, 0.5)
        );
        // Seen a second later with no frame between.
        let bars: Vec<f32> = u.minute(106.0).collect();
        assert_eq!(
            (bars.len(), bars[BINS - 3], bars[BINS - 1]),
            (BINS, 0.1, 0.0)
        );
        at(&mut u, 400.0, 0.0, None, &[]);
        assert!(u.minute(400.0).all(|b| b == 0.0));
    }
}
