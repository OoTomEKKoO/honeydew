//! What a track and a module cost: the time the audio thread spends on each, for SETTINGS' performance page (owner,
//! 29.12.: which one eats the battery). Two reads of the clock around each module, nothing else.

/// How often the renderer turns the time spent into a load, s.
pub const EVERY_S: f32 = 0.25;

/// A moment before some work. The web has no clock on its audio thread, and measures nothing.
#[derive(Clone, Copy)]
pub struct Begun(#[cfg(not(target_arch = "wasm32"))] std::time::Instant);

#[inline]
pub fn begin() -> Begun {
    Begun(
        #[cfg(not(target_arch = "wasm32"))]
        std::time::Instant::now(),
    )
}

/// The seconds spent on something since they were last taken.
#[derive(Clone, Copy, Debug, Default)]
pub struct Cost(f32);

impl Cost {
    /// The work begun at `_begun` ends now.
    #[inline]
    pub fn add(&mut self, _begun: Begun) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.0 += _begun.0.elapsed().as_secs_f32();
        }
    }

    pub fn take(&mut self) -> f32 {
        std::mem::take(&mut self.0)
    }
}
