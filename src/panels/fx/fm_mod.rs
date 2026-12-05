//! The FM Mod's card: AMOUNT as the big knob at the left, and beside it two rows of four controls (Mod Level, Velocity,
//! Key Track and the Anti-Alias menu; then the Amount's Attack and Decay and, under the AA menu, the Amount multiplier). Laid out by the owner from
//! preview pictures (`src/ui/snapshot.rs`).

use honeydew_audio::fm_mod as f;

use crate::metrics::FontSize;
use crate::panels::Ink;
use crate::panels::build::*;

/// The card's height in U: the two rows, a little air above, and the card's header and bottom edge.
pub const HEIGHT: f32 = 6.6;
/// One row of small controls, in U.
const ROW: f32 = 2.1;
/// The gap above the controls: with the lower row a tick down it centres the group in the card.
const AIR: f32 = 0.3;
/// The lower row's offset from the upper one, in U.
const LOWER_ROW_DROP: f32 = 0.25;

/// A knob with its caption in capitals in the muted text colour (the Wavetable Osc's look), the ring in the channel's.
fn caption(id: u32, label: &'static str, param: usize) -> Part {
    knob(id, label)
        .p(param)
        .label_ink(Ink::TextMuted)
        .font(FontSize::Pt10)
}

pub(in crate::panels) fn panel() -> Panel {
    Panel::new(vstack([
        spacer(20).h(Size::U(AIR)),
        hstack([
            caption(3, "AMOUNT", f::AMOUNT)
                .w(Size::U(4.2))
                .margins(0.2, 0.3, 0.2, 0.3),
            vstack([
                hstack([
                    caption(1, "MOD LEVEL", f::MOD_LEVEL),
                    caption(2, "VELOCITY", f::VELOCITY),
                    caption(4, "KEY TRACK", f::KEY_TRACK),
                    spinner(5, "AA")
                        .p(f::ALIAS)
                        .label_ink(Ink::TextMuted)
                        .compact()
                        .margins(0.6, 0.1, 0.1, 0.1),
                ])
                .h(Size::U(ROW)),
                hstack([
                    caption(6, "ATTACK", f::ATTACK),
                    caption(7, "DECAY", f::DECAY),
                    spacer(10),
                    spinner(8, "MUL")
                        .p(f::MULTIPLIER)
                        .label_ink(Ink::TextMuted)
                        .compact()
                        .margins(0.6, 0.1, 0.1, 0.1),
                ])
                .h(Size::U(ROW))
                .margins(LOWER_ROW_DROP, 0.0, 0.0, 0.0),
            ]),
        ]),
    ]))
}
