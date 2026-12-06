extern crate std;

#[path = "mallctl.rs"]
mod mallctl;

pub fn first_extent_size() -> usize {
    // SAFETY: arenas.lextent.0.size returns a size_t.
    unsafe { mallctl::read(b"arenas.lextent.0.size\0") }
}

pub fn last_slab_size() -> usize {
    // SAFETY: arenas.nbins returns an unsigned, and arenas.bin.<i>.size a size_t.
    let nbins: libc::c_uint = unsafe { mallctl::read(b"arenas.nbins\0") };
    let last_bin = std::format!("arenas.bin.{}.size\0", nbins - 1);
    unsafe { mallctl::read(last_bin.as_bytes()) }
}
