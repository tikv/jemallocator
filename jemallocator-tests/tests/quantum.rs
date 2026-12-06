#[test]
fn malloc_alignment_matches_configured_quantum() {
    // SAFETY: arenas.quantum returns a size_t.
    let quantum: usize = unsafe { tikv_jemalloc_ctl::raw::read(b"arenas.quantum\0") }.unwrap();
    assert!(tikv_jemalloc_sys::MALLOC_ALIGNMENT <= quantum);
    if let Ok(expected) = std::env::var("JEMALLOC_SYS_TEST_EXPECT_QUANTUM") {
        assert_eq!(quantum, expected.parse::<usize>().unwrap());
    }
    if let Ok(expected) = std::env::var("JEMALLOC_SYS_TEST_EXPECT_ALIGNMENT") {
        assert_eq!(
            tikv_jemalloc_sys::MALLOC_ALIGNMENT,
            expected.parse::<usize>().unwrap()
        );
    }
}
