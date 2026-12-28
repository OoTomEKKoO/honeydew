//! The solid looks of the app's housing (owner, `prototypes/midi/89_themes_massiv.png` and `93_theme_editor.png`): what a
//! theme of ours is made of, as the choices of the theme editor, and the colours worked out from them ([`Skin`]). Every
//! choice goes with every other: what is written follows the tone it stands on, so that nothing unreadable can be made.

use serde::{Deserialize, Serialize};

use super::{PLAY_COLOR, Rgba, ThemeColors};

/// An enum of choices with their names in the editor.
macro_rules! choices {
    ($(#[$doc:meta])* $name:ident { $first:ident = $first_label:literal $(, $item:ident = $label:literal)* $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "camelCase")]
        pub enum $name {
            #[default]
            $first,
            $($item),*
        }

        impl $name {
            pub const ALL: &'static [$name] = &[$name::$first $(, $name::$item)*];

            pub fn label(self) -> &'static str {
                match self {
                    $name::$first => $first_label,
                    $($name::$item => $label),*
                }
            }
        }
    };
}

choices! {
    /// The app's sixteen matte colours (`DESIGN.md`), in the order of the pickers.
    Tint {
        Red = "RED", Coral = "CORAL", Orange = "ORANGE", Ochre = "OCHRE", Olive = "OLIVE", Grass = "GRASS",
        Green = "GREEN", Teal = "TEAL", Sky = "SKY", Blue = "BLUE", Indigo = "INDIGO", Violet = "VIOLET",
        Magenta = "MAGENTA", Rose = "ROSE", Sand = "SAND", Steel = "STEEL",
    }
}

impl Tint {
    /// The colour in the matte palette.
    pub const fn base(self) -> Rgba {
        Rgba::hex(match self {
            Tint::Red => 0xB85C60,
            Tint::Coral => 0xBD7358,
            Tint::Orange => 0xBF8A4E,
            Tint::Ochre => 0xBBA14E,
            Tint::Olive => 0x9DA24E,
            Tint::Grass => 0x6FA05A,
            Tint::Green => 0x4F9F78,
            Tint::Teal => 0x4A9D99,
            Tint::Sky => 0x4F93B5,
            Tint::Blue => 0x5A7FBD,
            Tint::Indigo => 0x7272BD,
            Tint::Violet => 0x9069B5,
            Tint::Magenta => 0xAD64A0,
            Tint::Rose => 0xB96384,
            Tint::Sand => 0xA89A84,
            Tint::Steel => 0x8A929C,
        })
    }
}

choices! {
    /// The one set of colours the whole app is drawn in, never two at once. Songs keep which of the sixteen they have.
    Palette { Matt = "MATT", Warm = "WARM", Cool = "COOL", Soft = "SOFT", Deep = "DEEP", Neon = "NEON" }
}

impl Palette {
    /// The matte colour `c` in this palette.
    pub fn of(self, c: Rgba) -> Rgba {
        match self {
            Palette::Matt => c,
            Palette::Warm => blend(c, Rgba::hex(0xC08A4A), 0.24),
            Palette::Cool => blend(c, Rgba::hex(0x5A80B0), 0.24),
            Palette::Soft => blend(c, Rgba::hex(0xB9B6B0), 0.38),
            Palette::Deep => blend(c, BLACK, 0.22),
            Palette::Neon => neon(c),
        }
    }
}

/// `c` as a bright tube: its own hue at nearly full saturation; the two quiet colours stay the quietest.
fn neon(c: Rgba) -> Rgba {
    let (max, min) = (c.r.max(c.g).max(c.b), c.r.min(c.g).min(c.b));
    let span = max - min;
    if span < 1e-4 {
        return c;
    }
    let hue = if max == c.r {
        ((c.g - c.b) / span).rem_euclid(6.0)
    } else if max == c.g {
        (c.b - c.r) / span + 2.0
    } else {
        (c.r - c.g) / span + 4.0
    };
    let quiet = span < 0.17;
    let (s, l) = if quiet { (0.35, 0.72) } else { (0.95, 0.6) };
    let (r, g, b) = super::hsl_to_rgb(hue / 6.0, s, l);
    Rgba::rgb(r, g, b)
}

