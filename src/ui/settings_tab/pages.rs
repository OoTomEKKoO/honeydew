//! SETTINGS as the app shows it (owner's design): a start page with a search
//! field, the four settings changed most as `QUICK` keys and a row for each of ten topics, and behind each row a short
//! page of plates with switches, faders and pick fields. What a row edits is the parent's [`ROWS`]; this file only says
//! where each one stands and what it is called here. A row the parent shows and no topic names stands at the end of
//! `Advanced`, so that none can get lost.

use eframe::egui::{Align2, Color32, Id, Rect, Response, Sense, Ui, UiBuilder, Vec2, pos2, vec2};

use super::{
    Choice, INPUT_GAIN_DB, Kind, Menu, Row, SettingsTab, buffer_text, gain_text, library_text,
};
use crate::icons::{IconId, draw_icon};
use crate::metrics::{Metrics, UI_SCALE_RANGE};
use crate::settings::{BUFFER_SIZES, Settings};
use crate::theme::{DISABLED_ALPHA, Tint};
use crate::ui::widgets::{Control, ParamMenu, gear, h_slider};
use crate::ui::{UiCtx, anim, focus, sheet};

/// The lights: green is on, red records, and the topics have their own.
const RED: Color32 = sheet::DANGER;
const VIOLET: Tint = Tint::Violet;
const YELLOW: Tint = Tint::Ochre;
const BLUE: Tint = Tint::Sky;

/// Measures in U: the edge at the sides, the widest column, a page's head, a heading, a row, one with a fader or a rail
/// under its name, the search field, a `QUICK` key, a topic's row and the gap between rows.
const EDGE: f32 = 0.45;
const WIDEST: f32 = 24.0;
const HEAD: f32 = 1.9;
const TITLE: f32 = 0.95;
const ROW: f32 = 1.75;
const TALL: f32 = 2.35;
const FIELD: f32 = 1.5;
const QUICK: f32 = 1.85;
const TOPIC: f32 = 2.0;
const GAP: f32 = 0.22;
/// How far a key's cap stands in from the edge of its trough.
const SEAT: f32 = 0.04;

/// One of the start page's rows and the page behind it.
struct Topic {
    name: &'static str,
    word: &'static str,
    icon: IconId,
    light: Tint,
    /// Its plates: a heading, and the labels of the [`super::ROWS`] on it.
    groups: &'static [(&'static str, &'static [&'static str])],
}

/// The topic with displays of its own ([`super::performance`]).
const PERFORMANCE: &str = "Performance";

const TOPICS: [Topic; 10] = [
    Topic {
        name: "Audio",
        word: "Buffer, sound mode, memory",
        icon: IconId::AudioClip,
        light: Tint::Green,
        groups: &[
            (
                "SOUND",
                &[
                    "Sound mode:",
                    "Audio buffer size",
                    "Multi core processing",
                    "Enable background audio (iOS Only)",
                ],
            ),
            ("ECO", &["Eco sound", "Eco screen"]),
            ("MEMORY", &["Sample memory limit:"]),
        ],
    },
    Topic {
        name: "Recording",
        word: "Input, gain, latency, metronome",
        icon: IconId::Record,
        light: Tint::Red,
        groups: &[
            (
                "INPUT",
                &[
                    "Audio input:",
                    "Input gain",
                    "Enable audio recording latency compensation",
                    "Enable multitrack recording",
                ],
            ),
            (
                "METRONOME",
                &[
                    "Enable count-in when recording",
                    "Metronome when recording",
                    "Metronome level",
                ],
            ),
        ],
    },
    Topic {
        name: "MIDI",
        word: "Devices, driver, Bluetooth",
        icon: IconId::WirelessMidi,
        light: Tint::Green,
        groups: &[(
            "DEVICES",
            &[
                "Input device:",
                "MIDI driver:",
                "Scan Bluetooth MIDI Devices",
            ],
        )],
    },
    Topic {
        name: "Look",
        word: "Theme, scaling, animation, meters",
        icon: IconId::Knob,
        light: VIOLET,
        groups: &[
            ("THEME", &["Theme:", "Theme creator"]),
            (
                "SIZE",
                &[
                    "Scaling:",
                    "Scale is currently limited to",
                    "Screen orientation:",
                ],
            ),
            ("MOTION AND KNOBS", &["Animation:", "Legacy knobs"]),
            (
                "METERS",
                &["Show CPU and RAM meters", "Show performance overlay"],
            ),
        ],
    },
    Topic {
        name: "Touch and editors",
        word: "Haptics, half screen, ghost notes",
        icon: IconId::StepSeq,
        light: VIOLET,
        groups: &[
            (
                "TOUCH",
                &[
                    "Haptic feedback:",
                    "Show value while dragging",
                    "Round corners like the screen",
                    "Classic text input dialog",
                ],
            ),
            (
                "EDITORS",
                &[
                    "Open editors on half the screen",
                    "Navigator bar",
                    "Enable ghost notes",
                    "Continuous scrolling during playback",
                    "Show hidden tracks",
                ],
            ),
        ],
    },
    Topic {
        name: "Keyboard",
        word: "Key names, piano colours, middle C",
        icon: IconId::Piano,
        light: YELLOW,
        groups: &[(
            "KEYS",
            &[
                "Show key names on keyboard and piano roll",
                "Piano colours on the keyboard",
                "Show range labels on keyboard",
                "Set middle C to C4",
                "Keyboard in pickers",
            ],
        )],
    },
    Topic {
        name: PERFORMANCE,
        word: "Load of every track, power",
        icon: IconId::Tempo,
        light: Tint::Green,
        groups: &[("SAVE POWER", &["Audio sleep:"])],
    },
    Topic {
        name: "Sound library",
        word: "Your folders, content",
        icon: IconId::SampleBrowser,
        light: YELLOW,
        groups: &[
            (
                "YOUR FOLDERS",
                &["Library folders", "Remove a library folder"],
            ),
            (
                "CONTENT",
                &[
                    "Original content folder",
                    "Install sound library…",
                    "Download sounds over mobile data",
                ],
            ),
        ],
    },
    Topic {
        name: "Song files",
        word: "Versions, folder, sharing, backup",
        icon: IconId::Tracks,
        light: BLUE,
        groups: &[
            (
                "SONGS",
                &[
                    "User folder",
                    "Project version size limit:",
                    "Restore demo songs",
                    "Enable sharing files with nearby devices",
                ],
            ),
            (
                "CLOUD BACKUP",
                &[
                    "You are not signed in",
                    "Sync automatically",
                    "Sync only when connected to WiFi",
                ],
            ),
        ],
    },
    Topic {
        name: "Advanced",
        word: "Logs, reset, remote control",
        icon: IconId::Mixer,
        light: BLUE,
        groups: &[
            (
                "PLUGINS",
                &["Plugin folders", "Plugins", "Forget my plugin folders"],
            ),
            (
                "REMOTE CONTROL (MCP)",
                &[
                    "Enable MCP control",
                    "Port",
                    "Authentication token",
                    "Status",
                ],
            ),
            ("RESET", &["Share logs", "Restore default settings"]),
        ],
    },
];

