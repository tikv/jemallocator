# 0.8.0 - Unreleased

- Raise the minimum supported Rust version to 1.72 (#201). The optional
  `alloc_trait` feature implements `core::alloc::Allocator` on Rust 1.100
  and later (#188).
- Update bundled jemalloc to 5.4.0 (#185). The bundled fork includes fast paths
  for `mallocx` and `dallocx`. Honor the target's allocation alignment and
  custom jemalloc quantum settings (#188). In 5.4.0, `malloc_conf` silently
  ignores [seven retired tcache settings](https://github.com/tikv/jemalloc/blob/27ab18cd0c6e61b78bd38b900d106509f257fd72/ChangeLog#L33-L41),
  including `tcache_nslots_small_max`, and their `opt.*` queries return `ENOENT`.
- Build bundled jemalloc at optimization level 3 when Cargo selects level 0
  and the `debug` feature is disabled (#204).
- Omit debug information from bundled jemalloc on GCC and Clang when the
  Cargo profile disables it. Explicit `CFLAGS` take precedence (#204, #205).
- Use prefixed symbols on AIX (#197), fix static linking on RISC-V (#180),
  and skip the background-thread default on unsupported targets (#191).
- Document NetBSD support (#204).
- Match jemalloc's C boolean ABI on Windows (#202).
- In `tikv-jemalloc-ctl`, constructing typed names and MIBs from raw input
  requires `unsafe`. `Name::new` returns a `Result`, and `Name::mib()`
  determines the MIB length from the key. Raw string reads and updates
  return `&CStr`, and raw string writes require `unsafe` (#201). Built-in
  `name()` returns `&CStr` (#203).
- Add `thread::tcache_enabled` to control the calling thread's cache (#194).
- Reading cached thread counters with `ThreadLocal::get` requires `unsafe`.
  Statistics printing requires `use_std`. Use the unsafe
  `stats_print_with_environment` for full output and enable `stats` for
  runtime metrics (#201).
- Expose pinned allocation flags and `stats::pinned` (#187), profiling controls
  and experimental profiling hooks (#172). Resetting profiling with
  `prof_reset` requires `unsafe` (#201).
- Remove the `paste` dependency (#189).

# jemalloc-sys 0.7.1 - 2026-05-25

- Repackage `tikv-jemalloc-sys` with the correct jemalloc 5.3.1 submodule.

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