choices! {
    /// How the light lies on the metal: only ever a breath of it.
    Finish { Matt = "MATT", Satin = "SATIN", Brushed = "FINE BRUSHED" }
}
choices! {
    /// The tone of the head and the transport beside the housing's.
    Bars { Same = "SAME", Darker = "DARKER", Dark = "DARK", Lighter = "LIGHTER" }
}
choices! {
    /// The housing's corners and its bevel.
    Edges { Massive = "MASSIVE", Fine = "FINE", Round = "ROUND" }
}
choices! {
    /// How windows and troughs go down into the plate, and how a key that is on stands out of it (owner, 27.12.).
    Rim { Soft = "SOFT", Double = "DOUBLE" }
}
choices! {
    /// What knobs and fader caps are made of.
    Cap { Dark = "Dark", Metal = "Metal", Ivory = "Ivory", Black = "Black", Housing = "Housing" }
}
choices! {
    /// The mark on a knob.
    Pointer { Line = "LINE", Dot = "DOT", Notch = "NOTCH" }
}
choices! {
    /// How a knob is turned (owner, 27.12.).
    KnobShape { Smooth = "SMOOTH", Seated = "SEATED", Knurled = "KNURLED" }
}
choices! {
    /// The lights round a knob that show its value.
    KnobLights { Lines = "FINE LINES", Ring = "LIGHT RING", Segments = "SEGMENTS" }
}
choices! {
    /// How a slider's cap is milled.
    CapShape { Scooped = "SCOOPED", Ribbed = "RIBBED", Bevelled = "BEVELLED" }
}
choices! {
    /// A slider's track and the lights that show its value.
    Track { Lines = "FINE LINES", Bar = "LIGHT BAR", Segments = "SEGMENTS" }
}
choices! {
    /// How a key shows that it is on. `Inverted`, what the owner chose for every theme (28.12.): off it is a cap of metal, on
    /// it is pressed into the dark and its word has its light. In the others it lies flat in the dark while it is off.
    Keys { Inverted = "INVERTED", Raised = "BRIGHT CAP", Dark = "DARK CAP", Color = "COLOR CAP", LitEdge = "LIGHT LINE",
        LitText = "LIT TEXT" }
}
choices! {
    /// The keyboard's keys.
    Piano { Reversed = "Reversed", Piano = "Piano", Dark = "Dark", Ivory = "Ivory" }
}
choices! {
    /// The colour of the running levels.
    Meters { Track = "TRACK COLOUR", GreenRed = "GREEN TO RED", One = "ONE LIGHT" }
}
choices! {
    /// How plain the lines of the grids are.
    Grid { Normal = "NORMAL", Quiet = "QUIET", Clear = "CLEAR" }
}
choices! {
    /// The body of a clip.
    Clips { Tinted = "TINTED", Full = "FULL COLOUR", Outline = "OUTLINE" }
}
choices! {
    /// The picture of a sound.
    Waves { Bars = "BARS", Smooth = "SMOOTH" }
}
choices! {
    /// The colour of Play's triangle.
    Play { Green = "GREEN", Accent = "ACCENT", White = "WHITE" }
}

const BLACK: Rgba = Rgba::hex(0);
const WHITE: Rgba = Rgba::hex(0xFFFFFF);

/// `a` moved the share `t` of the way to `b`.
pub fn blend(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let part = |a: f32, b: f32| a + (b - a) * t;
    Rgba::rgb(part(a.r, b.r), part(a.g, b.g), part(a.b, b.b))
}

/// How light a colour looks, 0…1.
pub fn luma(c: Rgba) -> f32 {
    0.299 * c.r + 0.587 * c.g + 0.114 * c.b
}

/// The metals of the editor.
pub const METALS: [u32; 12] = [
    0x212326, 0x2F333A, 0x3A3D42, 0x6C7076, 0xA3A6AA, 0xCFD0CF, 0xC9C1AE, 0xAB9D86, 0x463C35,
    0x4C3135, 0x3C4640, 0x3B4553,
];
/// The windows' tones and the lights in them.
pub const GLASSES: [(&str, u32); 5] = [
    ("Graphite", 0x17181B),
    ("Ink", 0x0D0E10),
    ("Warm", 0x181412),
    ("Night", 0x12161C),
    ("Moss", 0x131816),
];
pub const LIGHTS: [(&str, u32); 5] = [
    ("White", 0xE6E8EC),
    ("Cream", 0xF3E3CD),
    ("Amber", 0xE8BF7A),
    ("Ice", 0xCFE0F0),
    ("Mint", 0xC6E4D2),
];

