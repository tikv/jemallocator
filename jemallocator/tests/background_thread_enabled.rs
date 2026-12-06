//! Check that Jemalloc reads the executable's malloc_conf at startup.
#![cfg(feature = "background_threads_runtime_support")]
// jemalloc reads malloc_conf before the test harness starts, so gate its exports too.
#![cfg(not(windows))]

#[path = "support/mallctl.rs"]
mod mallctl;

use tikv_jemallocator::Jemalloc;

#[global_allocator]
static A: Jemalloc = Jemalloc;

#[cfg(target_vendor = "apple")]
const CONFIG: &[u8] = b"dirty_decay_ms:1234\0";
#[cfg(not(target_vendor = "apple"))]
const CONFIG: &[u8] = b"background_thread:true\0";

// SAFETY: the NUL-terminated byte string has static storage and c_char alignment.
const CONF: &libc::c_char = unsafe { &*CONFIG.as_ptr().cast() };

// The linked jemalloc reads one of these two symbols before the test runs.
// Its prefix can be selected by jemalloc-sys independently of this crate's features.
#[export_name = "_rjem_malloc_conf"]
static PREFIXED_MALLOC_CONF: Option<&libc::c_char> = Some(CONF);
#[export_name = "malloc_conf"]
static MALLOC_CONF: Option<&libc::c_char> = Some(CONF);

#[cfg(not(target_vendor = "apple"))]
#[test]
fn background_threads_enabled() {
    // SAFETY: opt.background_thread returns a jemalloc C boolean.
    let enabled: tikv_jemalloc_sys::c_bool = unsafe { mallctl::read(b"opt.background_thread\0") };
    assert_ne!(enabled, tikv_jemalloc_sys::c_bool::from(false));
}

#[cfg(target_vendor = "apple")]
#[test]
fn dirty_decay_ms_from_symbol() {
    // SAFETY: opt.dirty_decay_ms returns a signed pointer-sized integer (ssize_t).
    let decay_ms: isize = unsafe { mallctl::read(b"opt.dirty_decay_ms\0") };
    assert_eq!(decay_ms, 1234);
}
