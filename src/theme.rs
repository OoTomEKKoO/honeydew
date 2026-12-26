//! Theme system: colour roles, options, built-in and user themes, derived colours.
//!
//! **Colour type.** [`Rgba`] keeps straight-alpha `f32` channels in `0..=1`, because every colour formula (HSL, the
//! contrast ratio, the `(int)(v*255)` JSON truncation) is defined on floats. Painting code uses `egui::Color32`;
//! convert with [`Rgba::to_color32`].
//!
//! **Defaults.** Built-in themes and user JSON themes are both parsed into a `RawTheme` (every key optional) and
//! turned into a [`Theme`] by `RawTheme::resolve`, the only place defaults are applied.

pub mod look;

pub use look::{Look, Palette, Skin, Tint};

use eframe::egui::Color32;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Fixed (not themeable) record colour, `#FF0000`.
pub const RECORD_COLOR: Rgba = Rgba::hex(0xFF0000);
/// Fixed colour of the loop in every ruler, the owner's yellow (`DESIGN.md`).
pub const LOOP_COLOR: Rgba = Rgba::hex(0xDCAE4C);
/// Fixed colour of Play's triangle.
pub const PLAY_COLOR: Rgba = Rgba::hex(0x4FBF95);
/// The record colour on the app's own metal: matte as every other colour there.
pub const RECORD_MATTE: Rgba = Rgba::hex(0xCF5450);
/// Alpha of disabled items and controls: shown in place, dimmed and inert.
pub const DISABLED_ALPHA: f32 = 0.3;
/// Fixed fully transparent colour, `#00000000`.
pub const TRANSPARENT: Rgba = Rgba {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0.0,
};

/// Straight-alpha colour with float channels in `0..=1`. In JSON it is a `RRGGBB` string (alpha is dropped).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl From<Color32> for Rgba {
    fn from(c: Color32) -> Self {
        let [r, g, b, a] = c.to_srgba_unmultiplied().map(|v| f32::from(v) / 255.0);
        Self { r, g, b, a }
    }
}

impl Rgba {
    pub const fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    /// Opaque colour from `0xRRGGBB`.
    pub const fn hex(rgb: u32) -> Self {
        Self::rgb(
            ((rgb >> 16) & 0xFF) as f32 / 255.0,
            ((rgb >> 8) & 0xFF) as f32 / 255.0,
            (rgb & 0xFF) as f32 / 255.0,
        )
    }

    /// Parses `RRGGBB`, with an optional leading `#`, in either case. Anything else (length, alpha) is `None`.
    pub fn from_hex_str(s: &str) -> Option<Self> {
        let digits = s.strip_prefix('#').unwrap_or(s);
        if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        u32::from_str_radix(digits, 16).ok().map(Self::hex)
    }

    /// Uppercase `RRGGBB`; each channel is `(int)(v*255)`, truncated as theme files store it.
    pub fn to_hex(self) -> String {
        let ch = |v: f32| (v * 255.0) as u8;
        format!("{:02X}{:02X}{:02X}", ch(self.r), ch(self.g), ch(self.b))
    }

    /// For painting with egui (channels are rounded to the nearest 1/255).
    pub fn to_color32(self) -> Color32 {
        let ch = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        Color32::from_rgba_unmultiplied(ch(self.r), ch(self.g), ch(self.b), ch(self.a))
    }
}

impl Serialize for Rgba {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_hex())
    }
}

impl<'de> Deserialize<'de> for Rgba {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Self::from_hex_str(&s)
            .ok_or_else(|| serde::de::Error::custom(format!("invalid colour {s:?}")))
    }
}

/// The 11 colour roles of a theme.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemeColors {
    pub background: Rgba,
    pub control_fill: Rgba,
    pub module_fill: Rgba,
    pub menu_fill: Rgba,
    pub text: Rgba,
    /// Text and icons on an `accent` fill.
    pub text_on_accent: Rgba,
    pub accent: Rgba,
    pub white_key: Rgba,
    pub black_key: Rgba,
    pub white_key_disabled: Rgba,
    pub black_key_disabled: Rgba,
}

impl ThemeColors {
    /// A dark theme: `background`'s brightest channel is no brighter than `text`'s. Paper is the one light built-in
    /// theme.
    pub fn is_dark(&self) -> bool {
        let max = |c: Rgba| c.r.max(c.g).max(c.b);
        max(self.background) <= max(self.text)
    }

    /// Default candidates for [`Self::best_contrasting`]: background, controlFill, moduleFill, menuFill, text.
    pub fn contrast_candidates(&self) -> [Rgba; 5] {
        [
            self.background,
            self.control_fill,
            self.module_fill,
            self.menu_fill,
            self.text,
        ]
    }

    /// The candidate with the largest lightness contrast ratio against `color`; ties keep the earlier candidate.
    /// An empty list gives `background`.
    pub fn best_contrasting(&self, color: Rgba, candidates: &[Rgba]) -> Rgba {
        let lightness = |c: Rgba| (c.r.max(c.g).max(c.b) + c.r.min(c.g).min(c.b)) / 2.0 + 0.01;
        let ratio = |c: Rgba| {
            let (l1, l2) = (lightness(color), lightness(c));
            l1.max(l2) / l1.min(l2)
        };
        let mut best: Option<(Rgba, f32)> = None;
        for &c in candidates {
            let r = ratio(c);
            if best.is_none_or(|(_, best_ratio)| r > best_ratio) {
                best = Some((c, r));
            }
        }
        best.map_or(self.background, |(c, _)| c)
    }
}