/// What a solid theme is made of. A file that leaves something out has Graphite's.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Look {
    pub metal: Rgba,
    pub finish: Finish,
    pub bars: Bars,
    /// A tone of its own for the head and the transport, in place of `bars`' (and so below for knobs and caps).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bars_tone: Option<Rgba>,
    pub edges: Edges,
    pub rim: Rim,
    /// 0…1, neutral in the middle.
    pub brightness: f32,
    pub warmth: f32,
    pub contrast: f32,
    pub edge_light: f32,
    pub knobs: Cap,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub knobs_tone: Option<Rgba>,
    pub pointer: Pointer,
    pub knob_shape: KnobShape,
    pub knob_lights: KnobLights,
    pub caps: Cap,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caps_tone: Option<Rgba>,
    pub cap_shape: CapShape,
    pub track: Track,
    pub keys: Keys,
    pub piano: Piano,
    pub meters: Meters,
    /// How long and plain the marks round a knob are: 0 none, 0.6 as ever.
    pub knob_scale: f32,
    pub glass: Rgba,
    pub light: Rgba,
    pub grid: Grid,
    pub clips: Clips,
    pub waves: Waves,
    pub shine: f32,
    pub glow: f32,
    pub clip_strength: f32,
    pub palette: Palette,
    pub accent: Tint,
    pub play: Play,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            metal: Rgba::hex(0x3A3D42),
            finish: Finish::Satin,
            bars: Bars::Same,
            bars_tone: None,
            edges: Edges::Massive,
            rim: Rim::Soft,
            brightness: 0.5,
            warmth: 0.5,
            contrast: 0.5,
            edge_light: 0.5,
            knobs: Cap::Dark,
            knobs_tone: None,
            pointer: Pointer::Line,
            knob_shape: KnobShape::Smooth,
            knob_lights: KnobLights::Lines,
            caps: Cap::Housing,
            caps_tone: None,
            cap_shape: CapShape::Scooped,
            track: Track::Lines,
            keys: Keys::Inverted,
            piano: Piano::Reversed,
            meters: Meters::Track,
            knob_scale: 0.6,
            glass: Rgba::hex(0x17181B),
            light: Rgba::hex(0xE6E8EC),
            grid: Grid::Normal,
            clips: Clips::Tinted,
            waves: Waves::Bars,
            shine: 0.5,
            glow: 0.5,
            clip_strength: 0.6,
            palette: Palette::Matt,
            accent: Tint::Green,
            play: Play::Green,
        }
    }
}

/// The colours a [`Look`] comes out at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Skin {
    pub metal: Rgba,
    pub glass: Rgba,
    /// What is written on glass, and on the metal.
    pub light: Rgba,
    pub ink: Rgba,
    pub knob: Rgba,
    pub cap: Rgba,
    /// How far light and dark tones of the metal lie apart (1 as ever).
    pub contrast: f32,
    pub finish: Finish,
    pub edges: Edges,
    pub rim: Rim,
    pub edge_light: f32,
    pub pointer: Pointer,
    pub knob_shape: KnobShape,
    pub knob_lights: KnobLights,
    pub cap_shape: CapShape,
    pub track: Track,
    pub keys: Keys,
    pub meters: Meters,
    pub knob_scale: f32,
    pub grid: Grid,
    pub clips: Clips,
    pub waves: Waves,
    pub glow: f32,
}

impl Skin {
    /// The metal is so light that what is written on it is dark.
    pub fn is_light(&self) -> bool {
        luma(self.metal) > 0.42
    }
}

impl Look {
    /// The metal with the editor's brightness and warmth on it.
    fn tuned(&self, metal: Rgba) -> Rgba {
        let off = |v: f32| 2.0 * v.clamp(0.0, 1.0) - 1.0;
        let (b, w) = (off(self.brightness), off(self.warmth));
        let to = if b > 0.0 { WHITE } else { BLACK };
        let lit = blend(metal, to, 0.25 * b.abs());
        let to = Rgba::hex(if w > 0.0 { 0xB08040 } else { 0x4070B0 });
        blend(lit, to, 0.18 * w.abs())
    }

    pub fn skin(&self) -> Skin {
        self.skin_of(self.tuned(self.metal))
    }

    /// The head's and the transport's.
    pub fn bars_skin(&self) -> Skin {
        let tone = self.bars_tone.unwrap_or(match self.bars {
            Bars::Same => self.metal,
            Bars::Darker => blend(self.metal, BLACK, 0.3),
            Bars::Dark => blend(Rgba::hex(0x2A2C30), self.metal, 0.12),
            Bars::Lighter => blend(self.metal, WHITE, 0.2),
        });
        self.skin_of(self.tuned(tone))
    }

