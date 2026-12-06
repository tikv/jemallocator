//! Test background threads run-time default settings.

#[path = "support/mallctl.rs"]
mod mallctl;

use tikv_jemallocator::Jemalloc;

#[global_allocator]
static A: Jemalloc = Jemalloc;

// Returns true if background threads are enabled.
fn background_threads() -> bool {
    // SAFETY: opt.background_thread returns a jemalloc C boolean.
    let enabled: tikv_jemalloc_sys::c_bool = unsafe { mallctl::read(b"opt.background_thread\0") };
    enabled != tikv_jemalloc_sys::c_bool::from(false)
}

#[test]
fn background_threads_runtime_defaults() {
    if !cfg!(feature = "background_threads_runtime_support") {
        // If the crate was compiled without background thread support,
        // then background threads are always disabled at run-time by default:
        assert!(!background_threads());
        return;
    }

    // `background_threads` is ignored on targets in `NO_BG_THREAD_TARGETS`.
    let supported = !cfg!(any(target_vendor = "apple", windows));
    assert_eq!(
        background_threads(),
        cfg!(feature = "background_threads") && supported
    );
}