/// The least `playlistTrackNoteBrightness` a theme loads with: the muted-clip tint divides by it on a theme with a
/// dark text colour, so 0 (or less) would blow up.
pub const MIN_NOTE_BRIGHTNESS: f32 = 0.01;

/// The 4 float options of a theme.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemeOptions {
    pub accent_saturation: f32,
    pub accent_lightness: f32,
    pub playlist_track_note_brightness: f32,
    pub playlist_track_background_transparency: f32,
    /// Honeydew's own: knobs draw as a thin value arc round a dark body with a pointer (the Pigments look) instead of the
    /// classic ring. A theme file that leaves it out has the classic knobs.
    pub knob_arc: bool,
    /// Honeydew's own: the keyboard is drawn as if it lay under the bar above it: a soft shadow falls from the top edge
    /// of the key panel, and each key has a faint vertical shade. Off: flat keys, as the original.
    pub key_shadow: bool,
    /// Honeydew's own: the popup menus are drawn roomy: rounded corners, taller rows and larger labels, rounded bands for the
    /// current and the touched item. Off: the original's compact square menus.
    pub roomy_menus: bool,
}

/// A fully resolved theme.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Theme {
    pub id: u32,
    pub name: String,
    pub colors: ThemeColors,
    pub options: ThemeOptions,
    /// What a solid theme is made of ([`Look`]): the rest is worked out from it. A classic theme has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub look: Option<Look>,
    /// Its colours, and the theme of the head and the transport where they have a tone of their own.
    #[serde(skip)]
    pub skin: Option<Skin>,
    #[serde(skip)]
    pub(crate) bars: Option<Box<Theme>>,
}

impl Theme {
    /// The solid theme made of `look`.
    pub fn solid(id: u32, name: &str, look: Look) -> Self {
        let of = |skin: Skin| Theme {
            id,
            name: name.to_owned(),
            colors: look.colors(&skin),
            options: ThemeOptions {
                accent_saturation: 0.85,
                accent_lightness: 0.55,
                playlist_track_note_brightness: 1.0,
                playlist_track_background_transparency: look.clip_body(),
                knob_arc: true,
                key_shadow: true,
                roomy_menus: true,
            },
            look: Some(look.clone()),
            skin: Some(skin),
            bars: None,
        };
        let (skin, bars) = (look.skin(), look.bars_skin());
        Theme {
            bars: (bars != skin).then(|| Box::new(of(bars))),
            ..of(skin)
        }
    }

    /// The theme the head and the transport are drawn in.
    pub fn bars(&self) -> &Theme {
        self.bars.as_deref().unwrap_or(self)
    }

    /// The palette everything coloured is drawn in.
    pub fn palette(&self) -> Palette {
        self.look.as_ref().map_or(Palette::Matt, |l| l.palette)
    }

    /// One of the app's sixteen colours in this theme.
    pub fn tint(&self, tint: Tint) -> Rgba {
        self.palette().of(tint.base())
    }

    /// The light of what is on and of what is chosen.
    pub fn glow(&self) -> Rgba {
        self.look.as_ref().map_or(PLAY_COLOR, Look::accent)
    }

    /// How strong the lines of a grid are, 1 as ever.
    pub fn grid(&self) -> f32 {
        match self.skin.map(|s| s.grid) {
            Some(look::Grid::Quiet) => 0.5,
            Some(look::Grid::Clear) => 1.8,
            _ => 1.0,
        }
    }

    /// The colour of Play's triangle.
    pub fn play(&self) -> Rgba {
        match self.look.as_ref().map(|l| l.play) {
            Some(look::Play::Accent) => self.glow(),
            Some(look::Play::White) => self.colors.text,
            _ => self.palette().of(PLAY_COLOR),
        }
    }

    /// Theme file contents.
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("a theme always serializes")
    }

    /// Parses a theme file; missing colours and options fall back to the defaults.
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str::<RawTheme>(json).map(RawTheme::resolve)
    }
}

/// Theme as authored (built-in table or JSON file): every key may be missing.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct RawColors {
    background: Option<Rgba>,
    control_fill: Option<Rgba>,
    module_fill: Option<Rgba>,
    menu_fill: Option<Rgba>,
    text: Option<Rgba>,
    text_on_accent: Option<Rgba>,
    accent: Option<Rgba>,
    white_key: Option<Rgba>,
    black_key: Option<Rgba>,
    white_key_disabled: Option<Rgba>,
    black_key_disabled: Option<Rgba>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct RawOptions {
    accent_saturation: Option<f32>,
    accent_lightness: Option<f32>,
    playlist_track_note_brightness: Option<f32>,
    playlist_track_background_transparency: Option<f32>,
    knob_arc: Option<bool>,
    key_shadow: Option<bool>,
    roomy_menus: Option<bool>,
}

/// A file may leave out anything: the id and name too (an imported file is named after itself, [`import`]).
#[derive(Clone, Debug, Deserialize)]
struct RawTheme {
    #[serde(default)]
    id: u32,
    #[serde(default)]
    name: String,
    colors: Option<RawColors>,
    options: Option<RawOptions>,
    look: Option<Look>,
}

