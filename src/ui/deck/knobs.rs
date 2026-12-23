//! What the DECK's eight knobs show and turn: a page of a module, the track's own params, a drum sound, the player's settings,
//! or the notes of the step or selection held. One [`Dial`] for each, whatever is behind it.

use std::rc::Rc;

use eframe::egui::{Align2, Id, Rect, Ui, pos2};
use honeydew_audio::device::AudioCommand;

use super::pages::{KNOBS, Knob, Page, pages};
use super::parts::{Paint, text};
use super::steps::{self, BARS, Field, LENGTHS, Pen};
use super::{Chord, State};
use crate::midi::links;
use crate::params::{
    CHANNEL_PARAMS, DRUM_SLOT_PARAMS, ParamKind, ParamSpec, Role, TextCx, menu_value, module_spec,
};
use crate::song::scales::{SCALES, scale_from_stored, scale_to_stored};
use crate::song::{AutomationTarget, Event, ModuleInstance, Song, TimeSig};
use crate::ui::ctrl_menu::Touch;
use crate::ui::keyboard::key_name;
use crate::ui::piano_roll::notes::{in_scale, project_scale};
use crate::ui::views::{AppCtx, Slots};
use crate::ui::widgets::{self, Control, ParamMenu};

/// A setting of the DECK itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Set {
    Octave,
    Root,
    Scale,
    Chord,
    Velocity,
    Dynamic,
    Hold,
    /// The sixteen steps the pads show.
    Bar,
    /// The clip's length.
    Bars,
    /// The drum sound.
    Sound,
}

/// What a dial turns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bind {
    Param(AutomationTarget),
    Set(Set),
    /// The notes or hits held or chosen, else the pen.
    Field(Field),
}

type Text = Box<dyn Fn(f32) -> String>;

/// One knob as drawn: its value on 0 to 1 and how it reads.
pub struct Dial {
    pub bind: Bind,
    pub label: String,
    pub value: f32,
    default: f32,
    bipolar: bool,
    steps: Option<usize>,
    item: Option<fn(f32) -> usize>,
    /// Shown in place of the value while there is nothing to turn.
    pub off: Option<&'static str>,
    text: Text,
}

impl Dial {
    fn new(bind: Bind, label: &str, value: f32, default: f32, text: Text) -> Self {
        Self {
            bind,
            label: label.to_owned(),
            value,
            default,
            bipolar: false,
            steps: None,
            item: None,
            off: None,
            text,
        }
    }

    /// A choice among `n` items, `at` the one chosen.
    fn list(
        bind: Bind,
        label: &str,
        at: usize,
        default: usize,
        n: usize,
        text: impl Fn(usize) -> String + 'static,
    ) -> Self {
        let n = n.max(1);
        let value = |i: usize| menu_value(i.min(n - 1), n);
        Self {
            steps: Some(n),
            ..Self::new(
                bind,
                label,
                value(at),
                value(default),
                Box::new(move |v| text(index(v, n))),
            )
        }
    }

    fn percent(bind: Bind, label: &str, value: f32, default: f32) -> Self {
        let text = |v: f32| format!("{} %", (100.0 * v).round() as i32);
        Self::new(bind, label, value, default, Box::new(text))
    }
}

/// The item a list of `n` shows at `v`.
fn index(v: f32, n: usize) -> usize {
    crate::params::menu_index(v, n)
}

/// The keys the NOTE knob steps through: the tones of the project scale.
fn tones(song: &Song) -> Vec<u8> {
    let (root, mask) = project_scale(song);
    (0..128).filter(|&k| in_scale(k, root, mask)).collect()
}

/// `value` (in the field's own unit) as a knob's 0 to 1, and back ([`from_knob`]).
fn to_knob(field: Field, value: f64, tones: &[u8]) -> f32 {
    let near = |list: &mut dyn Iterator<Item = f64>| {
        (list.enumerate())
            .min_by(|a, b| (a.1 - value).abs().total_cmp(&(b.1 - value).abs()))
            .map_or(0, |(i, _)| i)
    };
    match field {
        Field::Key => menu_value(near(&mut tones.iter().map(|&k| f64::from(k))), tones.len()),
        Field::Length => menu_value(near(&mut LENGTHS.iter().copied()), LENGTHS.len()),
        Field::Repeat => menu_value(value.round().max(0.0) as usize, 9),
        _ => value as f32,
    }
}

