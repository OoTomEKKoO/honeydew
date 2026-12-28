//! The Sampler's zones: a map of the keyboard and of how hard a key is struck, on which every sound has its field, the
//! knobs of the chosen one, and its numbers under them. All of it lies in the module's `CSTM`
//! ([`crate::audio_engine::zones`]); the rack sees it change and tells the engine.

use honeydew_audio::sampler::{MAX_ZONES, Zone};

use super::*;
use crate::audio_engine::zones::{self as store, WAYS, Zones, zones};
use crate::panels::inst::slicer as old;
use crate::theme::Tint;

/// The chosen zone (screen only). As many as there are: the place of a sound yet to come.
pub(super) const CHOSEN: u32 = 500;

const MAP: u32 = 501;
const NUMBERS: u32 = 502;
const TUNE: u32 = 510;
const GAIN: u32 = 511;
const PAN: u32 = 512;
const FILTER: u32 = 513;
const START: u32 = 514;

/// The loudest a zone can be, and how far it can be tuned.
const MOST_GAIN: f32 = 2.0;
const MOST_TUNE: f32 = 24.0;
/// The keys the map shows: C1 to B7. A field at an end of it reaches to the end of the keyboard.
const FIRST: u8 = 24;
const KEYS: u8 = 84;
/// How near a finger takes hold of the edge of a field, in U.
const REACH: f32 = 0.55;

const TINTS: [Tint; 4] = [Tint::Steel, Tint::Coral, Tint::Green, Tint::Ochre];

/// What the finger has of the chosen field.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hold {
    Low,
    High,
    Soft,
    Hard,
    /// All of it: how far from its lowest key and its softest hit it was taken.
    All(i32, i32),
}

fn tune_text(v: f32) -> String {
    let v = tune(v);
    match v {
        0.0 => "0".to_owned(),
        v if v.fract() == 0.0 => format!("{v:+.0}"),
        v => format!("{v:+.2}"),
    }
}

/// The tuning of a knob: in steps of five hundredths, and a whole semitone when it is close to one.
fn tune(v: f32) -> f32 {
    let v = (2.0 * v - 1.0) * MOST_TUNE;
    let whole = v.round();
    let v = match (v - whole).abs() < 0.12 {
        true => whole,
        false => (20.0 * v).round() / 20.0,
    };
    v + 0.0
}

fn gain_text(v: f32) -> String {
    old::gain_text(v * MOST_GAIN / honeydew_audio::slicer::MAX_SLICE_GAIN)
}

pub(super) fn page() -> Part {
    let knob = |id, label, text| knob_cell(id, label).value_fn(text);
    vstack([
        display(MAP)
            .draw(map)
            .h(Size::U(PICTURES_H + CELL_H))
            .margins(0.1, 0.05, 0.1, 0.05),
        hstack([
            knob(TUNE, "TUNE", tune_text).default(0.5),
            knob(GAIN, "GAIN", gain_text).default(1.0 / MOST_GAIN),
            knob(PAN, "PAN", old::pan_text).default(0.5),
            knob(FILTER, "FILTER", slices::filter_text).default(0.5),
            knob(START, "START", old::percent_text),
        ])
        .h(Size::U(KNOBS_H)),
        display(NUMBERS)
            .draw(numbers)
            .h(Size::U(CELL_H))
            .margins(0.15, 0.15, 0.15, 0.15),
    ])
}

fn shown(z: &Zone) -> [(u32, f32); 5] {
    [
        (TUNE, 0.5 + 0.5 * z.tune / MOST_TUNE),
        (GAIN, z.gain / MOST_GAIN),
        (PAN, 0.5 + 0.5 * z.pan),
        (FILTER, 0.5 + 0.5 * z.filter),
        (START, z.start),
    ]
}

fn apply(z: &mut Zone, key: u32, v: f32) {
    let v = v.clamp(0.0, 1.0);
    let both = 2.0 * v - 1.0;
    let both = if both.abs() < 0.015 { 0.0 } else { both };
    match key {
        TUNE => z.tune = tune(v),
        GAIN => z.gain = v * MOST_GAIN,
        PAN => z.pan = both,
        FILTER => z.filter = both,
        START => z.start = v,
        _ => {}
    }
}

/// The zone the window shows: the chosen one on the page of the zones, else the module's own sound.
pub(super) fn seen(module: &ModuleInstance, state: &PanelState) -> usize {
    match state.tab {
        2 => chosen(state, zones(module).count()),
        _ => 0,
    }
}