impl RawTheme {
    /// Applies the defaults table.
    fn resolve(self) -> Theme {
        if let Some(look) = self.look {
            return Theme::solid(self.id, &self.name, look);
        }
        let (c, o) = (
            self.colors.unwrap_or_default(),
            self.options.unwrap_or_default(),
        );
        let text = c.text.unwrap_or(Rgba::hex(0xC7CEDA));
        Theme {
            id: self.id,
            name: self.name,
            colors: ThemeColors {
                background: c.background.unwrap_or(Rgba::hex(0x21272B)),
                control_fill: c.control_fill.unwrap_or(Rgba::hex(0x31373B)),
                module_fill: c.module_fill.unwrap_or(Rgba::hex(0x394046)),
                menu_fill: c.menu_fill.unwrap_or(Rgba::hex(0x434C51)),
                text,
                // A fixed default, not the theme's background: no built-in theme sets it.
                text_on_accent: c.text_on_accent.unwrap_or(Rgba::hex(0x21272B)),
                accent: c.accent.unwrap_or(text),
                white_key: c.white_key.unwrap_or(Rgba::hex(0xC7CEDA)),
                black_key: c.black_key.unwrap_or(Rgba::hex(0x21272B)),
                white_key_disabled: c.white_key_disabled.unwrap_or(Rgba::hex(0x9FA6B0)),
                black_key_disabled: c.black_key_disabled.unwrap_or(Rgba::hex(0x717981)),
            },
            options: ThemeOptions {
                accent_saturation: o.accent_saturation.unwrap_or(0.9),
                accent_lightness: o.accent_lightness.unwrap_or(0.63),
                playlist_track_note_brightness: o
                    .playlist_track_note_brightness
                    .unwrap_or(0.65)
                    .max(MIN_NOTE_BRIGHTNESS),
                playlist_track_background_transparency: o
                    .playlist_track_background_transparency
                    .unwrap_or(1.0),
                knob_arc: o.knob_arc.unwrap_or(false),
                key_shadow: o.key_shadow.unwrap_or(false),
                roomy_menus: o.roomy_menus.unwrap_or(false),
            },
            look: None,
            skin: None,
            bars: None,
        }
    }
}