/// The start page's cabinets: what stands together, by the topics' places.
const CABINETS: [(&str, std::ops::Range<usize>); 3] =
    [("SOUND", 0..3), ("APP", 3..7), ("FILES", 7..TOPICS.len())];

/// Rows of the start page's end, on no topic's page.
const FOOT: [&str; 1] = ["Sound credits"];

/// What a row is called here, and the words under it where its name does not say enough.
fn names(label: &'static str) -> (&'static str, &'static str) {
    match label {
        "Multi core processing" => ("Multi core", "Less load, but may crackle on some phones"),
        "Enable background audio (iOS Only)" => ("Background audio", "iOS only"),
        "Eco sound" => (
            "Eco sound",
            "Filter One and FM coarser while playing, export stays full",
        ),
        "Eco screen" => ("Eco screen", "Fewer pictures a second while playing"),
        "Audio sleep:" => ("Sound sleeps when nothing plays", "A touch wakes it"),
        "Audio buffer size" => ("Audio buffer", ""),
        "Sample memory limit:" => (
            "Sample memory",
            "Longer samples play from the storage past it",
        ),
        "Enable audio recording latency compensation" => ("Latency compensation", ""),
        "Enable multitrack recording" => ("Multitrack recording", ""),
        "Enable count-in when recording" => ("Count-in before recording", ""),
        "Metronome when recording" => ("Metronome while recording", ""),
        "Scan Bluetooth MIDI Devices" => ("Scan for Bluetooth devices", "Not available yet"),
        "Theme creator" => ("Make your own theme", ""),
        "Open editors on half the screen" => {
            ("Editors on half the screen", "The playlist stays above")
        }
        "Navigator bar" => ("Navigator bar", "The whole song as a strip"),
        "Enable ghost notes" => ("Ghost notes", "Notes of other clips in the background"),
        "Continuous scrolling during playback" => ("Scroll with the playhead", ""),
        "Classic text input dialog" => ("Classic text dialog", "Names in a window of Android's"),
        "Show key names on keyboard and piano roll" => {
            ("Key names", "On the keyboard and the piano roll")
        }
        "Piano colours on the keyboard" => ("Piano colours", "Black and white keys"),
        "Show range labels on keyboard" => ("Range labels", ""),
        "Set middle C to C4" => ("Middle C is C4", "Off: C5"),
        "Keyboard in pickers" => ("Keyboard in the browsers", ""),
        "Project version size limit:" => ("Undo and versions", "The memory they may take"),
        "Enable sharing files with nearby devices" => {
            ("Share with nearby devices", "Not available yet")
        }
        "Sync only when connected to WiFi" => ("Only on WiFi", ""),
        "Library folders" => ("Your folders", ""),
        "Restore demo songs" => ("Demo songs", "Puts them back into your songs"),
        "Restore default settings" => ("Default settings", "Puts every setting back"),
        "Remove a library folder" => ("Remove a folder", ""),
        "Show CPU and RAM meters" => ("CPU and RAM meters", ""),
        "Show performance overlay" => ("Performance overlay", ""),
        "Share logs" => ("Share logs", "Not available yet"),
        "Install sound library…" => ("Sound library", ""),
        "Download sounds over mobile data" => {
            ("Download over mobile data", "Off: it waits for Wi-Fi")
        }
        _ => (label.trim_end_matches(':'), ""),
    }
}

/// Which page shows, how far each was scrolled, and what is searched.
#[derive(Default)]
pub(super) struct Pages {
    /// The open topic; `None` is the start page.
    open: Option<usize>,
    query: String,
    /// The start page's scroll while a topic is open.
    start: f32,
    /// `What's new` was tapped, until it is taken.
    pub whats_new: bool,
    /// The performance page's.
    usage: super::performance::Shown,
}

