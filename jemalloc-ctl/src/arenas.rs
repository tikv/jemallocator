//! Arena operations.

option! {
    narenas narenas_mib[ name: b"arenas.narenas\0" ] => libc::c_uint |
    ops: r |
    test: narenas_read_test |
    docs:
    /// Current limit on the number of arenas.
    ///
    /// # Examples
    ///
    /// ```
    /// #
    /// # #[global_allocator]
    /// # static ALLOC: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;
    /// #
    /// # fn main() {
    /// use tikv_jemalloc_ctl::arenas;
    /// println!("number of arenas: {}", arenas::narenas::read().unwrap());
    ///
    /// let arenas_mib = arenas::narenas::mib().unwrap();
    /// println!("number of arenas: {}", arenas_mib.read().unwrap());
    /// # }
    /// ```
    mib_docs: /// See [`narenas`].
}

#[cfg(test)]
mod tests {
    use super::narenas;
    use crate::{raw, Mib};

    #[test]
    fn mib_exposes_only_written_indices() {
        let name = narenas::NAME;
        let mib = name.mib().unwrap();
        let mut expected = [0; 2];
        raw::name_to_mib(name.as_bytes(), &mut expected).unwrap();
        assert_eq!(mib.as_ref(), &expected);
        assert_eq!(mib[1], expected[1]);

        // SAFETY: The indices were obtained above for the same key and type.
        let restored = unsafe { Mib::from_raw(&expected) }.unwrap();
        assert_eq!(mib, restored);

        // SAFETY: arenas.nbins returns the number of bin size classes as an unsigned.
        let nbins: libc::c_uint =
            unsafe { raw::read(b"arenas.nbins\0") }.unwrap();
        assert!(nbins > 0);
    }
}