fn from_knob(field: Field, v: f32, tones: &[u8]) -> f64 {
    match field {
        Field::Key => tones
            .get(index(v, tones.len()))
            .map_or(60.0, |&k| f64::from(k)),
        Field::Length => LENGTHS[index(v, LENGTHS.len())],
        Field::Repeat => index(v, 9) as f64,
        _ => f64::from(v),
    }
}

/// A field's dial at `value`, or idle with `off` where there is nothing to turn.
fn field_dial(field: Field, value: Option<f64>, off: &'static str, song: &Song, c4: bool) -> Dial {
    let bind = Bind::Field(field);
    let tones = tones(song);
    let default = match field {
        Field::Key => 60.0,
        Field::Velocity => 0.8,
        Field::Length | Field::Chance => 1.0,
        Field::Pan | Field::Pitch => 0.5,
        Field::Timing | Field::Repeat => 0.0,
    };
    let (v, d) = (
        to_knob(field, value.unwrap_or(default), &tones),
        to_knob(field, default, &tones),
    );
    let mut dial = match field {
        Field::Key => {
            let n = tones.len();
            let text = move |v| key_name(tones[index(v, n)], true, c4);
            Dial {
                steps: Some(n),
                ..Dial::new(bind, "NOTE", v, d, Box::new(text))
            }
        }
        Field::Length => Dial {
            steps: Some(LENGTHS.len()),
            ..Dial::new(
                bind,
                "LENGTH",
                v,
                d,
                Box::new(|v| length_text(LENGTHS[index(v, LENGTHS.len())])),
            )
        },
        Field::Repeat => Dial {
            steps: Some(9),
            ..Dial::new(
                bind,
                "REPEAT",
                v,
                d,
                Box::new(|v| match index(v, 9) {
                    0 => "off".to_owned(),
                    n => format!("{n} x"),
                }),
            )
        },
        Field::Velocity => Dial::percent(bind, "VELOCITY", v, d),
        Field::Chance => Dial::percent(bind, "CHANCE", v, d),
        Field::Timing => Dial::new(
            bind,
            "TIMING",
            v,
            d,
            Box::new(|v| match (100.0 * v).round() as i32 {
                0 => "on time".to_owned(),
                n => format!("late {n}"),
            }),
        ),
        Field::Pan => Dial::new(
            bind,
            "PAN",
            v,
            d,
            Box::new(|v| CHANNEL_PARAMS[1].display_text(v)),
        ),
        Field::Pitch => Dial::new(
            bind,
            "PITCH",
            v,
            d,
            Box::new(|v| format!("{:+}", (200.0 * v - 100.0).round() as i32)),
        ),
    };
    dial.bipolar = matches!(field, Field::Pan | Field::Pitch);
    dial.off = value.is_none().then_some(off);
    dial
}

/// A note length of `n` steps.
fn length_text(n: f64) -> String {
    match n {
        n if n < 0.3 => "1/4 step".to_owned(),
        n if n < 0.6 => "1/2 step".to_owned(),
        n if n < 1.5 => "1 step".to_owned(),
        n => format!("{} steps", n.round() as i32),
    }
}

/// A param's dial, its text read with the module's other params.
fn param_dial(
    spec: ParamSpec,
    target: AutomationTarget,
    label: &str,
    value: f32,
    env: &Env,
) -> Dial {
    let items = spec.kind.items().len();
    let (params, tempo_bpm, sample_rate) = (Rc::clone(&env.params), env.tempo, env.rate);
    let text = move |v| {
        spec.display_text_in(
            v,
            TextCx {
                params: &params,
                tempo_bpm,
                sample_rate,
            },
        )
    };
    let mut dial = Dial::new(
        Bind::Param(target),
        label,
        value,
        spec.reset,
        Box::new(text),
    );
    dial.steps = match spec.kind {
        ParamKind::Toggle => Some(2),
        _ => (items > 0).then_some(items),
    };
    dial.item = match spec.kind {
        ParamKind::MenuBy { index, .. } => Some(index),
        _ => None,
    };
    dial.bipolar = spec.reset == 0.5 && dial.steps.is_none();
    dial
}

