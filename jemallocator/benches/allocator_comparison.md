<!-- Copyright 2026 TiKV Project Authors. Licensed under Apache-2.0 or MIT. -->

# Allocator benchmarks

## Environment

Measured on 2026-11-29 with vendored TiKV jemalloc `5.4.x` at `27ab18c`. `Allocator` uses `mallocx` and `dallocx(ptr, 0)`. `GlobalAlloc` uses `malloc` or `calloc` for ordinary alignment, `mallocx` for explicit alignment, and `sdallocx` to free. [jemalloc revision](https://github.com/tikv/jemalloc/commit/27ab18cd0c6e61b78bd38b900d106509f257fd72)

| Platform | Host | Page size | Rust / C compiler |
| --- | --- | ---: | --- |
| macOS | Apple M5 Ultra, macOS 27.2.1 arm64 | 16 KiB | Rust 1.102.0-nightly (`8eb778d04`) / Apple Clang 21.0.0 |
| Linux | Ryzen 9 9950X, Arch Linux 7.3.4 x86_64 | 4 KiB | Rust 1.101.0-nightly (`7189d39d9`) / GCC 16.2.1 |

Each host ran both APIs from the same optimized binary over eight rounds with alternating API order. Linux used CPU 4 for single-thread runs and eight physical cores for eight-thread churn. macOS used scheduler-selected cores.

## Takeaways

- For ordinary 32 B and 256 B allocation and release, `Allocator` saved 0.85–1.07 ns on macOS and took 0.70–0.72 ns longer on Linux.
- Both APIs completed all 232–256 B resizes in place. At 8 B alignment, `Allocator` handled growth and shrinkage about 3.2–3.4× as fast on macOS and 5.4–5.6× as fast on Linux.
- Eight-thread churn favored `Allocator` on this Mac. The Linux measurement ranges overlap.

## Selected results

Latency is the median in ns per operation at 8 B alignment unless noted. Resize timing covers the resize loop. Values are `Allocator / GlobalAlloc`.

| Operation | macOS | Linux |
| --- | ---: | ---: |
| 32 B allocate and release | 3.72 / 4.79 | 2.73 / 2.01 |
| 256 B allocate and release | 3.85 / 4.70 | 2.83 / 2.13 |
| 32 B zeroed allocate and release | 7.62 / 7.31 | 5.42 / 3.94 |
| 64 B allocate and release, 64 B aligned | 6.12 / 7.88 | 10.59 / 8.01 |
| 64 → 128 B grow, moved | 10.56 / 13.10 | 10.96 / 16.28 |
| 232 → 256 B grow, in place | 2.63 / 8.86 | 1.75 / 9.74 |
| 256 → 232 B shrink, in place | 2.85 / 9.06 | 1.80 / 9.80 |
| 256 → 304 KiB grow, reserved tail | 66.35 / 61.04 | 99.74 / 92.88 |

Mixed allocation churn is measured in millions of replacements per second. Each thread makes 500,000 replacements across 256 live slots, using sizes from 24 B to 16 KiB. Timing spans the first worker start to the last worker finish before cleanup.

| Platform | Threads | Allocator median (range) | GlobalAlloc median (range) |
| --- | ---: | ---: | ---: |
| macOS | 1 | 57.08 (56.61–58.21) | 44.61 (43.75–45.38) |
| macOS | 8 | 381.32 (373.27–389.11) | 306.28 (303.03–311.53) |
| Linux | 1 | 24.09 (24.01–24.15) | 22.79 (22.55–22.88) |
| Linux | 8 | 168.46 (107.19–173.46) | 116.79 (109.95–161.58) |

## Reproduce

Run the [comparison benchmark](allocator_compare.rs) with `allocator` or `global` and one of `micro`, `churn-1`, or `churn-8`.

```sh
cargo bench -p tikv-jemallocator --features compare_bench --bench allocator_compare -- allocator micro
```