/// The chosen zone of `count`, or the place after them.
fn chosen(state: &PanelState, count: usize) -> usize {
    let k = state.settings.get(&CHOSEN).map_or(0, |&v| v as usize);
    k.min(count).min(MAX_ZONES - 1)
}

/// Carries what the hand did to the knobs into the module and gives them what they show now, as [`slices::follow`] does. A
/// sound that is picked or dropped goes to the zone the window shows.
pub(super) fn follow(ui: &Ui, id: Id, module: &mut ModuleInstance, state: &mut PanelState) {
    let target = seen(module, state) as u8;
    if module.file.table_target != target {
        module.file.table_target = target;
    }
    if state.tab != 2 {
        return;
    }
    let mut set = zones(module);
    let k = usize::from(target);
    let Some(z) = set.get_mut(k) else {
        return;
    };
    let memory = id.with("zone shown");
    let last = ui.data(|d| d.get_temp::<(usize, [(u32, f32); 5])>(memory));
    let mut moved = false;
    if let Some((of, was)) = last
        && of == k
    {
        for (key, was) in was {
            let now = state.settings.get(&key).copied().unwrap_or(was);
            if (now - was).abs() > 1e-5 {
                apply(z, key, now);
                moved = true;
            }
        }
    }
    let now = shown(z);
    if moved {
        store::store(module, &set);
    }
    state.settings.extend(now);
    ui.data_mut(|d| d.insert_temp(memory, (k, now)));
}

/// What is done to the zones with one tap: a new one, another way to lay them out, and one less.
pub(super) fn tools(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    row: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let mut set = zones(module);
    let count = set.count();
    let k = chosen(state, count);
    if crate::audio_engine::slicer::loop_path(module).is_none() {
        return Vec::new();
    }
    let way = set.way().filter(|_| count > 1);
    let keys = [
        Key::new("ADD", (k == count).then_some(ink)),
        Key::new(way.map_or("LAY OUT", |w| WAYS[w]), None),
        Key::new("DELETE", None),
    ];
    let row = row.with_min_x(row.right() - cx.m.u(7.4).min(row.width()));
    let Some(tapped) = gear::rail(ui, cx, id, row, &keys).tapped else {
        return Vec::new();
    };
    crate::haptics::fine(ui.ctx());
    match tapped {
        0 if count < MAX_ZONES => {
            state.settings.insert(CHOSEN, count as f32);
            state.flags.insert(LOAD, 1);
        }
        1 if count > 1 => {
            set.lay(way.map_or(0, |w| (w + 1) % WAYS.len()));
            if store::store(module, &set) {
                return vec![s::ROOT];
            }
        }
        2 if k < count => {
            let root = module.params[s::ROOT];
            if store::remove(module, k) {
                state
                    .settings
                    .insert(CHOSEN, k.min(count.saturating_sub(2)) as f32);
                if module.params[s::ROOT] != root {
                    return vec![s::ROOT];
                }
            }
        }
        _ => {}
    }
    Vec::new()
}

/// Where the map draws, and what its places mean.
#[derive(Clone, Copy)]
struct Place {
    field: Rect,
    keys: Rect,
}

impl Place {
    fn of(rect: Rect, cx: &UiCtx) -> Self {
        let inner = rect.shrink(cx.m.u(0.14));
        let (field, keys) = inner.split_top_bottom_at_y(inner.bottom() - cx.m.u(1.0));
        Self {
            field: field.with_max_y(field.bottom() - cx.m.u(0.08)),
            keys,
        }
    }

    fn step(&self) -> f32 {
        self.field.width() / f32::from(KEYS)
    }

    fn key(&self, x: f32) -> u8 {
        let k = ((x - self.field.left()) / self.step()).floor() as i32;
        match k {
            k if k <= 0 => 0,
            k if k >= i32::from(KEYS) - 1 => 127,
            k => (k + i32::from(FIRST)) as u8,
        }
    }

    fn hit(&self, y: f32) -> u8 {
        let v = (self.field.bottom() - y) / self.field.height();
        (v * 128.0).floor().clamp(0.0, 127.0) as u8
    }

    /// The left edge of `key`, at the end of the map for one that lies outside.
    fn x(&self, key: i32) -> f32 {
        let k = (key - i32::from(FIRST)).clamp(0, i32::from(KEYS));
        self.field.left() + k as f32 * self.step()
    }

    fn zone(&self, z: &Zone) -> Rect {
        let y = |hit: i32| self.field.bottom() - hit as f32 / 128.0 * self.field.height();
        Rect::from_x_y_ranges(
            self.x(i32::from(z.keys[0]))..=self.x(i32::from(z.keys[1]) + 1),
            y(i32::from(z.hits[1]) + 1)..=y(i32::from(z.hits[0])),
        )
    }
}

