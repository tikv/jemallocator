use tikv_jemalloc_ctl::opt;

#[global_allocator]
static ALLOC: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

#[test]
fn read_boolean_option_by_name_and_mib() {
    let abort = opt::abort::read().unwrap();
    assert_eq!(opt::abort::mib().unwrap().read().unwrap(), abort);
    let name: &'static core::ffi::CStr = opt::abort::name();
    assert_eq!(name.to_bytes_with_nul(), b"opt.abort\0");
}

#[cfg(feature = "profiling")]
#[test]
fn roundtrip_prof_active_by_name_and_mib() {
    use tikv_jemalloc_ctl::{profiling, Access, Name};

    // Enabling prof.active requires profiling to be active at startup.
    if !profiling::prof::read().unwrap() {
        return;
    }
    // SAFETY: prof.active reads and updates a synchronized C boolean.
    let name = unsafe { Name::<bool>::new(b"prof.active\0") }.unwrap();
    let mib = name.mib().unwrap();
    let initial = name.read().unwrap();

    name.write(!initial).unwrap();
    assert_eq!(mib.read().unwrap(), !initial);
    assert_eq!(name.update(initial).unwrap(), !initial);
    assert_eq!(mib.update(!initial).unwrap(), initial);
    assert_eq!(name.read().unwrap(), !initial);
    mib.write(initial).unwrap();
    assert_eq!(name.read().unwrap(), initial);
}