/// The built-in themes: the classic ones, then the solid ones of the housing ([`look::finished`]).
pub fn builtin_themes() -> Vec<Theme> {
    // [background, controlFill, moduleFill, menuFill, text, accent]
    type Main = [u32; 6];
    // [whiteKey, blackKey, whiteKeyDisabled, blackKeyDisabled]
    type Keys = [u32; 4];
    // [accentSaturation, accentLightness, playlistTrackNoteBrightness, playlistTrackBackgroundTransparency]
    type Options = [f32; 4];

    let row = |id: u32, name: &str, main: Main, keys: Option<Keys>, options: Option<Options>| {
        let c = |hex: u32| Some(Rgba::hex(hex));
        let key = |i: usize| keys.and_then(|k| c(k[i]));
        let opt = |i: usize| options.map(|o| o[i]);
        RawTheme {
            id,
            name: name.to_owned(),
            colors: Some(RawColors {
                background: c(main[0]),
                control_fill: c(main[1]),
                module_fill: c(main[2]),
                menu_fill: c(main[3]),
                text: c(main[4]),
                text_on_accent: None,
                accent: c(main[5]),
                white_key: key(0),
                black_key: key(1),
                white_key_disabled: key(2),
                black_key_disabled: key(3),
            }),
            options: Some(RawOptions {
                accent_saturation: opt(0),
                accent_lightness: opt(1),
                playlist_track_note_brightness: opt(2),
                playlist_track_background_transparency: opt(3),
                knob_arc: None,
                key_shadow: None,
                roomy_menus: None,
            }),
            look: None,
        }
    };
    const ACCENT: u32 = 0xFB8B3F;
    let clay_keys = Some([0xC5CAD7, 0x211D20, 0x9A98A4, 0x807981]);
    let clay_options = Some([0.90, 0.63, 1.00, 0.153]);

    [
        row(
            0,
            "Classic Gray",
            [0x21272B, 0x31373B, 0x394046, 0x434C51, 0xC7CEDA, ACCENT],
            None,
            None,
        ),
        row(
            1,
            "Deep Purple",
            [0x0C0C16, 0x17182D, 0x1D2033, 0x23283C, 0xFFFFFF, ACCENT],
            Some([0xFFFFFF, 0x000000, 0xBFBFBF, 0x404040]),
            Some([0.80, 0.55, 0.90, 0.15]),
        ),
        // Theme 2 has a neutral name of our own.
        row(
            2,
            "Slate",
            [0x1D2930, 0x233038, 0x34444E, 0x43525B, 0xD3D8DC, ACCENT],
            None,
            None,
        ),
        row(
            3,
            "Paper",
            [0x838383, 0xD4D4D4, 0xECEBE9, 0xF5F5F4, 0x584C46, ACCENT],
            Some([0xFFFFFF, 0x76665D, 0xE0E0E0, 0xCFC8C3]),
            Some([0.7961, 0.347, 0.60, 0.7453]),
        ),
        row(
            4,
            "Clay",
            [0x1C1B1C, 0x2B292B, 0x3D3637, 0x3D3637, 0xACA6A6, ACCENT],
            clay_keys,
            clay_options,
        ),
        row(
            5,
            "Ground",
            [0x131112, 0x1B191B, 0x262223, 0x262223, 0xACA6A6, ACCENT],
            clay_keys,
            clay_options,
        ),
        row(
            6,
            "Mint",
            [0x101413, 0x1A211F, 0x1D2727, 0x1D2727, 0xABDDD2, ACCENT],
            Some([0xD5E8DF, 0x192020, 0xADC2B8, 0x829998]),
            Some([0.90, 0.63, 1.00, 0.2007]),
        ),
        row(
            7,
            "High Contrast A",
            [0x090911, 0x17182D, 0x1D2033, 0x303753, 0xFFE577, ACCENT],
            Some([0xFFFFFF, 0x000000, 0xB6B6B6, 0x959595]),
            Some([1.00, 0.7852, 0.90, 0.15]),
        ),
        row(
            8,
            "High Contrast B",
            [0x111111, 0x222222, 0x1E1E1E, 0x5E5E5E, 0xFFFFFF, ACCENT],
            Some([0xFFFFFF, 0x000000, 0xCCCCCC, 0x7C7C7C]),
            Some([1.00, 0.6439, 1.00, 0.1303]),
        ),
        // Theme 9, Honeydew's own: dark graphite panels with our usual accent, an inverted keyboard (dark long keys, light short ones) under a top shadow, and arc
        // knobs, after the look of modern wavetable synths. Colours and drawing style only, the layout is the app's.
        row(
            CLASSIC_GRAPHITE,
            "Graphite Classic",
            [0x17181B, 0x202226, 0x292C31, 0x33373D, 0xC9CDD3, ACCENT],
            // An inverted keyboard: the long keys dark, the short ones light.
            Some([0x1B1D21, 0xD2D6DB, 0x131518, 0x8E9298]),
            Some([0.85, 0.55, 1.00, 0.20]),
        ),
        // Themes 11 to 13 are far apart on purpose: a deep navy
        // console look with a cyan accent, a forest-green rack look with a lime accent, and `Dark`, nearly black for
        // OLED screens with grey panels that still tell the grid and the modules apart. The first two take a mood
        // from well-known studio programs (a blue-grey mixing desk, a green-tinted
        // utilitarian one); names, numbers and colours are our own. Colours only, the layout is the app's.
        row(
            11,
            "Console Blue",
            [0x0D1626, 0x16243D, 0x1E3254, 0x2A426B, 0xD8E6FF, 0x2EC4F5],
            Some([0xEAF2FF, 0x13203A, 0x9FB2D4, 0x5B6F94]),
            Some([0.90, 0.58, 0.95, 0.20]),
        ),
        row(
            12,
            "Rack Green",
            [0x0F1B14, 0x1A2D21, 0x24402F, 0x2F5240, 0xD3F0DC, 0xA4E22B],
            Some([0xE2F2E5, 0x13241A, 0xA2BDA9, 0x6C8574]),
            Some([0.85, 0.56, 1.00, 0.22]),
        ),
        row(
            13,
            "Dark",
            [0x000000, 0x0B0B0B, 0x151515, 0x1F1F1F, 0xCFCFCF, ACCENT],
            Some([0xDADADA, 0x050505, 0x7E7E7E, 0x303030]),
            Some([0.90, 0.60, 1.00, 0.30]),
        ),
    ]
    .into_iter()
    .map(RawTheme::resolve)
    .map(|mut theme| {
        // The look options of the Graphite theme: arc knobs, shaded keys and roomy menus. (The app draws arc knobs in every theme unless `Legacy knobs` is on: `Settings::theme`.)
        theme.options.knob_arc = theme.id == CLASSIC_GRAPHITE;
        theme.options.key_shadow = theme.id == CLASSIC_GRAPHITE;
        theme.options.roomy_menus = theme.id == CLASSIC_GRAPHITE;
        theme
    })
    .chain(
        look::finished()
            .into_iter()
            .map(|(id, name, _, look)| Theme::solid(id, name, look)),
    )
    .collect()
}

/// The id of the flat Graphite there was before the solid one took its place.
const CLASSIC_GRAPHITE: u32 = 14;

/// The user folder's folder of theme files, each `<name>.json` in the theme JSON: the theme creator's `Save` writes
/// there, and the `Theme:` list shows them after the built-ins.
pub const THEMES_FOLDER: &str = "My Themes";
/// The id a user theme is saved with, the first after the built-ins.
pub const USER_THEME_ID: u32 = 9;

/// The theme in the file `bytes` (`Load themes`, `Import`): what it leaves out falls back to the defaults, and a file
/// without a name takes `stem`, its own. Not JSON, a colour that is no `RRGGBB`, or no colours or options at all, is
/// an error that says so.
pub fn import(stem: &str, bytes: &[u8]) -> Result<Theme, String> {
    let raw: RawTheme = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if raw.colors.is_none() && raw.options.is_none() && raw.look.is_none() {
        return Err("The file has no theme colours.".into());
    }
    let mut theme = raw.resolve();
    if theme.name.trim().is_empty() {
        stem.clone_into(&mut theme.name);
    }
    Ok(theme)
}

/// Theme by ID; an unknown ID gives theme 0 (Classic Gray).
pub fn theme_by_id(id: u32) -> Theme {
    let mut themes = builtin_themes();
    let index = themes.iter().position(|t| t.id == id).unwrap_or(0);
    themes.swap_remove(index)
}

/// Standard HSL to RGB with `h` in `[0,1)`, using rounded constants; outputs clamped to `[0,1]`.
pub fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (f32, f32, f32) {
    if s == 0.0 {
        return (l, l, l);
    }
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let channel = |mut t: f32| {
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        let v = if t < 0.16667 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 0.66667 {
            p + (q - p) * (0.66667 - t) * 6.0
        } else {
            p
        };
        v.clamp(0.0, 1.0)
    };
    (channel(h + 0.33333), channel(h), channel(h - 0.33333))
}

