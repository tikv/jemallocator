# Unreleased

- `tikv-jemalloc-ctl` adds `thread::tcache_enabled`.
- `tikv-jemalloc-sys` now uses prefixed symbols on AIX.
- On Windows, bundled jemalloc keeps the `_rjem_` prefix when either allocator
  override feature is enabled. DLLs can import `malloc` and `free` from the CRT.
  Windows builds now link the installed static archive `jemalloc_s.lib` directly.
- `tikv-jemalloc-ctl` exposes `Error::NOT_FOUND` for unavailable controls,
  including the background-thread controls on Apple and Windows.
- `tikv-jemallocator` replaces the legacy `Alloc` trait behind `alloc_trait`
  with `core::alloc::Allocator` on Rust 1.100 or later. It supports zero-sized
  layouts, reuses blocks for compatible same-class resizes, and attempts
  in-place resizing across extent size classes. Failed growth preserves the
  original block. See the
  [macOS and Linux benchmark results](jemallocator/benches/allocator_comparison.md).
- `tikv-jemalloc-sys` vendors TiKV jemalloc `5.4.x`, including the `mallocx` and
  `dallocx` fast paths. Rust derives the default allocation alignment from the
  target quantum and accepts overrides for custom builds. Cargo `links`
  overrides can set `JEMALLOC_LG_QUANTUM` using `rustc-env`.
- Raise the minimum supported Rust version to 1.72.0.
- `tikv-jemalloc-ctl` adds typed mallctl names and MIBs and tightens input
  validation. Custom handles require `unsafe` and `Name::new` returns a
  `Result`. Typed handles support `&'static CStr` as a value type. Raw
  string reads and updates return `&CStr`. `Name::mib()` infers the MIB
  length from the allocator's lookup.
- Built-in mallctl keys return `&CStr` from `name()`. Use the key's `read()`
  or `mib()` for typed access, and `to_bytes_with_nul()` for the original
  NUL-terminated bytes.
- Raw string writes, `ThreadLocal::get`, and `profiling::prof_reset` now
  require `unsafe`. `prof_reset` caps the sampling setting at a safe limit.
- The stats printing APIs require `use_std`. `stats_print` omits general
  configuration. Use the unsafe `stats_print_with_environment` for full
  output. Runtime metrics require `stats` with the bundled jemalloc.
- tikv-jemalloc-sys: the `background_threads` feature no longer puts
  `background_thread:true` into the default `malloc_conf` on targets that
  don't support background threads, which now include Apple targets. jemalloc
  rejected the option there, its initialization never completed, and every
  allocation took a global lock.
- tikv-jemalloc-sys: expose the jemalloc 5.4.0 extent-allocation hook flags
  `EXTENT_ALLOC_FLAG_PINNED` and `EXTENT_ALLOC_FLAG_MASK`, documenting the
  low-bit protocol of the pointer returned from `extent_alloc_t` hooks.
- tikv-jemalloc-ctl: expose the `stats.pinned` mallctl added in jemalloc 5.4.0
  via `stats::pinned`.
- Remove the dependency on the unmaintained `paste` crate:
  - `tikv-jemalloc-ctl`: key-generation macros take the companion MIB type
    name explicitly.
  - the nightly-gated allocator benchmarks now use std's own
    successor mechanism, the unstable `macro_metavar_expr_concat`
    feature (`${ concat(prefix, $size, suffix) }`), replacing both
    `paste` and any in-repo replacement crate.
- jemalloc-ctl: expose `prof.active`, `prof.lg_sample`, and `prof.reset` via
  `profiling::{prof_active, lg_sample, prof_reset}`
- jemalloc-ctl: expose jemalloc's experimental sample hooks under the
  `profiling` feature (`set_prof_sample_hook`, `set_prof_sample_free_hook`,
  `set_prof_backtrace_hook`, `noop_prof_backtrace_hook`, and the `Prof*Hook`
  types)

# 0.7.0 - 2026-05-25

- Reverse order of MAKEFLAGS priority (#152)
- Define ALIGNOF_MAX_ALIGN_T for riscv32 (#153)
- Remove build directory once build of `jemalloc-sys` finishes (#119)
- Fix cross-compile for tier-3 riscv64a23 target (#141)
- sys: support *-windows-gnullvm targets (#150)
- Propagate LDFLAGS, if present (#155)
- jemalloc-ctl: fix invalid update implementation
- add new free ffi
- Update jemalloc to 5.3.1 (#161)
- Add profiling_libunwind feature (#159)
- passthrough cc env/args using native cc features (#158)

# 0.6.1 - 2025-10-15

- Fix compiler and clippy warnings (#105)
- Add feature `disable_cache_oblivious` to jemallocator re-exports (#104)
- Document `JEMALLOC_OVERRIDE` (#107)
- Harden `strerror_r` function detection (#117)
- Respect jobserver set by Cargo (#120)
- Make unprefixed consistently override the system allocator (#109)
  - Adds new Cargo feature `override_allocator_on_supported_platforms`.
- `cat` the entire `config.log` (#142)

# 0.6.0 - 2024-07-14

- Fix build on riscv64gc-unknown-linux-musl (#67) (#75)
- Allow jemalloc-sys to be the default allocator on musl linux (#70)
- Add Chimera Linux to gmake targets (#73)
- Add profiling options to jemalloc-ctl (#74)
- Fix jemalloc version not shown in API (#77)
- Fix jemalloc stats is still enabled when stats feature is disabled (#82)
- Fix duplicated symbol when build and link on aarch64-linux-android (#83)
- Revise CI runner platform on macOS (#86)
- Allow setting per-target env (#91)
- Remove outdated clippy allows (#94)
- Set MSRV to 1.71.0 (#95)

Note since 0.6.0, if you want to use jemalloc stats, you have to enable the
feature explicitly.

# 0.5.4 - 2023-07-22

- Add disable_initial_exec_tls feature for jemalloc-ctl (#59)
- Fix definition of `c_bool` for non-MSVC targets (#54)
- Add `disable_cache_oblivious` feature (#51)
- Add loongarch64 support (#42)

# jemalloc-sys 0.5.3 - 2023-02-03

- Remove fs-extra dependency (#47)

# jemalloc-sys 0.5.2 - 2022-09-29

- Fix build on riscv64gc-unknown-linux-gnu (#40)

# jemalloc-sys 0.5.1 - 2022-06-22

- Backport support for NetBSD (#31)
- Watch environment variable change in build script (#31)

# 0.5.0 - 2022-05-19

- Update jemalloc to 5.3.0 (#23)

# 0.4.3 - 2022-02-21

- Added riscv64 support (#14)

# 0.4.2 - 2021-08-09

- Fixed prof not working under certain condition (#9) (#12)
- Updated paste to 1 (#11)

# 0.4.1 - 2020-11-16

- Updated jemalloc to fix deadlock during initialization
- Fixed failure of generating docs on release version

# 0.4.0 - 2020-07-21

- Forked from jemallocator master
- Upgraded jemalloc to 5.2.1 (#1)
- Fixed wrong version in generated C header (#1)
- Upgraded project to 2018 edition (#2)