/// What a param's text reads besides the value.
struct Env {
    params: Rc<Vec<f32>>,
    tempo: f64,
    rate: f32,
}

/// A module's pages: the registry's, or a plugin's params in order, by their names.
pub fn module_pages(state: &mut State, module: &ModuleInstance) -> Rc<Vec<Page>> {
    if module.file.plugin.is_some() && crate::song::plugin::is_plugin(module.type_id) {
        let named = (1..=64).filter_map(|p| {
            let label = module.param_spec(p)?.name.trim().to_uppercase();
            (!label.is_empty()).then_some(Knob { param: p, label })
        });
        let knobs: Vec<Knob> = named.collect();
        let page = |(i, k): (usize, &[Knob])| Page {
            name: format!("PAGE {}", i + 1),
            knobs: k.to_vec(),
        };
        return Rc::new(knobs.chunks(KNOBS).enumerate().map(page).collect());
    }
    let made = || Rc::new(pages(module.type_id));
    Rc::clone(state.pages.entry(module.type_id).or_insert_with(made))
}

/// The dials of a module's page.
pub fn module_dials(app: &AppCtx, module: &ModuleInstance, page: &Page) -> Vec<Dial> {
    let env = Env {
        params: Rc::new(module.params.clone()),
        tempo: app.song.tempo_bpm,
        rate: app.audio.sample_rate().map_or(0.0, |r| r as f32),
    };
    (page.knobs.iter())
        .filter_map(|k| {
            let spec = module.param_spec(k.param)?;
            let target = AutomationTarget {
                instance_id: module.instance_id,
                param: k.param as i32,
            };
            let value = module.param(target.param)?;
            Some(param_dial(spec, target, &k.label, value, &env))
        })
        .collect()
}

/// Dials of `list` (a param and its label) at `instance_id` on the current channel.
fn table_dials(
    app: &AppCtx,
    instance_id: i32,
    specs: &[ParamSpec],
    list: &[(usize, &str)],
) -> Vec<Dial> {
    let env = Env {
        params: Rc::default(),
        tempo: app.song.tempo_bpm,
        rate: 0.0,
    };
    let channel = app.song.channels.get(*app.selected);
    (list.iter())
        .filter_map(|&(param, label)| {
            let target = AutomationTarget {
                instance_id,
                param: param as i32,
            };
            let value = channel?.param(target)?;
            Some(param_dial(specs[param], target, label, value, &env))
        })
        .collect()
}

/// The track's own page.
pub fn track_dials(app: &AppCtx) -> Vec<Dial> {
    let list = [(0, "LEVEL"), (1, "PAN"), (2, "MUTE"), (3, "SOLO")];
    table_dials(app, 0, CHANNEL_PARAMS, &list)
}

/// The pages of drum sound `sound`: its sampler's params.
pub const SOUND_PAGES: [&str; 2] = ["SAMPLE", "SHAPE"];

pub fn sound_dials(app: &AppCtx, sound: usize, page: usize) -> Vec<Dial> {
    let kit = (app.song.channels.get(*app.selected)).and_then(|c| c.drum_kit.as_ref());
    let Some(id) = kit.and_then(|k| k.slots.get(sound)).map(|s| s.file.id) else {
        return Vec::new();
    };
    let list: &[(usize, &str)] = match page {
        0 => &[
            (0, "LEVEL"),
            (1, "PAN"),
            (2, "PITCH"),
            (5, "LENGTH"),
            (10, "START"),
            (9, "RELEASE"),
            (3, "MUTE"),
            (4, "SOLO"),
        ],
        _ => &[(6, "ATTACK"), (7, "DECAY"), (8, "SUSTAIN"), (9, "RELEASE")],
    };
    table_dials(app, -(id as i32), DRUM_SLOT_PARAMS, list)
}