/// The tone of a channel colour (Tag 4), kept in its hue value so that the file format stays as it is: `Vivid` is the theme's
/// own saturation and lightness, `Pastel` a soft light one, `Earth` a fixed set of eight muted earth tones (terracotta, ochre, olive,
/// petrol, sand, ...) that share nothing with the other two: the dark `Deep` tone was too close to Vivid (feedback on package 8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Vivid,
    Pastel,
    Earth,
}

impl Tone {
    pub const ALL: [Tone; 3] = [Tone::Vivid, Tone::Pastel, Tone::Earth];

    /// What the tone adds to a hue value in `[0,1]`: 0, 2 or 4 (the bands `[0,1]`, `[2,3]` and `[4,5]`).
    pub fn offset(self) -> f32 {
        match self {
            Tone::Vivid => 0.0,
            Tone::Pastel => 2.0,
            Tone::Earth => 4.0,
        }
    }

    /// The tone's name in the colour menu.
    pub fn label(self) -> &'static str {
        match self {
            Tone::Vivid => "Vivid",
            Tone::Pastel => "Pastel",
            Tone::Earth => "Earth",
        }
    }
}

/// A channel's stored hue value `h` as its tone and its hue in `[0,1]`: values up to 2 are `Vivid` (an out-of-range hue
/// clamps to the ends, as it always did), `[2,4)` `Pastel`, from 4 `Earth`.
pub fn split_hue(h: f32) -> (Tone, f32) {
    let h = if h.is_finite() {
        h.clamp(0.0, 5.0)
    } else {
        0.0
    };
    let (tone, base) = if h >= 4.0 {
        (Tone::Earth, h - 4.0)
    } else if h >= 2.0 {
        (Tone::Pastel, h - 2.0)
    } else {
        (Tone::Vivid, h)
    };
    (tone, base.clamp(0.0, 1.0))
}

/// The `Earth` tone's eight colours as sRGB shares, one per swatch of the palette (swatch `k` is hue value `4 + k/7`).
const EARTH: [[f32; 3]; 8] = [
    [0.78, 0.39, 0.24], // terracotta
    [0.85, 0.64, 0.25], // ochre
    [0.54, 0.60, 0.23], // olive
    [0.31, 0.60, 0.55], // sage teal
    [0.18, 0.44, 0.50], // petrol
    [0.80, 0.72, 0.57], // sand
    [0.66, 0.29, 0.20], // rust
    [0.48, 0.36, 0.35], // clay brown
];

/// The app's sixteen matte colours (`DESIGN.md`) as hue values: a row for each of two tones, which share no colour. The
/// first row goes the way round the circle the hue value always had.
const MATTE: [[Tint; 8]; 2] = [
    [
        Tint::Rose,
        Tint::Red,
        Tint::Coral,
        Tint::Orange,
        Tint::Ochre,
        Tint::Olive,
        Tint::Green,
        Tint::Sky,
    ],
    [
        Tint::Magenta,
        Tint::Violet,
        Tint::Indigo,
        Tint::Blue,
        Tint::Teal,
        Tint::Grass,
        Tint::Sand,
        Tint::Steel,
    ],
];

/// The matte colours nearest to the eight of the `Earth` tone, which older songs may have.
const EARTH_TINTS: [Tint; 8] = [
    Tint::Coral,
    Tint::Ochre,
    Tint::Olive,
    Tint::Teal,
    Tint::Teal,
    Tint::Sand,
    Tint::Red,
    Tint::Sand,
];

impl Tint {
    /// The one a stored hue value is drawn in: the nearest, whatever older songs and other programs wrote.
    pub fn of_hue(h: f32) -> Self {
        let (tone, base) = split_hue(h);
        let k = (base * 7.0).round() as usize % 8;
        match tone {
            Tone::Vivid => MATTE[0][k],
            Tone::Pastel => MATTE[1][k],
            Tone::Earth => EARTH_TINTS[k],
        }
    }

    /// The hue value that stands for it.
    pub fn hue(self) -> f32 {
        let place = |row: &[Tint; 8]| row.iter().position(|t| *t == self);
        let (tone, k) = match (place(&MATTE[0]), place(&MATTE[1])) {
            (Some(k), _) => (Tone::Vivid, k),
            (None, k) => (Tone::Pastel, k.unwrap_or(0)),
        };
        tone.offset() + k as f32 / 7.0
    }
}

/// The matte colour number `i`, round and round: for a row of things that have none of their own.
pub fn matte_swatch(i: usize) -> Tint {
    // Neighbours far apart on the circle.
    const ORDER: [Tint; 8] = [
        Tint::Red,
        Tint::Sky,
        Tint::Green,
        Tint::Orange,
        Tint::Violet,
        Tint::Teal,
        Tint::Rose,
        Tint::Grass,
    ];
    ORDER[i % ORDER.len()]
}