/// The map: a tap chooses a sound and plays it, its edges are taken hold of, and a tap on the keys plays them.
fn map(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let m = cx.m;
    gear::glass(ui.painter(), cx, rect, m.u(0.24));
    let mut set = zones(module);
    let count = set.count();
    let mut k = chosen(state, count);
    let place = Place::of(rect, cx);
    let response = ui.interact(rect, id, Sense::click_and_drag());
    let hold_id = id.with("hold");
    let mut changed = Vec::new();
    if response.clicked()
        && let Some(p) = response.interact_pointer_pos()
    {
        if p.y > place.keys.top() {
            let key = place.key(p.x).clamp(FIRST, FIRST + KEYS - 1);
            state.settings.insert(old::AUDITION, f32::from(key) + 1.0);
        } else {
            // Another tap takes the next one that lies there.
            let there = (1..=count)
                .map(|d| (k + d) % count)
                .find(|&n| set.get(n).is_some_and(|z| place.zone(z).contains(p)));
            if let Some(n) = there {
                k = n;
                state.settings.insert(CHOSEN, n as f32);
                let root = set
                    .get(n)
                    .map_or(60, |z| z.root.clamp(z.keys[0], z.keys[1]));
                state.settings.insert(old::AUDITION, f32::from(root) + 1.0);
                crate::haptics::fine(ui.ctx());
            }
        }
    }
    if response.drag_started()
        && let Some(p) = ui.input(|i| i.pointer.press_origin())
        && p.y <= place.keys.top()
    {
        let of = |n: usize| set.get(n).map(|z| place.zone(z));
        // The chosen one first, then whichever lies under the finger.
        let near = |r: &Rect| r.expand(m.u(REACH)).contains(p);
        if !of(k).is_some_and(|r| near(&r))
            && let Some(n) = (0..count).find(|&n| of(n).is_some_and(|r| r.contains(p)))
        {
            k = n;
            state.settings.insert(CHOSEN, n as f32);
        }
        if let Some((z, r)) = set.get(k).zip(of(k)).filter(|(_, r)| near(r)) {
            let edges = [
                (Hold::Low, (p.x - r.left()).abs()),
                (Hold::High, (p.x - r.right()).abs()),
                (Hold::Hard, (p.y - r.top()).abs()),
                (Hold::Soft, (p.y - r.bottom()).abs()),
            ];
            let edge = (edges.into_iter())
                .filter(|(_, d)| *d <= m.u(REACH))
                .min_by(|a, b| a.1.total_cmp(&b.1));
            let all = Hold::All(
                i32::from(place.key(p.x)) - i32::from(z.keys[0]),
                i32::from(place.hit(p.y)) - i32::from(z.hits[0]),
            );
            let hold = edge.map_or(all, |(hold, _)| hold);
            ui.data_mut(|d| d.insert_temp(hold_id, hold));
        }
    }
    if response.dragged()
        && let Some(hold) = ui.data(|d| d.get_temp::<Hold>(hold_id))
        && let Some(p) = response.interact_pointer_pos()
        && let Some(z) = set.get_mut(k)
    {
        let was = *z;
        let (key, hit) = (place.key(p.x), place.hit(p.y));
        let moved = |range: [u8; 2], to: i32| {
            let long = i32::from(range[1] - range[0]);
            let low = to.clamp(0, 127 - long);
            [low as u8, (low + long) as u8]
        };
        match hold {
            Hold::Low => z.keys[0] = key.min(z.keys[1]),
            Hold::High => z.keys[1] = key.max(z.keys[0]),
            Hold::Soft => z.hits[0] = hit.min(z.hits[1]),
            Hold::Hard => z.hits[1] = hit.max(z.hits[0]),
            Hold::All(x, y) => {
                z.keys = moved(z.keys, i32::from(key) - x);
                z.hits = moved(z.hits, i32::from(hit) - y);
            }
        }
        if *z != was {
            crate::haptics::fine(ui.ctx());
            if store::store(module, &set) {
                changed.push(s::ROOT);
            }
        }
    }
    if response.drag_stopped() {
        ui.data_mut(|d| d.remove::<Hold>(hold_id));
    }
    let live = crate::panels::live_analysis_fast(ui, module.instance_id);
    let loud = |n: usize| (live.as_ref()).map_or(0.0, |l| s::Playing::loud(l, n));
    let names: Vec<String> = (0..count)
        .map(|n| store::sound(module, n).map_or_else(String::new, |p| window::file_name(&p)))
        .collect();
    draw(ui.painter(), cx, &place, (&set, k), &names, loud, ink);
    changed
}

