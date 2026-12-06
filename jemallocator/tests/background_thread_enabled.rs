//! Check that Jemalloc reads the executable's malloc_conf at startup.
//! This override is independent of jemalloc-sys's build-time defaults.
//! `opt.background_thread` reports the requested value. On builds without
//! background thread support, jemalloc can report that value even though
//! background thread initialization fails.
#![cfg(feature = "background_threads_runtime_support")]

#[path = "support/mallctl.rs"]
mod mallctl;

use tikv_jemallocator::Jemalloc;

#[global_allocator]
static A: Jemalloc = Jemalloc;

// SAFETY: the NUL-terminated byte string has static storage and c_char alignment.
const CONF: &libc::c_char = unsafe { &*b"background_thread:true\0".as_ptr().cast() };

// The linked jemalloc reads one of these two symbols before the test runs.
// Its prefix can be selected by jemalloc-sys independently of this crate's features.
#[export_name = "_rjem_malloc_conf"]
static PREFIXED_MALLOC_CONF: Option<&libc::c_char> = Some(CONF);
#[export_name = "malloc_conf"]
static MALLOC_CONF: Option<&libc::c_char> = Some(CONF);

#[test]
fn background_threads_enabled() {
    // SAFETY: opt.background_thread returns a jemalloc C boolean.
    let enabled: tikv_jemalloc_sys::c_bool = unsafe { mallctl::read(b"opt.background_thread\0") };
    assert_ne!(enabled, tikv_jemalloc_sys::c_bool::from(false));
}