/// Colour of a channel with stored hue value `h` ([`split_hue`]: its tone and its hue in `[0,1]`) under `theme`.
pub fn channel_color(h: f32, theme: &Theme) -> Rgba {
    let (tone, base) = split_hue(h);
    // The classic colours are left to the tests of the original's look.
    if !cfg!(test) || theme.options.roomy_menus {
        return theme.tint(Tint::of_hue(h));
    }
    if tone == Tone::Earth {
        let [r, g, b] = EARTH[(base * 7.0).round() as usize % EARTH.len()];
        return Rgba::rgb(r, g, b);
    }
    let hue = (0.83 + 0.73 * base).rem_euclid(1.0);
    let (saturation, lightness) = match tone {
        Tone::Vivid => (
            theme.options.accent_saturation,
            theme.options.accent_lightness,
        ),
        Tone::Pastel => (0.65, 0.80),
        Tone::Earth => unreachable!("returned above"),
    };
    let (r, g, b) = hsl_to_rgb(hue, saturation, lightness);
    Rgba::rgb(r, g, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f32, b: f32, tol: f32) -> bool {
        (a - b).abs() <= tol
    }

    fn assert_color_near(c: Rgba, hex: u32, tol: f32) {
        let want = Rgba::hex(hex);
        assert!(
            near(c.r, want.r, tol) && near(c.g, want.g, tol) && near(c.b, want.b, tol),
            "{} is not within {tol} of {hex:06X}",
            c.to_hex()
        );
    }

    #[test]
    fn classic_gray_resolves_with_defaults() {
        let c = theme_by_id(0).colors;
        assert_eq!(c.background.to_hex(), "21272B");
        assert_eq!(c.text.to_hex(), "C7CEDA");
        assert_eq!(c.accent.to_hex(), "FB8B3F");
        assert_eq!(c.white_key.to_hex(), "C7CEDA");
        assert_eq!(c.black_key_disabled.to_hex(), "717981");
    }

    #[test]
    fn paper_options() {
        let o = theme_by_id(3).options;
        assert!(near(o.accent_saturation, 0.7961, 1e-4));
        assert!(near(o.playlist_track_background_transparency, 0.7453, 1e-4));
    }

    /// Graphite and the solid themes are the built-in ones with the look options (arc knobs, shaded keys, roomy menus); a theme file that leaves
    /// them out has none, and a file can switch each on.
    #[test]
    fn only_graphite_has_the_look_options_and_a_file_can_set_them() {
        for theme in builtin_themes() {
            let o = &theme.options;
            let on = (o.knob_arc, o.key_shadow, o.roomy_menus);
            let has = theme.skin.is_some() || theme.id == CLASSIC_GRAPHITE;
            assert_eq!(on, (has, has, has), "{}", theme.name);
        }
        let plain =
            Theme::from_json(r#"{"name": "x", "colors": {"background": "101010"}}"#).unwrap();
        assert!(!plain.options.knob_arc && !plain.options.key_shadow && !plain.options.roomy_menus);
        let set =
            Theme::from_json(r#"{"options": {"knobArc": true, "roomyMenus": true}}"#).unwrap();
        assert!(set.options.knob_arc && set.options.roomy_menus && !set.options.key_shadow);
        // And it survives a save and a load.
        let back = Theme::from_json(&set.to_json()).unwrap();
        assert_eq!(back.options, set.options);
    }

    #[test]
    fn builtins_have_an_id_each_and_unknown_id_is_classic_gray() {
        let themes = builtin_themes();
        let mut ids: Vec<u32> = themes.iter().map(|t| t.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), themes.len());
        // What a song's settings kept stands for the same theme as ever.
        assert!(
            themes
                .iter()
                .take(9)
                .enumerate()
                .all(|(i, t)| t.id == i as u32)
        );
        assert_eq!(theme_by_id(9).name, "Graphite");
        assert_eq!(theme_by_id(10).name, "Session Gray");
        assert_eq!(theme_by_id(999).id, 0);
        assert_eq!(themes[7].name, "High Contrast A");
        assert_eq!(theme_by_id(CLASSIC_GRAPHITE).name, "Graphite Classic");
        assert_eq!(theme_by_id(u32::MAX).name, "Classic Gray");
        // A theme that sets its own keys and options: Deep Purple.
        let deep = &themes[1];
        assert_eq!(deep.colors.black_key.to_hex(), "000000");
        assert_eq!(deep.colors.white_key_disabled.to_hex(), "BFBFBF");
        assert!(near(deep.options.accent_lightness, 0.55, 1e-6));
        assert!(near(
            deep.options.playlist_track_note_brightness,
            0.90,
            1e-6
        ));
    }

    #[test]
    fn missing_keys_resolve_to_the_defaults_table() {
        let t = Theme::from_json(r#"{"id": 9, "name": "x"}"#).unwrap();
        let hex: Vec<String> = [
            t.colors.background,
            t.colors.control_fill,
            t.colors.module_fill,
            t.colors.menu_fill,
            t.colors.text,
            t.colors.accent,
            t.colors.white_key,
            t.colors.black_key,
            t.colors.white_key_disabled,
            t.colors.black_key_disabled,
        ]
        .map(Rgba::to_hex)
        .into();
        assert_eq!(
            hex.join(" "),
            "21272B 31373B 394046 434C51 C7CEDA C7CEDA C7CEDA 21272B 9FA6B0 717981"
        );
        let o = t.options;
        assert_eq!(
            [
                o.accent_saturation,
                o.accent_lightness,
                o.playlist_track_note_brightness,
                o.playlist_track_background_transparency
            ],
            [0.9, 0.63, 0.65, 1.0]
        );
    }

    #[test]
    fn the_note_brightness_never_loads_as_zero() {
        // The muted-clip tint divides by it on a theme with a dark text colour.
        let load = |v: &str| {
            let json = format!(
                r#"{{"id": 9, "name": "x", "options": {{"playlistTrackNoteBrightness": {v}}}}}"#
            );
            Theme::from_json(&json)
                .unwrap()
                .options
                .playlist_track_note_brightness
        };
        assert_eq!(load("0"), MIN_NOTE_BRIGHTNESS);
        assert_eq!(load("-0.5"), MIN_NOTE_BRIGHTNESS);
        assert!(load("0") > 0.0);
        assert_eq!(load("0.4"), 0.4);
    }

    #[test]
    fn a_partial_theme_file_imports_over_the_defaults() {
        // No id and no name, one colour (`#` and lower case tolerated) and one option.
        let json = br##"{"colors": {"accent": "#00ff80"}, "options": {"accentLightness": 0.4}}"##;
        let t = import("Sunset", json).unwrap();
        assert_eq!(t.name, "Sunset");
        assert_eq!(t.colors.accent.to_hex(), "00FF80");
        assert_eq!(t.colors.background.to_hex(), "21272B");
        assert_eq!(t.colors.black_key.to_hex(), "21272B");
        assert_eq!(t.options.accent_lightness, 0.4);
        assert_eq!(t.options.accent_saturation, 0.9);
        let named = import("x", br#"{"name": "Dusk", "colors": {}}"#).unwrap();
        assert_eq!(named.name, "Dusk");
        // Not JSON, a colour that is no hex, and a file with nothing of a theme in it.
        for bad in [
            &b"not json"[..],
            br#"{"colors": {"accent": "orange"}}"#,
            br#"{"id": 9, "name": "x"}"#,
        ] {
            assert!(
                import("x", bad).is_err(),
                "{}",
                String::from_utf8_lossy(bad)
            );
        }
    }

    #[test]
    fn accent_defaults_to_the_themes_own_text() {
        let t =
            Theme::from_json(r#"{"id": 9, "name": "x", "colors": {"text": "112233"}}"#).unwrap();
        assert_eq!(t.colors.accent.to_hex(), "112233");
        assert_eq!(t.colors.background.to_hex(), "21272B");
    }

    #[test]
    fn hsl_to_rgb_primaries_and_gray() {
        let (r, g, b) = hsl_to_rgb(0.0, 1.0, 0.5);
        assert!(near(r, 1.0, 1e-3) && near(g, 0.0, 1e-3) && near(b, 0.0, 1e-3));
        for h in [0.0, 0.3, 0.77] {
            assert_eq!(hsl_to_rgb(h, 0.0, 0.4), (0.4, 0.4, 0.4));
        }
    }

    #[test]
    fn channel_color_cyan() {
        let c = channel_color(0.9178, &theme_by_id(0));
        assert_color_near(c, 0x4CF5F5, 3.0 / 255.0);
        assert_eq!(c.a, 1.0);
        // h is clamped inside the vivid band: 1.5 behaves like 1.0.
        assert_eq!(
            channel_color(1.5, &theme_by_id(0)),
            channel_color(1.0, &theme_by_id(0))
        );
    }

    #[test]
    fn a_hue_value_carries_its_tone_and_the_tones_differ() {
        for tone in Tone::ALL {
            for base in [0.0, 0.25, 1.0] {
                assert_eq!(
                    split_hue(tone.offset() + base),
                    (tone, base),
                    "{tone:?} {base}"
                );
            }
        }
        let theme = theme_by_id(0);
        let colours: Vec<Rgba> = Tone::ALL
            .iter()
            .map(|t| channel_color(t.offset() + 0.5, &theme))
            .collect();
        assert!(colours[0] != colours[1] && colours[1] != colours[2] && colours[0] != colours[2]);
        // Pastel is lighter than vivid, and deep darker than it.
        let light = |c: Rgba| c.r.max(c.g).max(c.b) + c.r.min(c.g).min(c.b);
        assert!(light(colours[1]) > light(colours[0]));
        assert!(light(colours[2]) < light(colours[0]));
        // Not a number or a huge value never leaves the bands.
        assert_eq!(split_hue(f32::NAN), (Tone::Vivid, 0.0));
        assert_eq!(split_hue(99.0), (Tone::Earth, 1.0));
    }

    #[test]
    fn best_contrasting_picks_the_highest_ratio() {
        let c = theme_by_id(0).colors;
        let list = c.contrast_candidates();
        assert_eq!(c.best_contrasting(Rgba::hex(0xF8F8F8), &list), c.background);
        assert_eq!(c.best_contrasting(Rgba::hex(0x101010), &list), c.text);
        assert_eq!(c.best_contrasting(Rgba::hex(0xF8F8F8), &[]), c.background);
        // Equal lightness ties: the earlier candidate wins, whatever the order.
        let (a, b) = (Rgba::rgb(0.25, 0.25, 0.25), Rgba::rgb(0.5, 0.0, 0.0));
        assert_eq!(c.best_contrasting(Rgba::hex(0xFFFFFF), &[a, b]), a);
        assert_eq!(c.best_contrasting(Rgba::hex(0xFFFFFF), &[b, a]), b);
    }

    /// All 11 colour roles, in struct order.
    fn all_colors(c: &ThemeColors) -> [Rgba; 11] {
        [
            c.background,
            c.control_fill,
            c.module_fill,
            c.menu_fill,
            c.text,
            c.text_on_accent,
            c.accent,
            c.white_key,
            c.black_key,
            c.white_key_disabled,
            c.black_key_disabled,
        ]
    }

    /// All 4 options, in struct order.
    fn all_options(o: &ThemeOptions) -> [f32; 4] {
        [
            o.accent_saturation,
            o.accent_lightness,
            o.playlist_track_note_brightness,
            o.playlist_track_background_transparency,
        ]
    }

    #[test]
    fn json_round_trip_and_hex_forms() {
        for t in builtin_themes() {
            let back = Theme::from_json(&t.to_json()).unwrap();
            assert_eq!((back.id, &back.name), (t.id, &t.name));
            let colors = all_colors(&t.colors)
                .into_iter()
                .zip(all_colors(&back.colors));
            for (i, (x, y)) in colors.enumerate() {
                let tol = 1.0 / 255.0;
                assert!(
                    near(x.r, y.r, tol) && near(x.g, y.g, tol) && near(x.b, y.b, tol),
                    "theme {} colour #{i}: {} became {}",
                    t.id,
                    x.to_hex(),
                    y.to_hex()
                );
            }
            let options = all_options(&t.options)
                .into_iter()
                .zip(all_options(&back.options));
            for (i, (x, y)) in options.enumerate() {
                assert!(
                    near(x, y, 1e-6),
                    "theme {} option #{i}: {x} became {y}",
                    t.id
                );
            }
        }
        // Wire key names; a renamed key would round-trip but not interoperate.
        let paper = theme_by_id(3).to_json();
        for key in [
            "whiteKeyDisabled",
            "textOnAccent",
            "playlistTrackBackgroundTransparency",
        ] {
            assert!(
                paper.contains(&format!("\"{key}\"")),
                "missing key {key} in {paper}"
            );
        }
        for s in ["21272b", "#21272B", "#21272b"] {
            assert_eq!(Rgba::from_hex_str(s), Some(Rgba::hex(0x21272B)), "{s}");
        }
        for s in ["", "#", "21272", "21272BFF", "+12345", "gggggg"] {
            assert_eq!(Rgba::from_hex_str(s), None, "{s}");
        }
    }

    #[test]
    fn hex_output_truncates_and_is_exact_for_n_over_255() {
        assert_eq!(Rgba::rgb(0.999, 0.5, 0.0).to_hex(), "FE7F00");
        for n in 0..=255u32 {
            assert_eq!(
                Rgba::hex(n * 0x01_01_01).to_hex(),
                format!("{n:02X}{n:02X}{n:02X}")
            );
        }
    }

    #[test]
    fn color32_conversion_and_fixed_globals() {
        assert_eq!(
            Rgba::hex(0x21272B).to_color32(),
            Color32::from_rgb(0x21, 0x27, 0x2B)
        );
        assert_eq!(RECORD_COLOR.to_color32(), Color32::from_rgb(255, 0, 0));
        assert_eq!(TRANSPARENT.to_color32(), Color32::TRANSPARENT);
    }

    /// WCAG relative luminance of an sRGB colour.
    fn luminance(c: Color32) -> f32 {
        let lin = |v: u8| {
            let v = f32::from(v) / 255.0;
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
    }

    fn contrast(a: Color32, b: Color32) -> f32 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn the_accents_are_distinct_and_stand_out_on_the_default_theme_panels() {
        let colors = theme_by_id(0).colors;
        let panels = [
            colors.module_fill.to_color32(),
            colors.control_fill.to_color32(),
            colors.background.to_color32(),
        ];
        for (i, a) in Accent::ALL.into_iter().enumerate() {
            for panel in panels {
                let ratio = contrast(a.color(&colors), panel);
                assert!(ratio >= 3.0, "{a:?} on a panel: {ratio}");
            }
            for b in Accent::ALL.into_iter().skip(i + 1) {
                assert!(a.color(&colors) != b.color(&colors), "{a:?} and {b:?}");
            }
        }
    }
}

/// The accent of a part of a module: the colour of what lives there (a curve, a knob's value arc, a title), against the
/// neutral dark panels. One role per job, the same in every module, so that a filter is the same colour wherever it is
/// (the way Bitwig colours its devices): the oscillator warm yellow, the oscillator mod orange, the filter cyan, the level
/// (amp) envelope blue, the other envelopes green, the LFO violet, the effects magenta.
///
/// The colours are fixed for now. [`Accent::color`] takes the theme's colours so that a later version can derive them from
/// the theme (rotate the hues towards the theme's own, keep their lightness and saturation) without a caller changing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accent {
    Osc,
    Mod,
    Filter,
    Level,
    Envelope,
    Lfo,
    Fx,
}

impl Accent {
    /// Every role, in the order of the signal.
    pub const ALL: [Self; 7] = [
        Self::Level,
        Self::Osc,
        Self::Mod,
        Self::Filter,
        Self::Envelope,
        Self::Lfo,
        Self::Fx,
    ];

    /// The role's colour on `colors`' panels.
    pub fn color(self, _colors: &ThemeColors) -> Color32 {
        let hue = crate::ui::widgets::gear::hue(match self {
            Self::Osc => Tint::Ochre,
            Self::Mod => Tint::Orange,
            Self::Filter => Tint::Green,
            Self::Level => Tint::Steel,
            Self::Envelope => Tint::Sky,
            Self::Lfo => Tint::Violet,
            Self::Fx => Tint::Rose,
        });
        // Thin marks and small words need a little more light than a surface has.
        crate::ui::widgets::gear::mix(hue, Color32::WHITE, 0.24)
    }
}