/// A part of a page: where it lies, from the page's top.
enum Part {
    Search,
    Heading(String),
    Quick,
    /// A cabinet with these topics.
    Topics(std::ops::Range<usize>),
    /// A plate of rows, each an index into the parent's list, with its height.
    Plate(Vec<(usize, &'static Row, f32)>),
    /// A display of the performance page.
    Usage(super::performance::Plate),
    Foot,
}

fn height(row: &Row) -> f32 {
    match row.kind {
        Kind::BufferSize | Kind::InputGain | Kind::Level | Kind::Scaling => TALL,
        Kind::Dropdown(choice) if segments(choice).is_some() => {
            // Room for the words under its name.
            let word = if names(row.label).1.is_empty() {
                0.0
            } else {
                0.75
            };
            TALL + 0.35 + word
        }
        Kind::ScaleLimit => 1.0,
        _ => ROW,
    }
}

/// The items of a choice short enough to show all of them.
fn segments(choice: Choice) -> Option<Vec<(usize, String)>> {
    matches!(
        choice,
        Choice::Animation
            | Choice::Haptics
            | Choice::Orientation
            | Choice::SoundMode
            | Choice::Sleep
    )
    .then(|| choice.items())
}

impl SettingsTab {
    /// The start page's `What's new` was tapped since the last call.
    pub fn take_whats_new(&mut self) -> bool {
        std::mem::take(&mut self.pages.whats_new)
    }

    /// The close key (Android's back) on a topic's page, or over a search: back to the start page. Whether it did.
    pub fn back(&mut self) -> bool {
        if !self.pages.query.is_empty() {
            self.pages.query.clear();
            return true;
        }
        if self.pages.open.take().is_some() {
            self.offset = self.pages.start;
            self.kinetic = Default::default();
            return true;
        }
        false
    }

    /// The performance page is open: the app then works out what each track takes ([`SettingsTab::usage`]).
    pub fn shows_performance(&self) -> bool {
        (self.pages.open).is_some_and(|t| TOPICS[t].name == PERFORMANCE)
    }

    /// Opens topic `n`'s page (the pictures).
    #[cfg(test)]
    pub fn show_topic(&mut self, n: Option<usize>) {
        self.pages.open = n;
    }

    /// Opens the page that `label`'s row is on, or the start page for one on none, from its top.
    #[cfg(test)]
    pub(crate) fn show_page_of(&mut self, label: &str) {
        let on = |t: &Topic| t.groups.iter().any(|(_, rows)| rows.contains(&label));
        let last = (self.unnamed().contains(&label)).then(|| TOPICS.len() - 1);
        self.pages.open = TOPICS.iter().position(on).or(last);
        (self.offset, self.kinetic) = (0.0, Default::default());
    }

    /// What `label`'s row is called on its page.
    #[cfg(test)]
    pub(super) fn shown_name(label: &'static str) -> &'static str {
        names(label).0
    }

    /// Whether [`Self::back`] has somewhere to go.
    pub fn goes_back(&self) -> bool {
        self.pages.open.is_some() || !self.pages.query.is_empty()
    }

    /// The parts of the page that shows, for the `rows` there are.
    fn parts(&self, m: &Metrics) -> Vec<Part> {
        let rows = self.rows();
        let limited = m.scale_limited_to().is_some();
        let plate = |labels: &[&str]| -> Vec<(usize, &'static Row, f32)> {
            (labels.iter())
                .filter_map(|label| {
                    let at = rows
                        .iter()
                        .position(|r| r.label == *label && !matches!(r.kind, Kind::Header))?;
                    Some((at, rows[at], height(rows[at])))
                })
                .filter(|(_, r, _)| limited || !matches!(r.kind, Kind::ScaleLimit))
                .collect()
        };
        let plates = |topic: usize, only: Option<&str>| -> Vec<(String, Vec<_>)> {
            let t = &TOPICS[topic];
            let mut plates: Vec<(String, Vec<_>)> = (t.groups.iter())
                .map(|(name, labels)| ((*name).to_owned(), plate(labels)))
                .collect();
            if topic + 1 == TOPICS.len() {
                plates.push(("MORE".to_owned(), plate(&self.unnamed())));
            }
            for (_, rows) in &mut plates {
                rows.retain(|(_, r, _)| {
                    let (name, word) = names(r.label);
                    only.is_none_or(|q| {
                        [name, word, r.label, t.name]
                            .iter()
                            .any(|s| s.to_lowercase().contains(q))
                    })
                });
            }
            plates.retain(|(_, rows)| !rows.is_empty());
            plates
        };
        let laid = |plates: Vec<(String, Vec<_>)>| {
            (plates.into_iter()).flat_map(|(name, rows)| [Part::Heading(name), Part::Plate(rows)])
        };
        if let Some(topic) = self.pages.open {
            let usage = super::performance::PLATES.iter();
            let usage = (usage.filter(|_| self.shows_performance()))
                .flat_map(|&(name, p)| [Part::Heading(name.to_owned()), Part::Usage(p)]);
            return usage.chain(laid(plates(topic, None))).collect();
        }
        let query = self.pages.query.trim().to_lowercase();
        let mut parts = vec![Part::Search];
        if query.is_empty() {
            parts.extend([Part::Heading("QUICK".to_owned()), Part::Quick]);
            for (name, topics) in CABINETS {
                parts.extend([Part::Heading(name.to_owned()), Part::Topics(topics)]);
            }
            parts.push(Part::Foot);
        } else {
            for (i, topic) in TOPICS.iter().enumerate() {
                // One plate a topic, under its name.
                let found: Vec<_> = (plates(i, Some(&query)).into_iter())
                    .flat_map(|(_, rows)| rows)
                    .collect();
                if !found.is_empty() {
                    parts.extend(laid(vec![(topic.name.to_uppercase(), found)]));
                }
            }
            if parts.len() == 1 {
                parts.push(Part::Heading("NOTHING FOUND".to_owned()));
            }
        }
        parts
    }

    /// The rows no topic names.
    fn unnamed(&self) -> Vec<&'static str> {
        (self.rows().iter())
            .filter(|r| !matches!(r.kind, Kind::Header))
            .map(|r| r.label)
            .filter(|label| {
                let named = |t: &Topic| t.groups.iter().any(|(_, rows)| rows.contains(label));
                !FOOT.contains(label) && !TOPICS.iter().any(named)
            })
            .collect()
    }

    /// Draws the page that shows in `page` and applies the edits.
    pub(super) fn show_pages(&mut self, ui: &mut Ui, cx: &UiCtx, page: Rect, s: &mut Settings) {
        let m = cx.m;
        let id = Id::new("settings_tab");
        // Up to the tabs over it, and past the panel's foot.
        let floor = Rect::from_x_y_ranges(
            page.x_range(),
            page.top() - m.u(0.25)..=page.bottom() + m.u(1.0),
        );
        gear::metal(ui.painter(), cx, floor, (0.03, -0.1));
        let width = (page.width() - 2.0 * m.u(EDGE)).min(m.u(WIDEST));
        let column = Rect::from_center_size(page.center(), vec2(width, page.height()));
        let mut page = page;
        // The head of a topic's page stays while its rows scroll.
        if let Some(open) = self.pages.open {
            let head = column.with_max_y(page.top() + m.u(HEAD));
            page.min.y = head.bottom();
            if self.head(ui, cx, head, &TOPICS[open]) {
                self.back();
                ui.ctx().request_repaint();
                return;
            }
        }
        if self.shows_performance() {
            self.pages.usage.begin(ui, &self.usage);
        }
        let parts = self.parts(m);
        let part_h = |p: &Part| match p {
            Part::Search => m.u(FIELD + 0.1),
            Part::Heading(_) => m.u(TITLE),
            Part::Quick => m.u(QUICK + 0.45),
            Part::Topics(t) => m.u(TOPIC * t.len() as f32 + 0.3),
            Part::Plate(rows) => m.u(rows.iter().map(|r| r.2).sum::<f32>() + 0.3),
            Part::Usage(p) => m.u(self.pages.usage.height(*p, &self.usage) + 0.3),
            Part::Foot => m.u(2.6),
        };
        let parts: Vec<(Part, f32)> = (parts.into_iter())
            .map(|p| {
                let h = part_h(&p);
                (p, h)
            })
            .collect();
        let content = parts.iter().map(|p| p.1).sum::<f32>() + m.u(0.6);
        let top = page.top()
            - crate::ui::main_menu::scroll(
                ui,
                id.with(("page", self.pages.open)),
                m.u(1.0),
                &mut self.kinetic,
                page,
                content,
                &mut self.offset,
            );
        let clip = ui.clip_rect();
        ui.set_clip_rect(clip.intersect(page));
        let mut y = top;
        for (part, h) in &parts {
            let r = Rect::from_x_y_ranges(column.x_range(), y..=y + h);
            y = r.bottom();
            if !ui.is_rect_visible(r) {
                continue;
            }
            match part {
                Part::Search => {
                    let field = r.with_max_y(r.top() + m.u(FIELD));
                    let hint = "Search settings";
                    let search = id.with("search");
                    if sheet::search_field(ui, cx, search, field, &mut self.pages.query, hint) {
                        self.offset = 0.0;
                    }
                }
                Part::Heading(name) => {
                    let line = r
                        .with_min_y(r.top() + m.u(0.2))
                        .with_min_x(r.left() + m.u(0.1));
                    let ink = gear::ink(cx, 0.55);
                    gear::label(ui.painter(), cx, line, Align2::LEFT_CENTER, name, 8, ink);
                }
                Part::Quick => self.quick(ui, cx, r.with_max_y(r.top() + m.u(QUICK)), s),
                Part::Topics(topics) => {
                    let front = r.with_max_y(r.bottom() - m.u(0.3));
                    gear::front(ui.painter(), cx, front, m.u(0.2));
                    for (n, i) in topics.clone().enumerate() {
                        let top = front.top() + m.u(TOPIC) * n as f32;
                        let row = Rect::from_x_y_ranges(front.x_range(), top..=top + m.u(TOPIC));
                        if n > 0 {
                            gear::joint(ui.painter(), cx, row.x_range(), row.top());
                        }
                        if topic(ui, cx, id.with(("topic", i)), row, &TOPICS[i]) {
                            self.pages.open = Some(i);
                            self.pages.start = self.offset;
                            self.offset = 0.0;
                            self.kinetic = Default::default();
                            ui.ctx().request_repaint();
                        }
                    }
                }
                Part::Plate(rows) => {
                    let plate = r.with_max_y(r.bottom() - m.u(0.3));
                    gear::front(ui.painter(), cx, plate, m.u(0.2));
                    let mut y = plate.top();
                    for (n, &(index, row, h)) in rows.iter().enumerate() {
                        let line = Rect::from_x_y_ranges(plate.x_range(), y..=y + m.u(h));
                        y = line.bottom();
                        if n > 0 {
                            gear::joint(ui.painter(), cx, line.x_range(), line.top());
                        }
                        if ui.is_rect_visible(line) {
                            self.line(ui, cx, index, row, line.shrink2(vec2(m.u(0.45), 0.0)), s);
                        }
                    }
                }
                Part::Usage(p) => {
                    let plate = r.with_max_y(r.bottom() - m.u(0.3));
                    (self.pages.usage).show(ui, cx, plate, *p, &self.usage);
                }
                Part::Foot => self.foot(ui, cx, r),
            }
        }
        ui.set_clip_rect(clip);
        self.popup(ui, cx, s);
    }

    /// A topic's head: the key back to the start page and the topic's name. Whether the key was tapped.
    fn head(&mut self, ui: &mut Ui, cx: &UiCtx, r: Rect, topic: &Topic) -> bool {
        let m = cx.m;
        let row = r.with_max_y(r.bottom() - m.u(0.3));
        let key = Rect::from_min_size(row.min, vec2(m.u(1.6), row.height()));
        let id = Id::new("settings_tab").with("back");
        let tapped = raised_key(ui, cx, id, key, "Back", None, |ui, r| {
            draw_icon(
                ui.painter(),
                r,
                IconId::ChevronLeft,
                gear::ink(cx, 0.9),
                0.7,
                m,
            );
        });
        let icon = Rect::from_min_size(
            pos2(key.right() + m.u(0.35), row.top()),
            Vec2::splat(row.height()),
        );
        let well = Rect::from_center_size(icon.center(), Vec2::splat(m.u(1.3)));
        gear::glass(ui.painter(), cx, well, m.u(0.2));
        draw_icon(
            ui.painter(),
            well,
            topic.icon,
            gear::hue(topic.light),
            0.62,
            m,
        );
        let text = row.with_min_x(icon.right() + m.u(0.25));
        let ink = gear::ink(cx, 0.95);
        gear::label(
            ui.painter(),
            cx,
            text,
            Align2::LEFT_CENTER,
            topic.name,
            13,
            ink,
        );
        tapped
    }

    /// The four settings changed most: a key with the value over its name.
    fn quick(&mut self, ui: &mut Ui, cx: &UiCtx, r: Rect, s: &mut Settings) {
        let m = cx.m;
        // Four dark displays in one front; the one that is on has its light.
        gear::front(ui.painter(), cx, r, m.u(0.2));
        let gap = m.u(0.16);
        let r = r.shrink(m.u(0.24));
        let w = (r.width() - 3.0 * gap) / 4.0;
        let id = Id::new("settings_tab").with("quick");
        let theme = match s.custom_theme.is_empty() {
            true => Choice::Theme.label(s),
            false => cx.theme.name.clone(),
        };
        let metronome = if s.rec_metronome { "On" } else { "Off" };
        let keys = [
            (theme, "Theme", None),
            (format!("{} %", s.ui_scale), "Scaling", None),
            (Choice::Haptics.label(s), "Haptics", None),
            (
                metronome.to_owned(),
                "Metronome",
                s.rec_metronome.then_some(gear::light(cx)),
            ),
        ];
        for (i, (value, name, light)) in keys.iter().enumerate() {
            let key = Rect::from_min_size(
                pos2(r.left() + i as f32 * (w + gap), r.top()),
                vec2(w, r.height()),
            );
            let tapped = flat_key(ui, cx, id.with(i), key, name, |ui, down| {
                gear::glass(ui.painter(), cx, key, m.u(0.18));
                let room = key.shrink2(vec2(m.u(0.12), m.u(0.2)));
                let (up, low) = room.split_top_bottom_at_fraction(0.42);
                let center = Align2::CENTER_CENTER;
                let name = name.to_uppercase();
                gear::label(ui.painter(), cx, up, center, &name, 7, gear::ink(cx, 0.55));
                let ink = light.unwrap_or(gear::ink(cx, if down { 1.0 } else { 0.95 }));
                gear::label(ui.painter(), cx, low, center, value, 11, ink);
            });
            if tapped {
                match i {
                    0 => self.gallery = true,
                    // The scale is a fader: its page.
                    1 => {
                        self.pages.open = TOPICS.iter().position(|t| t.name == "Look");
                        self.pages.start = self.offset;
                        self.offset = 0.0;
                    }
                    2 => self.menu = Some((Menu::Choice(Choice::Haptics), key.center())),
                    _ => s.rec_metronome = !s.rec_metronome,
                }
            }
        }
    }

    /// The start page's end: the sounds' credits, what is new, and the version.
    fn foot(&mut self, ui: &mut Ui, cx: &UiCtx, r: Rect) {
        let m = cx.m;
        let row = Rect::from_min_size(r.min + vec2(0.0, m.u(0.4)), vec2(r.width(), m.u(1.2)));
        let gap = m.u(GAP);
        let w = (row.width() - gap) / 2.0;
        let id = Id::new("settings_tab").with("foot");
        for (i, name) in ["Sound credits", "What's new"].into_iter().enumerate() {
            let key = Rect::from_min_size(
                pos2(row.left() + i as f32 * (w + gap), row.top()),
                vec2(w, row.height()),
            );
            if text_key(ui, cx, id.with(i), key, name, false) {
                match i {
                    0 => self.credits = true,
                    _ => self.pages.whats_new = true,
                }
            }
        }
        let line = r.with_min_y(row.bottom() + m.u(0.15));
        let version = format!("Honeydew {}", crate::ui::main_menu::version());
        let ink = gear::ink(cx, 0.45);
        gear::label(
            ui.painter(),
            cx,
            line,
            Align2::CENTER_CENTER,
            &version,
            7,
            ink,
        );
    }

    /// One row of a plate: its name (and word) at the left, its control at the right or under them.
    fn line(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        index: usize,
        row: &Row,
        r: Rect,
        s: &mut Settings,
    ) {
        let m = cx.m;
        let id = super::row_id(index);
        let mut ui = ui.new_child(UiBuilder::new().max_rect(r));
        let ui = &mut ui;
        if row.kind.disabled() {
            ui.multiply_opacity(DISABLED_ALPHA + 0.1);
        }
        let (name, word) = names(row.label);
        // The name's strip over a fader or a rail, and the room of that.
        let (over, under) = r.split_top_bottom_at_y(r.top() + m.u(1.05));
        let under = under.with_max_y(r.bottom() - m.u(0.3));
        let right = |w: f32| {
            let w = m.u(w).min(r.width() * 0.5);
            Rect::from_center_size(pos2(r.right() - w / 2.0, r.center().y), vec2(w, m.u(1.15)))
        };
        let title = |ui: &Ui, room: Rect, name: &str, word: &str| words(ui, cx, room, name, word);
        let before = |control: Rect| r.with_max_x(control.left() - m.u(0.3));
        // A value at the right end of a fader's strip, and the room its name has before it.
        let of_value = over.with_min_x(over.right() - m.u(4.0).min(over.width() * 0.45));
        let before_value = over.with_max_x(of_value.left() - m.u(0.2));
        let value = |ui: &Ui, text: &str| {
            let room = of_value;
            let ink = gear::ink(cx, 0.9);
            gear::label(ui.painter(), cx, room, Align2::RIGHT_CENTER, text, 9, ink);
        };
        match row.kind {
            Kind::Header => {}
            Kind::Toggle(field) => {
                let at = right(2.0);
                title(ui, before(at), name, word);
                // The whole row flips it.
                if switch(ui, cx, id, r, at, name, Some(*field(s))) {
                    *field(s) ^= true;
                }
            }
            Kind::FixedToggle(on) => {
                let at = right(2.0);
                title(ui, before(at), name, word);
                paint_switch(ui, cx, id, at, on);
            }
            Kind::Latency => {
                let at = right(2.0);
                let on = s.latency_compensation;
                let calibrate = Rect::from_min_max(
                    pos2(at.left() - m.u(3.6), at.top()),
                    pos2(at.left() - m.u(0.3), at.bottom()),
                );
                title(ui, before(if on { calibrate } else { at }), name, word);
                if switch(ui, cx, id, at, at, name, Some(on)) {
                    s.latency_compensation = !on;
                }
                if on {
                    self.calibrate |=
                        text_key(ui, cx, id.with("calibrate"), calibrate, "Calibrate", false);
                }
            }
            Kind::Dropdown(choice) => {
                if let Some(items) = segments(choice) {
                    // Two lines get the room of two, away from the plate's upper edge.
                    let room = over
                        .with_max_y(over.bottom() + if word.is_empty() { 0.0 } else { m.u(0.6) });
                    title(ui, room, name, word);
                    let now = choice.get(s);
                    let items: Vec<_> = (items.iter()).map(|(v, l)| (*v, l.as_str())).collect();
                    let rail = under.with_min_y(under.bottom() - m.u(1.25));
                    if let Some(pick) = rail_of(ui, cx, id, rail, &items, now) {
                        choice.set(s, pick);
                    }
                    return;
                }
                let at = right(5.6);
                title(ui, before(at), name, word);
                let shown = match choice {
                    Choice::Theme if !s.custom_theme.is_empty() => cx.theme.name.clone(),
                    _ => choice.label(s),
                };
                if pick_field(ui, cx, id, at, &shown) {
                    if choice == Choice::Theme {
                        self.gallery = true;
                        return;
                    }
                    self.menu = Some((Menu::Choice(choice), at.center()));
                }
            }
            Kind::MidiDropdown | Kind::AudioInput => {
                let midi = matches!(row.kind, Kind::MidiDropdown);
                let at = right(6.5);
                title(ui, before(at), name, word);
                let shown = match midi {
                    true => s.midi_device.as_str(),
                    false if s.audio_input.is_empty() => super::DEFAULT_INPUT,
                    false => s.audio_input.as_str(),
                };
                if pick_field(ui, cx, id, at, shown) {
                    let menu = if midi { Menu::Midi } else { Menu::AudioInput };
                    self.menu = Some((menu, at.center()));
                    self.midi_rescan |= midi;
                    self.audio_inputs = None;
                }
            }
            Kind::FixedDropdown(shown) => {
                let at = right(5.6);
                title(ui, before(at), name, word);
                pick_field(ui, cx, id, at, shown);
            }
            Kind::Scan | Kind::DisabledButton => title(ui, r, name, word),
            Kind::Level => {
                title(ui, before_value, name, word);
                value(ui, &format!("{} %", (s.metronome_level * 100.0).round()));
                let reset = Settings::default().metronome_level;
                fader(
                    ui,
                    cx,
                    id,
                    under,
                    &mut s.metronome_level,
                    reset,
                    gear::light(cx),
                );
            }
            Kind::InputGain => {
                title(ui, before_value, name, word);
                let (lo, hi) = (*INPUT_GAIN_DB.start(), *INPUT_GAIN_DB.end());
                let of = |db: f32| (db - lo) / (hi - lo);
                let stored = of(s.input_gain_db);
                let mut v = stored;
                fader(
                    ui,
                    cx,
                    id,
                    under,
                    &mut v,
                    of(Settings::default().input_gain_db),
                    RED,
                );
                // Written back only when moved, so that the round trip never changes the setting by a hair.
                if v != stored {
                    s.input_gain_db = lo + v.clamp(0.0, 1.0) * (hi - lo);
                }
                value(ui, &gain_text(s.input_gain_db));
            }
            Kind::BufferSize => {
                title(ui, before_value, name, word);
                let max = (BUFFER_SIZES.len() - 1) as f32;
                let stored = f32::from(s.low_latency.min(max as u8)) / max;
                let mut v = self.buffer_size.unwrap_or(stored);
                let response = fader(ui, cx, id, under, &mut v, 0.0, gear::light(cx));
                // The stream reopens once, as the fader is let go.
                if response.is_pointer_button_down_on() {
                    self.buffer_size = Some(v);
                } else if self.buffer_size.take().is_some() || v != stored {
                    s.low_latency = (v.clamp(0.0, 1.0) * max).round() as u8;
                }
                value(ui, &buffer_text((v.clamp(0.0, 1.0) * max).round() as usize));
            }
            Kind::Scaling => {
                title(ui, before_value, name, word);
                let (lo, hi) = (*UI_SCALE_RANGE.start() as f32, *UI_SCALE_RANGE.end() as f32);
                let stored = (s.ui_scale as f32 - lo) / (hi - lo);
                let mut v = self.scaling.unwrap_or(stored);
                let reset = (crate::metrics::DEFAULT_UI_SCALE as f32 - lo) / (hi - lo);
                let response = fader(ui, cx, id, under, &mut v, reset, gear::light(cx));
                // Held it shows its value; let go, the scale applies.
                if response.is_pointer_button_down_on() {
                    self.scaling = Some(v);
                } else if self.scaling.take().is_some() || v != stored {
                    s.ui_scale = (lo + v.clamp(0.0, 1.0) * (hi - lo)).round() as u32;
                }
                value(ui, &format!("{:.0} %", lo + v.clamp(0.0, 1.0) * (hi - lo)));
            }
            Kind::ScaleLimit => {
                let limit = m.scale_limited_to().unwrap_or(s.ui_scale);
                let note = format!("This window allows {limit} % at the most");
                gear::label(
                    ui.painter(),
                    cx,
                    r,
                    Align2::LEFT_CENTER,
                    &note,
                    8,
                    gear::hue(YELLOW),
                );
            }
            // Android fetches it itself: how far it is, and the key that starts it while there is something to fetch.
            #[cfg(not(any(target_arch = "wasm32", target_os = "ios")))]
            Kind::InstallSounds if cfg!(target_os = "android") => {
                let (state, key) = crate::update::sounds_line();
                let at = right(4.0);
                title(ui, if key.is_some() { before(at) } else { r }, name, &state);
                if key.is_some_and(|key| text_key(ui, cx, id, at, key, false)) {
                    crate::update::download_sounds();
                }
                if crate::update::status().sounds.running() {
                    (ui.ctx()).request_repaint_after(std::time::Duration::from_millis(250));
                }
            }
            Kind::Restore
            | Kind::RestoreDemos
            | Kind::Credits
            | Kind::InstallSounds
            | Kind::ThemeCreator => {
                let label = match row.kind {
                    Kind::Restore => "Reset",
                    Kind::RestoreDemos => "Restore",
                    Kind::InstallSounds => "Install",
                    Kind::ThemeCreator => "Edit",
                    _ => "Open",
                };
                let at = right(4.0);
                title(ui, before(at), name, word);
                let danger = matches!(row.kind, Kind::Restore);
                if text_key(ui, cx, id, at, label, danger) {
                    match row.kind {
                        Kind::Restore => self.menu = Some((Menu::Restore, at.center())),
                        Kind::RestoreDemos => self.restore_demos = true,
                        Kind::InstallSounds => self.install_sounds = true,
                        Kind::ThemeCreator => self.creator = true,
                        _ => self.credits = true,
                    }
                }
            }
            Kind::SignIn => {
                let at = right(4.0);
                title(ui, before(at), name, word);
                text_key(ui, cx, id, at, "Sign in", false);
            }
            Kind::LibraryFolders => {
                let at = right(4.6);
                let access = self.library == Some(true);
                title(ui, before(at), name, &library_text(access, s));
                let label = if access { "Add folder" } else { "Allow access" };
                self.library_tap |= text_key(ui, cx, id, at, label, false);
            }
            Kind::RemoveLibraryFolder => {
                let at = right(4.0);
                title(ui, before(at), name, word);
                let some = !s.library_folders.is_empty();
                if !some {
                    ui.multiply_opacity(DISABLED_ALPHA);
                }
                if text_key(ui, cx, id, at, "Remove", true) && some {
                    self.menu = Some((Menu::LibraryFolders, at.center()));
                }
            }
            Kind::ContentFolder | Kind::UserFolder => {
                let at = right(4.0);
                let (folder, shown) = self.folder(matches!(row.kind, Kind::UserFolder));
                let path = folder.map_or_else(String::new, |p| p.display().to_string());
                title(ui, before(at), name, &path);
                if text_key(ui, cx, id, at, "Open", false) && cfg!(not(target_arch = "wasm32")) {
                    self.reveal = folder.map(|f| f.join(shown));
                }
            }
            // The desktop's own rows keep the look of the list.
            Kind::McpPort
            | Kind::McpToken
            | Kind::McpStatus
            | Kind::PluginFolders
            | Kind::PluginScan
            | Kind::ForgetPluginFolders => self.row(ui, cx, index, row, r, s),
        }
    }
}

/// A row's name, with its word under it where it has one.
pub(crate) fn words(ui: &Ui, cx: &UiCtx, room: Rect, name: &str, word: &str) {
    let left = Align2::LEFT_CENTER;
    if word.is_empty() {
        gear::label(ui.painter(), cx, room, left, name, 10, gear::ink(cx, 0.95));
        return;
    }
    let both = Rect::from_center_size(room.center(), vec2(room.width(), cx.m.u(1.2)));
    let (up, low) = both.split_top_bottom_at_fraction(0.56);
    gear::label(ui.painter(), cx, up, left, name, 10, gear::ink(cx, 0.95));
    gear::label(ui.painter(), cx, low, left, word, 7, gear::ink(cx, 0.55));
}

/// The one trough of keys that lie side by side without a gap ([`raised_key`]).
pub(crate) fn trough(ui: &Ui, cx: &UiCtx, r: Rect) {
    gear::glass(ui.painter(), cx, r, cx.m.u(0.18));
}

/// Keys that do something, side by side in one trough: the one that was tapped.
pub(crate) fn key_row(ui: &mut Ui, cx: &UiCtx, id: Id, r: Rect, names: &[&str]) -> Option<usize> {
    trough(ui, cx, r);
    let keys = gear::key_rects(r, &vec![1.0; names.len()]);
    let mut tapped = None;
    for (i, (key, name)) in keys.into_iter().zip(names).enumerate() {
        if text_key(ui, cx, id.with(i), key, name, false) {
            tapped = Some(i);
        }
    }
    tapped
}

/// A raised key with `face` on it; whether it was tapped.
pub(crate) fn raised_key(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    r: Rect,
    name: &str,
    light: Option<Color32>,
    face: impl FnOnce(&Ui, Rect),
) -> bool {
    let response = focus::interact(ui, r, id, Sense::click());
    response.widget_info(|| {
        eframe::egui::WidgetInfo::labeled(eframe::egui::WidgetType::Button, true, name)
    });
    crate::haptics::pressed(ui.ctx(), &response, crate::haptics::Kind::Button);
    let down = response.is_pointer_button_down_on();
    // A cap of metal in a trough of its own; pressed it sinks under the trough's edge.
    gear::glass(ui.painter(), cx, r, cx.m.u(0.18));
    let r = r.shrink(cx.m.u(SEAT));
    match light {
        Some(_) if !down => gear::raised(ui.painter(), cx, r, light),
        _ => gear::seated(ui.painter(), cx, r, down),
    }
    face(ui, r);
    response.clicked()
}

/// What is tapped where it lies, in the plate or in a window of it: `face` draws it, told whether a finger is on it.
/// Whether it was tapped.
pub(crate) fn flat_key(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    r: Rect,
    name: &str,
    face: impl FnOnce(&Ui, bool),
) -> bool {
    let response = focus::interact(ui, r, id, Sense::click());
    response.widget_info(|| {
        eframe::egui::WidgetInfo::labeled(eframe::egui::WidgetType::Button, true, name)
    });
    crate::haptics::pressed(ui.ctx(), &response, crate::haptics::Kind::Button);
    let down = response.is_pointer_button_down_on();
    face(ui, down);
    if down {
        (ui.painter()).rect_filled(r, cx.m.u(0.18), gear::ink(cx, 0.06));
    }
    response.clicked()
}

/// A key with a word on it, red for what cannot be taken back.
pub(crate) fn text_key(ui: &mut Ui, cx: &UiCtx, id: Id, r: Rect, text: &str, danger: bool) -> bool {
    raised_key(ui, cx, id, r, text, None, |ui, r| {
        let ink = if danger { RED } else { gear::ink(cx, 0.95) };
        let room = r.shrink2(vec2(cx.m.u(0.15), 0.0));
        let text = text.to_uppercase();
        gear::label(ui.painter(), cx, room, Align2::CENTER_CENTER, &text, 9, ink);
    })
}

/// A topic's row on the start page; whether it was tapped.
fn topic(ui: &mut Ui, cx: &UiCtx, id: Id, r: Rect, t: &Topic) -> bool {
    let m = cx.m;
    flat_key(ui, cx, id, r, t.name, |ui, _| {
        let icon = Rect::from_center_size(
            pos2(r.left() + m.u(1.05), r.center().y),
            Vec2::splat(m.u(1.3)),
        );
        gear::glass(ui.painter(), cx, icon, m.u(0.2));
        draw_icon(ui.painter(), icon, t.icon, gear::hue(t.light), 0.62, m);
        let go = Rect::from_center_size(
            pos2(r.right() - m.u(0.8), r.center().y),
            Vec2::splat(m.u(1.0)),
        );
        draw_icon(
            ui.painter(),
            go,
            IconId::ChevronRight,
            gear::ink(cx, 0.45),
            0.7,
            m,
        );
        let room = r.with_min_x(icon.right() + m.u(0.35)).with_max_x(go.left());
        words(ui, cx, room, t.name, t.word);
    })
}

/// A field that opens a list: sunk, its value and the sign of a list. Whether it was tapped.
pub(crate) fn pick_field(ui: &mut Ui, cx: &UiCtx, id: Id, r: Rect, value: &str) -> bool {
    let m = cx.m;
    let response = focus::interact(ui, r, id, Sense::click());
    response.widget_info(|| {
        eframe::egui::WidgetInfo::labeled(eframe::egui::WidgetType::Button, true, value)
    });
    crate::haptics::pressed(ui.ctx(), &response, crate::haptics::Kind::Button);
    gear::trough(ui.painter(), cx, r);
    let end = r.with_min_x(r.right() - m.u(1.1));
    gear::list_sign(ui.painter(), cx, end.center(), gear::ink(cx, 0.7));
    let room = r.with_max_x(end.left()).with_min_x(r.left() + m.u(0.4));
    let ink = gear::ink(cx, 0.95);
    gear::label(ui.painter(), cx, room, Align2::LEFT_CENTER, value, 9, ink);
    response.clicked()
}

/// A sliding switch drawn in `at`, which a tap anywhere in `touch` flips. Whether it was flipped.
pub(crate) fn switch(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    touch: Rect,
    at: Rect,
    name: &str,
    on: Option<bool>,
) -> bool {
    let on = on.unwrap_or(false);
    let response = focus::interact(ui, touch, id, Sense::click());
    response.widget_info(|| {
        eframe::egui::WidgetInfo::selected(eframe::egui::WidgetType::Checkbox, true, on, name)
    });
    let flipped = response.clicked();
    if flipped {
        let kind = match on {
            true => crate::haptics::Kind::Off,
            false => crate::haptics::Kind::On,
        };
        crate::haptics::play(ui.ctx(), kind);
    }
    paint_switch(ui, cx, id, at, on ^ flipped);
    flipped
}

/// The switch: a cap that slides in its slot, and a lamp in the half it leaves free.
fn paint_switch(ui: &Ui, cx: &UiCtx, id: Id, at: Rect, on: bool) {
    let m = cx.m;
    let to = if on { 1.0 } else { 0.0 };
    let key = id.with("slide");
    let was = ui.data(|d| d.get_temp::<f32>(key)).unwrap_or(to);
    let mut x = was + anim::step(ui.ctx(), 0.7) * (to - was);
    if (to - x).abs() < 0.02 {
        x = to;
    } else {
        ui.ctx().request_repaint();
    }
    ui.data_mut(|d| d.insert_temp(key, x));
    let size = vec2(m.u(1.75), m.u(0.92));
    let slot = Rect::from_center_size(pos2(at.right() - size.x / 2.0, at.center().y), size);
    let painter = ui.painter();
    gear::glass(painter, cx, slot, slot.height() / 2.0);
    let r = slot.height() / 2.0;
    let lamp = |x: f32| pos2(x, slot.center().y);
    if on {
        let at = lamp(slot.left() + r);
        let light = gear::light(cx).gamma_multiply(x);
        gear::lens(painter, cx, at, m.u(0.12), Some(light));
    } else {
        painter.circle_filled(lamp(slot.right() - r), m.u(0.1), gear::shade(cx, 0.12));
    }
    let center = pos2(
        eframe::egui::lerp(slot.left() + r..=slot.right() - r, x),
        slot.center().y,
    );
    let cap = Rect::from_center_size(center, Vec2::splat(slot.height() - m.u(0.1)));
    let top = gear::shade(cx, 0.38);
    gear::slab(painter, cap, cap.height() / 2.0, top, gear::shade(cx, 0.16));
}

/// A rail of `items` with the one that is `now` raised; returns the one tapped. Its keys are clicks, so that a finger
/// that scrolls the page over it picks nothing.
pub(crate) fn rail_of(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    r: Rect,
    items: &[(usize, &str)],
    now: usize,
) -> Option<usize> {
    let m = cx.m;
    gear::glass(ui.painter(), cx, r, m.u(0.24));
    let mut picked = None;
    for (i, key) in gear::key_rects(r, &vec![1.0; items.len()])
        .into_iter()
        .enumerate()
    {
        let (value, name) = items[i];
        let response = focus::interact(ui, key, id.with(i), Sense::click());
        response.widget_info(|| {
            let kind = eframe::egui::WidgetType::RadioButton;
            eframe::egui::WidgetInfo::selected(kind, true, value == now, name)
        });
        crate::haptics::pressed(ui.ctx(), &response, crate::haptics::Kind::Button);
        let on = value == now;
        let face = key.shrink(m.u(0.07));
        let down = response.is_pointer_button_down_on();
        gear::key_cap(ui.painter(), cx, face, on.then_some(gear::light(cx)), down);
        let ink = gear::key_ink(cx, on.then_some(gear::light(cx)), 0.68);
        let room = face.shrink2(vec2(m.u(0.08), 0.0));
        gear::label(ui.painter(), cx, room, Align2::CENTER_CENTER, name, 9, ink);
        if response.clicked() {
            picked = Some(value);
        }
    }
    picked
}

/// A fader lying in `r`, without words of its own; a double tap puts it to `reset`.
pub(crate) fn fader(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    r: Rect,
    value: &mut f32,
    reset: f32,
    color: Color32,
) -> Response {
    let c = Control {
        bipolar: false,
        gear: true,
        own_scale: true,
        value_text: false,
        menu: ParamMenu::Unbound,
        ..Control::new(id, r, "", color, reset)
    };
    // Its scale: eleven marks under the slot, the ends and the middle longer.
    let ends = r.shrink2(vec2(cx.m.u(0.26), 0.0));
    for k in (0..=10).filter(|_| gear::marked(cx)) {
        let x = eframe::egui::lerp(ends.left()..=ends.right(), k as f32 / 10.0);
        let long = if k % 5 == 0 { 0.2 } else { 0.12 };
        let y = r.center().y + cx.m.u(0.36);
        let line = eframe::egui::Stroke::new(cx.m.t() * 0.5, gear::ink(cx, 0.28));
        ui.painter().vline(x, y..=y + cx.m.u(long), line);
    }
    h_slider(ui, cx, &c, value, |_| String::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every row of the list has its place on one page, whatever the platform shows.
    #[test]
    fn no_setting_is_lost() {
        let tab = SettingsTab {
            content: Some("/x/y".into()),
            plugins: true,
            orientation: true,
            library: Some(true),
            ..Default::default()
        };
        let on_pages: Vec<&str> = (TOPICS.iter())
            .flat_map(|t| t.groups.iter().flat_map(|(_, rows)| rows.iter().copied()))
            .chain(FOOT)
            .collect();
        for row in tab.rows() {
            if !matches!(row.kind, Kind::Header) {
                let places = on_pages.iter().filter(|l| **l == row.label).count();
                assert_eq!(places, 1, "{} is on {places} pages", row.label);
            }
        }
        assert!(tab.unnamed().is_empty());
    }

    #[test]
    fn a_search_finds_a_row_by_its_name_and_by_its_topic() {
        let m = Metrics::from_pixels_per_point(1.0, crate::metrics::DEFAULT_UI_SCALE);
        let found = |query: &str| -> Vec<&'static str> {
            let mut tab = SettingsTab::default();
            tab.pages.query = query.to_owned();
            (tab.parts(&m).into_iter())
                .flat_map(|p| match p {
                    Part::Plate(rows) => rows.iter().map(|r| r.1.label).collect(),
                    _ => Vec::new(),
                })
                .collect()
        };
        assert_eq!(found("GHOST"), ["Enable ghost notes"]);
        assert!(
            found("keyboard").contains(&"Set middle C to C4"),
            "by topic"
        );
        assert!(found("zzz").is_empty());
    }

    #[test]
    fn back_leaves_the_search_then_the_page() {
        let mut tab = SettingsTab::default();
        tab.pages.query = "x".to_owned();
        tab.pages.open = Some(2);
        assert!(tab.back() && tab.pages.open.is_some());
        assert!(tab.back() && tab.pages.open.is_none());
        assert!(!tab.back(), "the start page closes the menu");
    }
}
