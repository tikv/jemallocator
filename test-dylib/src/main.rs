//! Test that the symbol address of `malloc` in shared libraries come from
//! the place we'd expect it to.
use std::ffi::{c_int, c_void};

extern "C-unwind" {
    fn dep_uses_malloc(allocator: unsafe extern "C" fn(usize) -> *mut c_void) -> c_int;
    fn dep_malloc(size: libc::size_t) -> *mut c_void;
    fn dep_free(ptr: *mut c_void);
}

fn main() {
    assert_ne!(unsafe { dep_uses_malloc(libc::malloc) }, 0);

    // Check that pointers created with `malloc` in a dylib dependency can be
    // free'd with `free` here, or vice-versa.
    let ptr = unsafe { libc::malloc(10) };
    unsafe { dep_free(ptr) };
    let ptr = unsafe { dep_malloc(10) };
    unsafe { libc::free(ptr) };

    if cfg!(target_os = "aix") {
        assert_eq!(unsafe { dep_uses_malloc(tikv_jemalloc_sys::malloc) }, 0);
        // canonicalize frees a buffer allocated inside libc's realpath.
        std::fs::canonicalize(".").expect("canonicalize the current directory");
    } else if cfg!(feature = "override_allocator_on_supported_platforms") {
        let ptr = unsafe { tikv_jemalloc_sys::malloc(10) };
        unsafe { dep_free(ptr) };
        let ptr = unsafe { tikv_jemalloc_sys::malloc(10) };
        unsafe { libc::free(ptr) };

        let ptr = unsafe { libc::malloc(10) };
        unsafe { tikv_jemalloc_sys::free(ptr) };
        let ptr = unsafe { dep_malloc(10) };
        unsafe { tikv_jemalloc_sys::free(ptr) };
    }
}