    fn skin_of(&self, metal: Rgba) -> Skin {
        let light_metal = luma(metal) > 0.42;
        let cap = |kind: Cap, tone: Option<Rgba>, housing: f32| {
            tone.unwrap_or(match kind {
                Cap::Dark => Rgba::hex(0x2A2C30),
                Cap::Metal => Rgba::hex(0x8D9196),
                Cap::Ivory => Rgba::hex(0xCFC4AE),
                Cap::Black => Rgba::hex(0x15161A),
                Cap::Housing => blend(metal, WHITE, housing),
            })
        };
        let shine = 2.0 * self.shine.clamp(0.0, 1.0) - 1.0;
        let light = match shine < 0.0 {
            true => blend(self.light, self.glass, -0.3 * shine),
            false => blend(self.light, WHITE, 0.6 * shine),
        };
        Skin {
            metal,
            glass: blend(self.glass, WHITE, 0.05 * shine.max(0.0)),
            light,
            ink: Rgba::hex(if light_metal { 0x24262A } else { 0xE3E5E9 }),
            knob: cap(self.knobs, self.knobs_tone, 0.1),
            cap: cap(
                self.caps,
                self.caps_tone,
                if light_metal { 0.2 } else { 0.28 },
            ),
            contrast: 0.6 + 0.8 * self.contrast.clamp(0.0, 1.0),
            finish: self.finish,
            edges: self.edges,
            rim: self.rim,
            edge_light: 2.0 * self.edge_light.clamp(0.0, 1.0),
            pointer: self.pointer,
            knob_shape: self.knob_shape,
            knob_lights: self.knob_lights,
            cap_shape: self.cap_shape,
            track: self.track,
            keys: self.keys,
            meters: self.meters,
            knob_scale: self.knob_scale.clamp(0.0, 1.0),
            grid: self.grid,
            clips: self.clips,
            waves: self.waves,
            glow: 2.0 * self.glow.clamp(0.0, 1.0),
        }
    }

    /// The accent in the palette. Green is Play's own.
    pub fn accent(&self) -> Rgba {
        let base = match self.accent {
            Tint::Green => PLAY_COLOR,
            tint => tint.base(),
        };
        self.palette.of(base)
    }

    /// The roles of the classic themes for what is drawn by them: dark windows with light in them on this metal.
    pub(super) fn colors(&self, skin: &Skin) -> ThemeColors {
        let lift = |t: f32| blend(skin.glass, WHITE, t);
        let [white, black] = match self.piano {
            Piano::Piano => [0xD5D7DA, 0x1B1C1F],
            Piano::Dark => [0x55585E, 0x1B1C1F],
            Piano::Ivory => [0xD8CDB6, 0x2B2420],
            Piano::Reversed => [0x1B1D21, 0xD2D6DB],
        }
        .map(Rgba::hex);
        ThemeColors {
            background: skin.glass,
            control_fill: lift(0.05),
            module_fill: lift(0.14),
            menu_fill: lift(0.11),
            text: skin.light,
            text_on_accent: skin.glass,
            accent: self.accent(),
            white_key: white,
            black_key: black,
            white_key_disabled: blend(white, BLACK, 0.3),
            black_key_disabled: blend(black, Rgba::hex(0x808080), 0.35),
        }
    }

    /// The share of its colour a clip's body has.
    pub(super) fn clip_body(&self) -> f32 {
        match self.clips {
            Clips::Tinted => 0.02 + 0.3 * self.clip_strength.clamp(0.0, 1.0),
            Clips::Full => 0.55 + 0.4 * self.clip_strength.clamp(0.0, 1.0),
            Clips::Outline => 0.03,
        }
    }

    /// A look drawn by lot from what goes together: `dice` gives numbers of 0…1.
    pub fn surprise(mut dice: impl FnMut() -> f32) -> Self {
        fn pick<T: Copy>(of: &[T], roll: f32) -> T {
            of[((roll * of.len() as f32) as usize).min(of.len() - 1)]
        }
        let mut one = |lo: f32, hi: f32| lo + (hi - lo) * dice();
        let metal = Rgba::hex(pick(&METALS, one(0.0, 1.0)));
        let light = luma(metal) > 0.42;
        let ivory = one(0.0, 1.0) < 0.3;
        let caps = match (ivory, light) {
            (true, _) => Cap::Ivory,
            (false, true) => pick(&[Cap::Housing, Cap::Dark, Cap::Black], one(0.0, 1.0)),
            (false, false) => pick(&[Cap::Housing, Cap::Metal, Cap::Dark], one(0.0, 1.0)),
        };
        let knobs = match (ivory && !light, light) {
            (true, _) => Cap::Ivory,
            (false, true) => pick(&[Cap::Dark, Cap::Black], one(0.0, 1.0)),
            (false, false) => pick(&[Cap::Dark, Cap::Black, Cap::Housing], one(0.0, 1.0)),
        };
        Self {
            metal,
            finish: pick(Finish::ALL, one(0.0, 1.0)),
            bars: pick(Bars::ALL, one(0.0, 1.0)),
            edges: pick(Edges::ALL, one(0.0, 1.0)),
            brightness: one(0.4, 0.6),
            warmth: one(0.35, 0.65),
            edge_light: one(0.35, 0.65),
            knobs,
            caps,
            pointer: pick(Pointer::ALL, one(0.0, 1.0)),
            knob_shape: pick(KnobShape::ALL, one(0.0, 1.0)),
            knob_lights: pick(KnobLights::ALL, one(0.0, 1.0)),
            cap_shape: pick(CapShape::ALL, one(0.0, 1.0)),
            track: pick(Track::ALL, one(0.0, 1.0)),
            piano: pick(Piano::ALL, one(0.0, 1.0)),
            glass: Rgba::hex(pick(&GLASSES, one(0.0, 1.0)).1),
            light: Rgba::hex(pick(&LIGHTS[..2], one(0.0, 1.0)).1),
            palette: pick(&Palette::ALL[..5], one(0.0, 1.0)),
            accent: pick(Tint::ALL, one(0.0, 1.0)),
            ..Self::default()
        }
    }
}

