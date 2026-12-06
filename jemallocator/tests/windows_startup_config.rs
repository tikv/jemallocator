//! Check startup configuration with Jemalloc installed as Rust's global allocator.
#![cfg(windows)]

#[path = "support/mallctl.rs"]
mod mallctl;

#[global_allocator]
static A: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

#[test]
fn dirty_decay_ms_from_env() {
    const CHILD: &str = "JEMALLOC_DIRTY_DECAY_TEST_CHILD";
    const CONFIG: &str = "dirty_decay_ms:1234";
    if std::env::var_os(CHILD).is_some() {
        // SAFETY: opt.dirty_decay_ms returns a signed pointer-sized integer (ssize_t).
        let decay_ms: isize = unsafe { mallctl::read(b"opt.dirty_decay_ms\0") };
        assert_eq!(decay_ms, 1234);
        return;
    }

    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", stringify!(dirty_decay_ms_from_env)])
        .env(CHILD, "1")
        .env("_RJEM_MALLOC_CONF", CONFIG)
        .status()
        .unwrap();
    assert!(status.success(), "child test failed with {}", status);
}