/// The PADS page: how the pads play.
pub fn play_dials(state: &State, app: &AppCtx, drums: bool) -> Vec<Dial> {
    let (song, c4) = (&*app.song, app.middle_c_is_c4);
    let set = Bind::Set;
    let velocity = Dial::percent(set(Set::Velocity), "VELOCITY", state.velocity, 0.8);
    let dynamic = Dial::percent(set(Set::Dynamic), "DYNAMIC", state.dynamic, 0.5);
    if drums {
        // With the sound last hit, so that a pad and its knobs are one move.
        let mut dials = vec![velocity, dynamic];
        dials.extend(sound_dials(app, state.sound, 0).into_iter().take(6));
        return dials;
    }
    let on_off = |i: usize| if i == 1 { "on" } else { "off" }.to_owned();
    let root = usize::from(project_scale(song).0);
    vec![
        Dial::list(
            set(Set::Octave),
            "OCTAVE",
            usize::from(state.octave),
            3,
            9,
            move |i| {
                // The lowest pad's note.
                key_name((12 * (i + 1) + root).min(127) as u8, true, c4)
            },
        ),
        Dial::list(set(Set::Root), "ROOT", root, 0, 12, |i| {
            key_name(i as u8, false, true)
        }),
        Dial::list(
            set(Set::Scale),
            "SCALE",
            scale_from_stored(song.key_scale),
            0,
            SCALES.len(),
            |i| SCALES[i].to_owned(),
        ),
        Dial::list(
            set(Set::Chord),
            "CHORD",
            state.chord as usize,
            0,
            Chord::ALL.len(),
            |i| Chord::ALL[i].name().to_owned(),
        ),
        velocity,
        dynamic,
        Dial::list(
            set(Set::Hold),
            "HOLD",
            usize::from(state.hold),
            0,
            2,
            on_off,
        ),
    ]
}

/// What the STEP and NOTE pages are about.
pub struct Notes<'a> {
    pub events: &'a [Event],
    /// The events held or chosen.
    pub which: &'a [bool],
    pub sig: TimeSig,
    /// The steps in the clip.
    pub count: usize,
    /// The drum sounds' names; empty for notes.
    pub sounds: Vec<String>,
}

/// The STEP page (`steps`) or the NOTE page.
pub fn note_dials(state: &State, song: &Song, n: &Notes, steps: bool, c4: bool) -> Vec<Dial> {
    let drums = !n.sounds.is_empty();
    let first = |field| {
        (n.events.iter().zip(n.which))
            .filter(|(_, on)| **on)
            .find_map(|(e, _)| steps::get(e, field, n.sig))
    };
    let pen = |field| {
        let Pen { key, velocity, len } = state.pen;
        match field {
            Field::Key => Some(f64::from(key)),
            Field::Velocity => Some(f64::from(velocity) / 255.0),
            Field::Length => Some(len),
            _ => None,
        }
    };
    let off = if steps { "hold a step" } else { "no notes" };
    let dial = |field| {
        let value = first(field).or_else(|| pen(field).filter(|_| steps));
        field_dial(field, value, off, song, c4)
    };
    let set = Bind::Set;
    let banks = n.count.div_ceil(steps::PADS).max(1);
    let bar = || {
        Dial::list(
            set(Set::Bar),
            "PART",
            state.bank.min(banks - 1),
            0,
            banks,
            move |i| format!("{} / {banks}", i + 1),
        )
    };
    let bars = || {
        let bar = f64::from(n.sig.bar_beats() * n.sig.steps_per_beat()).max(1.0);
        let now = n.count as f64 / bar;
        let at = (BARS.iter().enumerate())
            .min_by(|a, b| {
                let far = |b: u32| (f64::from(b) - now).abs();
                far(*a.1).total_cmp(&far(*b.1))
            })
            .map_or(0, |(i, _)| i);
        Dial::list(set(Set::Bars), "BARS", at, 0, BARS.len(), |i| {
            BARS[i].to_string()
        })
    };
    let sound = || {
        let names = n.sounds.clone();
        let last = names.len().saturating_sub(1);
        Dial::list(
            set(Set::Sound),
            "SOUND",
            state.sound.min(last),
            0,
            names.len(),
            move |i| names[i.min(last)].clone(),
        )
    };
    use Field::*;
    match (steps, drums) {
        (true, false) => vec![
            bar(),
            dial(Key),
            dial(Length),
            dial(Velocity),
            dial(Timing),
            dial(Pan),
            bars(),
        ],
        (true, true) => vec![
            bar(),
            sound(),
            dial(Velocity),
            dial(Pitch),
            dial(Chance),
            dial(Repeat),
            dial(Timing),
            bars(),
        ],
        (false, false) => vec![
            dial(Length),
            dial(Velocity),
            dial(Pan),
            dial(Timing),
            bars(),
        ],
        (false, true) => vec![
            sound(),
            dial(Velocity),
            dial(Pitch),
            dial(Chance),
            dial(Pan),
            bars(),
        ],
    }
}

