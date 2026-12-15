//! The CPU work ported from VODKA 0.5.0 as one A/B switch, for measuring it in one run:
//! `LARP_VODKA_CPU_ALTERNATE=<n>` turns it off and on every `n` frame-rate windows (the
//! frame-rate line's), and the line after the frame-rate line says which the finished window
//! used ([`window`]): "vodka cpu window: new" or "old". Each part keeps its own switch
//! (`LARP_COPY_AVX2`, `LARP_BYTE_VIEWS`, `LARP_USED_LATELY`, `LARP_STRIPE_PARK`); this one
//! only takes them all off for the "old" windows. The host copies read with no lock
//! (`resource::hosted`) are not switched: that is how they are kept.
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

static ON: AtomicBool = AtomicBool::new(true);

/// `LARP_VODKA_CPU_ALTERNATE=<n>`: the parts change every `n` frame-rate windows.
fn alternate() -> Option<u64> {
    static N: OnceLock<Option<u64>> = OnceLock::new();
    *N.get_or_init(|| {
        let n = std::env::var("LARP_VODKA_CPU_ALTERNATE").ok().and_then(|v| v.trim().parse::<u64>().ok()).filter(|&n| n >= 1);
        if let Some(n) = n {
            tracing::info!(windows = n, "vodka cpu: on and off by turns (LARP_VODKA_CPU_ALTERNATE)");
        }
        n
    })
}

/// Whether the ported parts run now (always, unless alternating).
#[inline]
pub(crate) fn on() -> bool {
    ON.load(Relaxed)
}

/// After the frame-rate line: which the window used, and the change for the next.
pub(crate) fn window() {
    static WINDOWS: AtomicU64 = AtomicU64::new(0);
    let Some(n) = alternate() else { return };
    let state = on();
    tracing::info!("vodka cpu window: {}", if state { "new" } else { "old" });
    if WINDOWS.fetch_add(1, Relaxed) + 1 >= n {
        WINDOWS.store(0, Relaxed);
        ON.store(!state, Relaxed);
    }
}