fn draw(
    painter: &eframe::egui::Painter,
    cx: &UiCtx,
    place: &Place,
    (set, chosen): (&Zones, usize),
    names: &[String],
    loud: impl Fn(usize) -> f32,
    ink: Color32,
) {
    let m = cx.m;
    let field = place.field;
    for octave in 1..KEYS / 12 {
        let x = place.x(i32::from(FIRST + 12 * octave));
        let line = Rect::from_x_y_ranges(x..=x + 0.5 * m.t(), field.y_range());
        painter.rect_filled(line, 0.0, gear::grid(cx, Color32::WHITE, 0.1));
    }
    let count = set.count();
    // How many lie on the same place, and which of them this one is: each keeps a line for its name.
    let stacked = |n: usize| {
        let Some(own) = set.get(n) else {
            return (0, 1);
        };
        let same = |z: &Zone| (z.keys, z.hits) == (own.keys, own.hits);
        let all: Vec<usize> = (0..count)
            .filter(|&k| set.get(k).is_some_and(same))
            .collect();
        (all.iter().position(|&k| k == n).unwrap_or(0), all.len())
    };
    let order = (0..count).filter(|&n| n != chosen).chain([chosen]);
    for n in order {
        let Some(z) = set.get(n) else {
            continue;
        };
        let on = n == chosen;
        let r = place.zone(z).shrink(m.u(0.03));
        let tone = gear::tint(cx, TINTS[n % TINTS.len()]);
        let light = loud(n).clamp(0.0, 1.0);
        let fill = if on { 0.5 } else { 0.24 } + 0.3 * light;
        painter.rect_filled(r, m.u(0.1), tone.gamma_multiply(fill));
        // The keys it fades over.
        let steps = i32::from(z.fade);
        for d in 1..=steps {
            let t = 1.0 - d as f32 / (steps + 1) as f32;
            for key in [i32::from(z.keys[0]) - d, i32::from(z.keys[1]) + d] {
                if key < i32::from(FIRST) || key >= i32::from(FIRST + KEYS) {
                    continue;
                }
                let bar = Rect::from_x_y_ranges(place.x(key)..=place.x(key + 1), r.y_range());
                painter.rect_filled(bar, 0.0, tone.gamma_multiply(0.24 * t));
            }
        }
        let (row, of) = stacked(n);
        let h = r.height() / of as f32;
        let line = Rect::from_min_size(
            r.min + vec2(m.u(0.16), h * row as f32),
            vec2(r.width() - m.u(0.32), h),
        );
        let high = m.u(0.62);
        if line.width() > m.u(0.7) && line.height() >= 0.8 * high {
            let word = match z.turn {
                0 => names.get(n).cloned().unwrap_or_default(),
                turn => format!("{turn}  {}", names.get(n).map_or("", String::as_str)),
            };
            let ink = gear::ink(cx, if on { 1.0 } else { 0.72 });
            gear::label(painter, cx, line, Align2::LEFT_CENTER, &word, 7, ink);
        }
        if on {
            gear::rim(painter, cx, r, m.u(0.12), m.u(0.07));
        }
    }
    let root = set.get(chosen).map(|z| z.root);
    keyboard(painter, cx, place, root, ink);
}

/// The keys under the map, the chosen sound's root in colour.
fn keyboard(
    painter: &eframe::egui::Painter,
    cx: &UiCtx,
    place: &Place,
    root: Option<u8>,
    ink: Color32,
) {
    let m = cx.m;
    let keys = place.keys;
    let white = keys.width() / f32::from(KEYS / 12 * 7);
    let light = gear::mix(ink, Color32::WHITE, 0.15);
    const WHITES: [u8; 7] = [0, 2, 4, 5, 7, 9, 11];
    for octave in 0..KEYS / 12 {
        for (n, of) in WHITES.into_iter().enumerate() {
            let x = keys.left() + white * f32::from(7 * octave + n as u8);
            let r = Rect::from_min_size(pos2(x, keys.top()), vec2(white, keys.height()))
                .shrink2(vec2(0.3 * m.t(), 0.0));
            let face = match root == Some(FIRST + 12 * octave + of) {
                true => light,
                false => gear::shade(cx, 0.75),
            };
            painter.rect_filled(r, m.u(0.04), face);
        }
        for (n, of) in [(1, 1), (2, 3), (4, 6), (5, 8), (6, 10)] {
            let x = keys.left() + white * f32::from(7 * octave + n);
            let c = pos2(x, keys.top() + 0.29 * keys.height());
            let r = Rect::from_center_size(c, vec2(0.6 * white, 0.58 * keys.height()));
            let face = match root == Some(FIRST + 12 * octave + of) {
                true => light,
                false => gear::shade(cx, -0.8),
            };
            painter.rect_filled(r, m.u(0.03), face);
        }
    }
}

