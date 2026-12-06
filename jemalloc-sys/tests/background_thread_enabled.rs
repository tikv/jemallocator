//! Test enabling / disabling background threads at run-time if the
//! library was compiled with background thread run-time support.
#![cfg(feature = "background_threads_runtime_support")]

union U {
    x: &'static u8,
    y: &'static libc::c_char,
}

// Even if background threads are not enabled at run-time by default
// at configuration time, this enables them.
#[allow(non_upper_case_globals)]
#[cfg_attr(prefixed, export_name = "_rjem_malloc_conf")]
#[cfg_attr(not(prefixed), no_mangle)]
pub static malloc_conf: Option<&'static libc::c_char> = Some(unsafe {
    U {
        x: &b"background_thread:true\0"[0],
    }
    .y
});

#[test]
fn background_threads_enabled() {
    let mut enabled = tikv_jemalloc_sys::c_bool::from(false);
    let mut len = std::mem::size_of_val(&enabled);
    // SAFETY: opt.background_thread writes one jemalloc C boolean.
    let status = unsafe {
        tikv_jemalloc_sys::mallctl(
            b"opt.background_thread\0".as_ptr().cast(),
            std::ptr::addr_of_mut!(enabled).cast(),
            &mut len,
            std::ptr::null_mut(),
            0,
        )
    };
    assert_eq!(status, 0);
    assert_eq!(len, std::mem::size_of_val(&enabled));
    assert_ne!(enabled, tikv_jemalloc_sys::c_bool::from(false));
}
