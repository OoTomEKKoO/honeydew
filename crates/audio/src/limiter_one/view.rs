//! What Limiter One's window shows: how loud it was and how much was taken off over the last seconds, and what AUTO found.

use super::LimiterOneState;

/// The columns of the window, and how long each is, s.
pub const COLUMNS: usize = 200;
pub const COLUMN: f32 = 0.05;
/// What stands before the two rows of columns.
const HEAD: usize = 7;
pub const LEN: usize = HEAD + 2 * COLUMNS;

/// Nothing to hear, LUFS.
pub const QUIET: f32 = -70.0;

/// The next column, then LUFS now, dB taken off now, how often it was over 0 dB, whether AUTO is at work, its drive in dB
/// and the loudest it heard.
pub(crate) struct Eye {
    period: f32,
    count: f32,
    held: f32,
    /// Frames until a new peak over 0 dB counts as another one.
    over: u32,
    rest: u32,
}

impl Eye {
    pub(crate) fn new(fs: f32) -> Self {
        Self {
            period: fs * COLUMN,
            count: 0.0,
            held: 0.0,
            over: 0,
            rest: (fs * 0.05) as u32,
        }
    }

    pub(crate) fn reset(&mut self, slab: &mut [f32]) {
        (self.count, self.held, self.over) = (0.0, 0.0, 0);
        slab[1] = QUIET;
        slab[HEAD..HEAD + COLUMNS].fill(QUIET);
    }

    pub(crate) fn frame(&mut self, slab: &mut [f32], out: (f32, f32), state: &LimiterOneState) {
        self.held = self.held.max(state.held);
        if out.0.abs().max(out.1.abs()) > 1.0 {
            if self.over == 0 {
                slab[3] += 1.0;
            }
            self.over = self.rest;
        }
        self.over = self.over.saturating_sub(1);
        self.count += 1.0;
        if self.count < self.period {
            return;
        }
        self.count -= self.period;
        let at = slab[0] as usize % COLUMNS;
        (slab[1], slab[2]) = (state.loudness(), self.held);
        slab[HEAD + at] = slab[1];
        slab[HEAD + COLUMNS + at] = self.held;
        slab[0] = ((at + 1) % COLUMNS) as f32;
        self.held = 0.0;
        let found = state.found();
        slab[4] = f32::from(found.is_some());
        (slab[5], slab[6]) = found.unwrap_or_default();
    }
}

/// The window's numbers, and its columns from the oldest on: LUFS and dB taken off.
pub struct Seen<'a> {
    slab: &'a [f32],
    pub loud: f32,
    pub held: f32,
    pub clips: u32,
    /// AUTO's drive in dB and the loudest it heard.
    pub found: Option<(f32, f32)>,
}

pub fn seen(slab: &[f32]) -> Option<Seen<'_>> {
    (slab.len() == LEN).then(|| Seen {
        slab,
        loud: slab[1],
        held: slab[2],
        clips: slab[3] as u32,
        found: (slab[4] > 0.5).then_some((slab[5], slab[6])),
    })
}

impl Seen<'_> {
    pub fn column(&self, k: usize) -> (f32, f32) {
        let at = HEAD + (self.slab[0] as usize + k) % COLUMNS;
        (self.slab[at], self.slab[at + COLUMNS])
    }
}
