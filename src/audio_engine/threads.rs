//! The threads that make the sound, by their system ids (a Honeydew change, 1.1.): Android is told them, so that it gives
//! them as much of the processor as they need (`HoneydewActivity.Tempo`).

use std::cell::Cell;
use std::sync::atomic::{AtomicI32, Ordering};

/// The callback's and the rack workers'; 0 where there is none.
static THREADS: [AtomicI32; 6] = [const { AtomicI32::new(0) }; 6];

/// The thread this is called on is one of them. Nothing waits or allocates, and only a thread's first call does anything.
pub(super) fn here() {
    thread_local! {
        static KNOWN: Cell<bool> = const { Cell::new(false) };
    }
    if KNOWN.get() {
        return;
    }
    KNOWN.set(true);
    // SAFETY: a plain system call about the calling thread.
    let id = unsafe { libc::gettid() };
    // A new callback thread takes the place of one that is gone.
    if let Some(place) = THREADS.iter().find(|t| !there(t.load(Ordering::Acquire))) {
        place.store(id, Ordering::Release);
    }
}

/// Whether the thread `id` of this app is still there.
fn there(id: i32) -> bool {
    // SAFETY: signal 0 sends nothing, it only asks.
    id != 0 && unsafe { libc::syscall(libc::SYS_tgkill, libc::getpid(), id, 0) } == 0
}

/// Their ids.
pub(crate) fn ids() -> Vec<i32> {
    let ids = THREADS.iter().map(|t| t.load(Ordering::Acquire));
    ids.filter(|&id| there(id)).collect()
}