/// What the knobs did this frame.
#[derive(Default)]
pub struct Turned {
    /// The dial moved: its bind, its value now, and where it stood as the finger took it.
    pub change: Option<(Bind, f32, f32)>,
    /// A finger is on this one.
    pub touched: Option<Bind>,
}

/// Draws the dials in `cells` and reports the one turned. A param's value goes to the song and the audio here; the rest is
/// the caller's.
pub fn show(
    ui: &mut Ui,
    p: Paint,
    state: &mut State,
    app: &mut AppCtx,
    slots: &mut Slots,
    cells: &[Rect],
    dials: &mut [Dial],
) -> Turned {
    let channel = *app.selected;
    let linked = (app.song.channels.get(channel)).map(|c| links::links(&c.file.cc_links));
    let linked = linked.unwrap_or_default();
    let mut out = Turned::default();
    let cx = app.cx;
    for (i, (cell, dial)) in cells.iter().zip(dials.iter_mut()).enumerate() {
        let id = Id::new("deck knob").with((channel, i, dial.bind));
        let menu = match dial.bind {
            Bind::Param(t) => ParamMenu::bound(links::has(&linked, t.instance_id, t.param)),
            _ => ParamMenu::Unbound,
        };
        let control = Control {
            steps: dial.steps,
            item: dial.item,
            bipolar: dial.bipolar,
            menu,
            disabled: dial.off.is_some(),
            ..Control::new(id, *cell, "", p.ink, dial.default)
        };
        let k = p.k;
        let d = (cell.height() - 26.0 * k).min(cell.width() * 0.62);
        let center = pos2(cell.center().x, cell.top() + 14.0 * k + d / 2.0);
        let before = dial.value;
        let mut value = before;
        let (response, touched) =
            widgets::deck_knob(ui, &cx, &control, &mut value, (center, d), &dial.text);
        if touched {
            out.touched = Some(dial.bind);
            if !matches!(state.turning, Some((b, _)) if b == dial.bind) {
                state.turning = Some((dial.bind, before));
            }
        }
        if response.changed() {
            let from = (state.turning.filter(|t| t.0 == dial.bind)).map_or(before, |t| t.1);
            out.change = Some((dial.bind, value, from));
            if let Bind::Param(target) = dial.bind {
                set_param(state, app, target, value);
            }
            dial.value = value;
        }
        if let Bind::Param(target) = dial.bind
            && let Some(touch) = Touch::new(target, widgets::signal(ui, id))
        {
            slots.rack.touch = Some((channel, touch));
        }
        let (name, shown) = match (touched, dial.off) {
            (true, _) => (p.skin.text, p.skin.text),
            (_, Some(_)) => (p.skin.text_low, p.skin.text_low.gamma_multiply(0.7)),
            _ => (p.skin.text_mid, p.skin.text_low),
        };
        let wide = cell.width() - 4.0 * k;
        let top = pos2(cell.center().x, cell.top() + 7.0 * k);
        text(
            ui,
            p,
            (top, Align2::CENTER_CENTER),
            &dial.label,
            10.0,
            name,
            wide,
        );
        let value = match dial.off {
            Some(off) => off.to_owned(),
            None => (dial.text)(dial.value),
        };
        let bottom = pos2(cell.center().x, cell.bottom() - 6.0 * k);
        text(
            ui,
            p,
            (bottom, Align2::CENTER_CENTER),
            &value,
            10.0,
            shown,
            wide,
        );
    }
    if out.touched.is_none() {
        state.turning = None;
    }
    out
}

