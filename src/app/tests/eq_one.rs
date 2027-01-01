//! The equalizer every track has: its window in the mixer, the card it opens, and that the rack does not show it.
use super::audio_tools::picture;
use super::pictures::{rig, song};
use super::*;
use crate::ui::mixer::housed::EQ_WINDOW;
use honeydew_audio::eq_one as e;

fn settle(r: &mut Rig) {
    (0..40).for_each(|_| r.frame(vec![]));
}

fn window(r: &Rig, track: usize) -> egui::Rect {
    let mut all = r.app.slots.mixer.placed.iter();
    all.find(|p| p.0 == (track, EQ_WINDOW))
        .expect("its window")
        .1
}

fn texts(r: &Rig) -> Vec<String> {
    let text = |s: &egui::epaint::ClippedShape| match &s.shape {
        egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
        _ => None,
    };
    r.out.shapes.iter().filter_map(text).collect()
}

fn text_at(r: &Rig, text: &str) -> egui::Pos2 {
    let found = r.out.shapes.iter().rev().find_map(|s| match &s.shape {
        egui::Shape::Text(t) if t.galley.text() == text => Some(t.visual_bounding_rect().center()),
        _ => None,
    });
    found.unwrap_or_else(|| panic!("{text} is not drawn"))
}

#[test]
fn a_tap_on_its_window_opens_a_tracks_own_equalizer() {
    let mut r = rig();
    song(&mut r);
    let shown = r.app.song.channels[2].rack.modules.len();
    r.app.navigate(Nav::Show(View::Mixer));
    settle(&mut r);
    picture(&mut r, "app_mixer_eqs");
    assert!(r.app.song.channels[2].rack.own_eq().is_none());

    r.click(window(&r, 2).center());
    settle(&mut r);
    assert_eq!(r.app.nav.overlays, [Overlay::Rack(2)]);
    let rack = &r.app.song.channels[2].rack;
    assert_eq!((rack.shown().len(), rack.modules.len()), (shown, shown + 1));
    let card = texts(&r);
    assert!(card.iter().any(|t| t == "SAME LEVEL"), "{card:?}");
    assert!(!card.iter().any(|t| t == "Add Module"));
    // Its points move it, and nothing else of the rack.
    // In the window over the scale, where the fourth stands.
    let point = text_at(&r, "2K") - vec2(0.0, 2.0 * U);
    r.press(point);
    for k in 1..=10 {
        r.drag_to(point + vec2(0.0, 4.0 * k as f32));
    }
    r.release(point + vec2(0.0, 40.0));
    settle(&mut r);
    let eq = r.app.song.channels[2].rack.own_eq().unwrap();
    assert!(eq.params[e::band(3, e::GAIN)] < 0.45);
    picture(&mut r, "app_mixer_eq");

    // Another track's, with a tap on its window over the card, if it is in sight; the rack opened as ever has all cards.
    r.app.navigate(Nav::Close);
    settle(&mut r);
    r.app.navigate(Nav::Open(Overlay::Rack(2)));
    settle(&mut r);
    assert!(!texts(&r).iter().any(|t| t == "SAME LEVEL"));
    let rack = &r.app.song.channels[2].rack;
    assert_eq!(rack.modules.len(), shown + 1);
    assert!(
        rack.own_eq()
            .is_some_and(|eq| eq.params[e::band(3, e::GAIN)] < 0.45)
    );
}

/// The mixer while the song plays: each window shows its track's sound and its own curve.
#[test]
fn the_mixers_windows_show_what_plays() {
    use honeydew_audio::device::{ModuleKey, ModuleMeter};
    let mut r = rig();
    song(&mut r);
    let mut meters = Vec::new();
    let context = honeydew_audio::ProcessContext {
        sample_rate: 48_000.0,
        tempo_bpm: 120.0,
        start_beat: 0.0,
        playing: true,
    };
    for (i, channel) in r.app.song.channels.iter_mut().enumerate() {
        let (id, _) = channel.rack.open_eq();
        let params = &mut channel.rack.modules.last_mut().unwrap().params;
        params[e::band(e::LOW_CUT, e::ON)] = f32::from(u8::from(i == 2));
        params[e::band(2, e::GAIN)] = e::gain_value(-3.0 * i as f32);
        params[e::band(4, e::GAIN)] = e::gain_value(2.5 * i as f32);
        params[0] = f32::from(u8::from(i != 3));
        let mut effect = honeydew_audio::AudioEffect::new(e::EQ_ONE, 48_000.0).unwrap();
        for (k, v) in params.iter().enumerate() {
            effect.set_parameter(k, *v).unwrap();
        }
        for block in 0..40 {
            honeydew_audio::filter::view::look();
            let saw = |t: usize| (((block * 800 + t) * (i + 1)) as f32 * 60.0 / 48_000.0).fract();
            let mut left: Vec<f32> = (0..800).map(|t| 0.5 * saw(t) - 0.25).collect();
            let mut right = left.clone();
            effect.process(&mut left, &mut right, context).unwrap();
        }
        meters.push(ModuleMeter {
            key: ModuleKey {
                channel: i,
                instance_id: id,
            },
            value: Default::default(),
            analysis: effect.analysis().to_vec(),
        });
    }
    r.app.song_edited(SongEdit::Final, 0);
    r.rec.0.borrow_mut().meters = meters;
    r.app.navigate(Nav::Show(View::Mixer));
    r.click(egui::pos2(600.0, 1500.0));
    settle(&mut r);
    picture(&mut r, "app_mixer_eqs_playing");
}
