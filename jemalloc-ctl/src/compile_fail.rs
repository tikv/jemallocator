//! Compile-time checks for the public API, included only during doctests.
//!
//! A key can only be read as its declared type.
//!
//! ```compile_fail
//! use tikv_jemalloc_ctl::{Access, Name};
//!
//! let name = unsafe { Name::<u64>::new(b"epoch\0") }.unwrap();
//! let _: bool = name.read().unwrap();
//! ```
//!
//! A built-in option's name cannot be used as a typed write handle.
//!
//! ```compile_fail,E0599
//! use tikv_jemalloc_ctl::{opt::abort, Access};
//!
//! abort::name().write(false).unwrap();
//! ```
//!
//! ```compile_fail,E0599
//! use tikv_jemalloc_ctl::{opt::abort, Access};
//!
//! abort::name().update(false).unwrap();
//! ```
//!
//! ```compile_fail,E0599
//! use tikv_jemalloc_ctl::{opt::abort, Access};
//!
//! abort::name().mib().unwrap().write(false).unwrap();
//! ```
//!
//! Custom key construction requires `unsafe`.
//!
//! ```compile_fail
//! use tikv_jemalloc_ctl::Name;
//!
//! let _ = Name::<u64>::new(b"epoch\0");
//! ```
//!
//! A MIB's indices cannot be changed through safe access.
//!
//! ```compile_fail
//! use tikv_jemalloc_ctl::Name;
//!
//! let name = unsafe { Name::<u64>::new(b"epoch\0") }.unwrap();
//! let mut mib = name.mib().unwrap();
//! mib[0] = 0;
//! ```
//!
//! A generated MIB wrapper's indices are private.
//!
//! ```compile_fail
//! use tikv_jemalloc_ctl::version_mib;
//!
//! let _ = version_mib([0]);
//! ```
//!
//! Reading a cached thread counter pointer requires `unsafe`.
//!
//! ```compile_fail
//! use tikv_jemalloc_ctl::thread::allocatedp;
//!
//! let counter = allocatedp::read().unwrap();
//! let _ = counter.get();
//! ```

#[cfg(feature = "profiling")]
/// Resetting profiling requires `unsafe`.
///
/// ```compile_fail
/// use tikv_jemalloc_ctl::profiling::prof_reset;
///
/// prof_reset(0).unwrap();
/// ```
mod profiling {}

#[cfg(feature = "use_std")]
/// Printing allocator statistics with environment data requires `unsafe`.
///
/// ```compile_fail
/// use tikv_jemalloc_ctl::stats_print::{stats_print_with_environment, Options};
///
/// stats_print_with_environment(Vec::new(), Options::default()).unwrap();
/// ```
mod stats_print {}