/// Sets `target` of the current channel to `value`, in the song and in the audio, and keeps what has to follow once the knob
/// is let go ([`State::settle`]).
pub fn set_param(state: &mut State, app: &mut AppCtx, target: AutomationTarget, value: f32) {
    let channel = *app.selected;
    let Some(ch) = app.song.channels.get_mut(channel) else {
        return;
    };
    match ch.param_mut(target) {
        Some(v) => *v = value,
        None => return,
    }
    if let Some(module) = ch.rack.get_mut(target.instance_id) {
        module.init_follows(target.param);
        crate::panels::couple_param(module, target.param);
        // A note effect's edit is built into the engine's notes.
        state.rebuild |= module_spec(module.type_id).is_some_and(|s| s.role == Role::NoteEffect);
    }
    app.audio.send(AudioCommand::SetParam {
        channel,
        instance_id: target.instance_id,
        index: target.param,
        value,
    });
    if target.instance_id < 0 {
        app.files.song_changed();
        state.rack_pending = true;
    } else {
        app.channel_param_edited();
    }
}

/// Applies a turn of one of the DECK's own settings. The clip's length and the note fields are the caller's.
pub fn apply_set(state: &mut State, app: &mut AppCtx, set: Set, v: f32) {
    match set {
        Set::Octave => state.octave = index(v, 9) as u8,
        Set::Chord => state.chord = Chord::ALL[index(v, Chord::ALL.len())],
        Set::Velocity => state.velocity = v.max(0.05),
        Set::Dynamic => state.dynamic = v,
        Set::Hold => state.hold = index(v, 2) == 1,
        Set::Root => {
            app.song.key_root = index(v, 12) as i32;
            app.param_edited();
        }
        Set::Scale => {
            app.song
                .set_key_scale(scale_to_stored(index(v, SCALES.len())));
            app.param_edited();
        }
        Set::Bar | Set::Sound | Set::Bars => {}
    }
}

/// The item a list dial of `n` stands on at `v`.
pub fn picked(v: f32, n: usize) -> usize {
    index(v, n)
}

/// The value of a note field from one knob place to another.
pub fn moved(song: &Song, field: Field, from: f32, to: f32) -> f64 {
    let tones = tones(song);
    from_knob(field, to, &tones) - from_knob(field, from, &tones)
}

/// The pen after its field's knob went to `v`.
pub fn set_pen(pen: &mut Pen, song: &Song, field: Field, v: f32) {
    let v = from_knob(field, v, &tones(song));
    match field {
        Field::Key => pen.key = v as u8,
        Field::Velocity => pen.velocity = (255.0 * v).round().clamp(1.0, 255.0) as u8,
        Field::Length => pen.len = v,
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_field_goes_onto_its_knob_and_back() {
        let song = Song::default();
        let tones = tones(&song);
        for (field, v) in [
            (Field::Key, 60.0),
            (Field::Length, 3.0),
            (Field::Repeat, 4.0),
            (Field::Velocity, 0.25),
        ] {
            let back = from_knob(field, to_knob(field, v, &tones), &tones);
            assert!((back - v).abs() < 1e-6, "{field:?}: {back}");
        }
    }

    #[test]
    fn the_note_knob_steps_by_the_scale() {
        let song = Song {
            key_scale: scale_to_stored(0),
            ..Song::default()
        };
        assert_eq!(tones(&song)[..4], [0, 2, 4, 5]);
    }
}