/// The finished looks: id, name, the group they stand in and what they are made of.
pub fn finished() -> Vec<(u32, &'static str, &'static str, Look)> {
    let hex = |h: u32| Some(Rgba::hex(h));
    let make = |metal: u32, finish: Finish, glass: u32, light: u32| Look {
        metal: Rgba::hex(metal),
        finish,
        glass: Rgba::hex(glass),
        light: Rgba::hex(light),
        ..Look::default()
    };
    use Finish::{Brushed, Matt, Satin};
    const DARK: &str = "DARK STUDIO";
    const BRIGHT: &str = "BRIGHT STUDIO";
    const VINTAGE: &str = "VINTAGE";
    const COLOUR: &str = "MUTED COLOUR";
    vec![
        (9, "Graphite", DARK, Look::default()),
        (
            20,
            "Black Desk",
            DARK,
            Look {
                caps_tone: hex(0x4A4D52),
                ..make(0x212326, Matt, 0x0F1012, 0xE6E8EC)
            },
        ),
        (
            21,
            "Night Shift",
            DARK,
            Look {
                bars_tone: hex(0x1C1E22),
                caps_tone: hex(0xB9BCC2),
                ..make(0x2F333A, Satin, 0x101216, 0xE6E8EC)
            },
        ),
        (
            10,
            "Session Gray",
            BRIGHT,
            Look {
                piano: Piano::Piano,
                ..make(0xA3A6AA, Matt, 0x222427, 0xE6E8EC)
            },
        ),
        (
            22,
            "Silver Deck",
            BRIGHT,
            Look {
                bars_tone: hex(0x3A3D42),
                piano: Piano::Piano,
                ..make(0xB4B7BA, Brushed, 0x1A1B1E, 0xE6E8EC)
            },
        ),
        (
            23,
            "White Room",
            BRIGHT,
            Look {
                bars_tone: hex(0xA9ABAD),
                piano: Piano::Piano,
                ..make(0xCFD0CF, Matt, 0x25272A, 0xE6E8EC)
            },
        ),
        (
            24,
            "Cream",
            VINTAGE,
            Look {
                bars_tone: hex(0x3B3732),
                knobs_tone: hex(0x3A322B),
                piano: Piano::Ivory,
                ..make(0xC9C1AE, Matt, 0x26231E, 0xF4E9D2)
            },
        ),
        (
            25,
            "Champagne",
            VINTAGE,
            Look {
                knobs_tone: hex(0x2B2622),
                piano: Piano::Ivory,
                ..make(0xAB9D86, Brushed, 0x211D18, 0xF4E6C6)
            },
        ),
        (
            26,
            "Espresso",
            VINTAGE,
            Look {
                knobs: Cap::Ivory,
                caps: Cap::Ivory,
                piano: Piano::Ivory,
                ..make(0x463C35, Satin, 0x181412, 0xF3E3CD)
            },
        ),
        (
            27,
            "Slate Blue",
            COLOUR,
            make(0x3B4553, Satin, 0x12161C, 0xE2EAF4),
        ),
        (
            28,
            "Forest",
            COLOUR,
            Look {
                knobs_tone: hex(0x26302B),
                ..make(0x3C4640, Matt, 0x131816, 0xE8EFE6)
            },
        ),
        (
            29,
            "Oxblood",
            COLOUR,
            Look {
                caps_tone: hex(0xB9AAA6),
                ..make(0x4C3135, Satin, 0x191113, 0xF3E2DD)
            },
        ),
    ]
}