/// The numbers of the chosen zone in one line.
fn numbers(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let mut set = zones(module);
    let k = chosen(state, set.count());
    let own = set.get(k).copied();
    let z = own.unwrap_or_default();
    let mut hand = module.clone();
    let of = |v: u8, most: usize| s::place(usize::from(v), most);
    const FADES: usize = 25;
    const TURNS: usize = 9;
    hand.params = vec![
        of(z.keys[0], 128),
        of(z.keys[1], 128),
        of(z.root, 128),
        of(z.fade.min(24), FADES),
        of(z.hits[0], 128),
        of(z.hits[1], 128),
        of(z.turn.min(8), TURNS),
    ];
    let c4 = state.flags.get(flag::OCTAVE_OFFSET) == Some(&1);
    let key = |param: usize, caption: &'static str| Spec {
        count: 128,
        name: Box::new(move |k| crate::ui::keyboard::key_name(k as u8, true, c4)),
        menu: Some(NO_MENU),
        ..names(param, caption, &[""])
    };
    let number = |param: usize, caption: &'static str, count: usize| Spec {
        count,
        name: Box::new(|k| k.to_string()),
        menu: Some(NO_MENU),
        ..names(param, caption, &[""])
    };
    let specs = [
        key(0, "LOW"),
        key(1, "HIGH"),
        key(2, "ROOT"),
        number(3, "FADE", FADES),
        number(4, "SOFT", 128),
        number(5, "HARD", 128),
        Spec {
            name: Box::new(|k| match k {
                0 => "ALWAYS".to_owned(),
                k => k.to_string(),
            }),
            ..number(6, "TURN", TURNS)
        },
    ];
    let changed = scrub_row(ui, cx, id, rect, &mut hand, true, &specs);
    let Some(z) = set.get_mut(k).filter(|_| !changed.is_empty()) else {
        return Vec::new();
    };
    let v = |i: usize, most: usize| s::item(hand.params[i], most) as u8;
    for i in changed {
        match i {
            0 => z.keys[0] = v(0, 128).min(z.keys[1]),
            1 => z.keys[1] = v(1, 128).max(z.keys[0]),
            2 => z.root = v(2, 128),
            3 => z.fade = v(3, FADES),
            4 => z.hits[0] = v(4, 128).min(z.hits[1]),
            5 => z.hits[1] = v(5, 128).max(z.hits[0]),
            _ => z.turn = v(6, TURNS),
        }
    }
    match store::store(module, &set) {
        true => vec![s::ROOT],
        false => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each knob sets what it shows, and only that.
    #[test]
    fn what_a_knob_sets_is_what_it_shows() {
        let moved = [
            (TUNE, 0.75),
            (GAIN, 0.3),
            (PAN, 0.8),
            (FILTER, 0.2),
            (START, 0.4),
        ];
        for (key, v) in moved {
            let mut z = Zone::default();
            let before = shown(&z);
            apply(&mut z, key, v);
            for ((k, a), (_, b)) in before.into_iter().zip(shown(&z)) {
                let want = if k == key { v } else { a };
                assert!((b - want).abs() < 1e-3, "{key}: {k} shows {b}, not {want}");
            }
        }
        assert_eq!(tune_text(0.5), "0");
        assert_eq!(tune_text(0.5 + 3.25 / 48.0), "+3.25");
    }

    /// The place of a key and the key of a place are the same, and the ends reach to the ends of the keyboard.
    #[test]
    fn the_map_reads_what_it_draws() {
        let field = Rect::from_min_size(pos2(10.0, 10.0), vec2(840.0, 128.0));
        let place = Place {
            field,
            keys: field.translate(vec2(0.0, 130.0)),
        };
        for key in 25..107_u8 {
            assert_eq!(place.key(place.x(i32::from(key)) + 5.0), key);
        }
        assert_eq!((place.key(0.0), place.key(900.0)), (0, 127));
        assert_eq!((place.hit(10.5), place.hit(137.5)), (127, 0));
        assert_eq!(place.zone(&Zone::default()), field);
    }
}
