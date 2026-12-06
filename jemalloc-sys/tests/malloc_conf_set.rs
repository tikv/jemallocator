use std::{ffi::CStr, mem, ptr};

#[cfg(not(windows))]
#[test]
fn malloc_conf_set_from_symbol() {
    // SAFETY: the NUL-terminated byte string has static storage and c_char alignment.
    #[cfg_attr(prefixed, export_name = "_rjem_malloc_conf")]
    #[cfg_attr(not(prefixed), export_name = "malloc_conf")]
    static MALLOC_CONF: Option<&libc::c_char> =
        Some(unsafe { &*b"stats_print_opts:mdal\0".as_ptr().cast() });

    let config = unsafe { tikv_jemalloc_sys::malloc_conf }.unwrap();
    assert!(ptr::eq(config, MALLOC_CONF.unwrap()));
    assert_stats_print_opts();
}

#[cfg(windows)]
#[test]
fn malloc_conf_set_from_env() {
    const CONFIG: &str = "stats_print_opts:mdal";
    let name = if cfg!(prefixed) {
        "_RJEM_MALLOC_CONF"
    } else {
        "MALLOC_CONF"
    };

    if std::env::var(name).as_deref() == Ok(CONFIG) {
        assert_stats_print_opts();
        return;
    }

    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", stringify!(malloc_conf_set_from_env)])
        .env(name, CONFIG)
        .status()
        .unwrap();
    assert!(status.success(), "child test failed with {}", status);
}

fn assert_stats_print_opts() {
    let mut opts: *const libc::c_char = ptr::null();
    let mut len = mem::size_of_val(&opts);
    // SAFETY: opt.stats_print_opts returns a const char pointer.
    let result = unsafe {
        tikv_jemalloc_sys::mallctl(
            b"opt.stats_print_opts\0".as_ptr().cast(),
            (&mut opts as *mut *const libc::c_char).cast(),
            &mut len,
            ptr::null_mut(),
            0,
        )
    };
    assert_eq!(result, 0);
    assert!(!opts.is_null());
    // SAFETY: a successful read returns jemalloc's NUL-terminated options string.
    let opts = unsafe { CStr::from_ptr(opts) }.to_str().unwrap();
    assert!(opts.contains("mdal"), "opt.stats_print_opts = {:?}", opts);
}
