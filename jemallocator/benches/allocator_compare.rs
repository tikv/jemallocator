// Copyright 2026 TiKV Project Authors. Licensed under Apache-2.0 or MIT.

use std::alloc::{Allocator, GlobalAlloc, Layout};
use std::hint::black_box;
use std::ptr::NonNull;
use std::sync::Barrier;
use std::thread;
use std::time::Instant;
use tikv_jemallocator::Jemalloc;

#[global_allocator]
static A: Jemalloc = Jemalloc;

const WARMUP: usize = 4;
const SAMPLES: usize = 25;

#[inline(always)]
fn allocate<const API: bool>(layout: Layout, zeroed: bool) -> NonNull<u8> {
    if API {
        if zeroed {
            A.allocate_zeroed(layout)
        } else {
            A.allocate(layout)
        }
        .unwrap()
        .cast()
    } else {
        let ptr = unsafe {
            if zeroed {
                GlobalAlloc::alloc_zeroed(&A, layout)
            } else {
                GlobalAlloc::alloc(&A, layout)
            }
        };
        NonNull::new(ptr).unwrap()
    }
}

#[inline(always)]
unsafe fn deallocate<const API: bool>(ptr: NonNull<u8>, layout: Layout) {
    unsafe {
        if API {
            A.deallocate(ptr, layout);
        } else {
            GlobalAlloc::dealloc(&A, ptr.as_ptr(), layout);
        }
    }
}

#[inline(always)]
unsafe fn resize<const API: bool, const GROW: bool, const ZEROED: bool>(
    ptr: NonNull<u8>,
    from: Layout,
    to: Layout,
) -> NonNull<u8> {
    unsafe {
        if API {
            if ZEROED {
                A.grow_zeroed(ptr, from, to)
            } else if GROW {
                A.grow(ptr, from, to)
            } else {
                A.shrink(ptr, from, to)
            }
            .unwrap()
            .cast()
        } else {
            let ptr =
                NonNull::new(GlobalAlloc::realloc(&A, ptr.as_ptr(), from, to.size())).unwrap();
            if ZEROED {
                ptr.as_ptr()
                    .add(from.size())
                    .write_bytes(0, to.size() - from.size());
            }
            ptr
        }
    }
}

fn median(samples: &mut [f64; SAMPLES]) -> f64 {
    samples.sort_by(f64::total_cmp);
    samples[SAMPLES / 2]
}

#[inline(never)]
fn roundtrip<const API: bool, const ZEROED: bool>(size: usize, align: usize) {
    const REPEATS: usize = 8192;
    let layout = black_box(Layout::from_size_align(size, align).unwrap());
    let mut samples = [0.0; SAMPLES];
    for sample in 0..WARMUP + SAMPLES {
        let start = Instant::now();
        for _ in 0..REPEATS {
            let ptr = black_box(allocate::<API>(layout, ZEROED));
            // SAFETY: ptr is live and still has its allocation layout.
            unsafe { deallocate::<API>(ptr, layout) };
        }
        if sample >= WARMUP {
            samples[sample - WARMUP] = start.elapsed().as_nanos() as f64 / REPEATS as f64;
        }
    }
    let operation = if ZEROED {
        "alloc_zeroed_free"
    } else {
        "alloc_free"
    };
    println!(
        "{size}B-a{align}\t{operation}\t{:.3}\t-",
        median(&mut samples)
    );
}

#[inline(never)]
fn measure_resize<const API: bool, const GROW: bool, const ZEROED: bool>(
    case: &str,
    small: usize,
    big: usize,
    align: usize,
    reserve_tail: bool,
) {
    const BATCHES: usize = 24;
    let small = Layout::from_size_align(small, align).unwrap();
    let big = Layout::from_size_align(big, align).unwrap();
    let (from, to) = if GROW { (small, big) } else { (big, small) };
    let initial = if reserve_tail { big } else { from };
    let batch_size = if big.size() >= 16 * 1024 { 16 } else { 256 };
    let mut blocks = Vec::with_capacity(batch_size);
    let mut addresses = Vec::with_capacity(batch_size);
    let mut samples = [0.0; SAMPLES];
    let mut moved = 0;

    for sample in 0..WARMUP + SAMPLES {
        let mut elapsed = 0;
        let mut sample_moved = 0;
        for _ in 0..BATCHES {
            blocks.extend((0..batch_size).map(|_| allocate::<API>(initial, false)));
            if reserve_tail {
                for block in &mut blocks {
                    *block = unsafe { resize::<API, false, false>(*block, big, small) };
                }
            }
            for block in &blocks {
                unsafe { block.as_ptr().write_bytes(0xa5, from.size()) };
                addresses.push(block.as_ptr() as usize);
            }

            let start = Instant::now();
            for block in &mut blocks {
                *block = unsafe { resize::<API, GROW, ZEROED>(*block, from, to) };
            }
            elapsed += start.elapsed().as_nanos();

            for (block, address) in blocks.drain(..).zip(addresses.drain(..)) {
                sample_moved += usize::from(block.as_ptr() as usize != address);
                assert_eq!(block.as_ptr() as usize % to.align(), 0);
                unsafe {
                    assert_eq!(block.as_ptr().read(), 0xa5);
                    assert_eq!(
                        block.as_ptr().add(from.size().min(to.size()) - 1).read(),
                        0xa5
                    );
                    if ZEROED {
                        assert_eq!(block.as_ptr().add(from.size()).read(), 0);
                        assert_eq!(block.as_ptr().add(to.size() - 1).read(), 0);
                    }
                    deallocate::<API>(block, to);
                }
            }
        }
        if sample >= WARMUP {
            samples[sample - WARMUP] = elapsed as f64 / (BATCHES * batch_size) as f64;
            moved += sample_moved;
        }
    }

    let operation = if ZEROED {
        "grow_zeroed"
    } else if GROW {
        "grow"
    } else {
        "shrink"
    };
    let moved_pct = 100.0 * moved as f64 / (SAMPLES * BATCHES * batch_size) as f64;
    println!(
        "{case}\t{operation}\t{:.3}\t{moved_pct:.2}",
        median(&mut samples)
    );
}

fn micro<const API: bool>() {
    for (size, align) in [(32, 8), (256, 8), (4096, 8), (64, 64), (4096, 4096)] {
        roundtrip::<API, false>(size, align);
        roundtrip::<API, true>(size, align);
    }
    for (case, small, big, align) in [
        ("64-128B", 64, 128, 8),
        ("232-256B", 232, 256, 8),
        ("232-256B-a64", 232, 256, 64),
        ("1-1.5KiB", 1024, 1536, 8),
        ("4-8KiB", 4096, 8192, 8),
        ("256-304KiB", 256 * 1024, 304 * 1024, 8),
    ] {
        measure_resize::<API, true, false>(case, small, big, align, false);
        measure_resize::<API, false, false>(case, small, big, align, false);
    }
    measure_resize::<API, true, true>("232-256B", 232, 256, 8, false);
    measure_resize::<API, true, true>("1-1.5KiB", 1024, 1536, 8, false);
    measure_resize::<API, true, false>("256-304KiB-reserved", 256 * 1024, 304 * 1024, 8, true);
}

#[derive(Clone, Copy)]
struct LiveBlock {
    ptr: NonNull<u8>,
    layout: Layout,
    byte: u8,
}

fn churn<const API: bool>(workers: usize) {
    const LIVE: usize = 256;
    const ITERATIONS: usize = 500_000;
    let layouts = [
        (24, 8),
        (64, 64),
        (232, 8),
        (1024, 16),
        (4096, 8),
        (16384, 64),
    ]
    .map(|(size, align)| Layout::from_size_align(size, align).unwrap());
    let ready = Barrier::new(workers);
    let elapsed = thread::scope(|scope| {
        let workers: Vec<_> = (0..workers)
            .map(|worker| {
                let ready = &ready;
                scope.spawn(move || {
                    let mut live = [None::<LiveBlock>; LIVE];
                    let mut rng = worker as u64 + 1;
                    ready.wait();
                    let start = Instant::now();
                    for _ in 0..ITERATIONS {
                        rng ^= rng << 13;
                        rng ^= rng >> 7;
                        rng ^= rng << 17;
                        let slot = &mut live[(rng as usize) & (LIVE - 1)];
                        if let Some(block) = *slot {
                            unsafe {
                                assert_eq!(block.ptr.as_ptr().read(), block.byte);
                                deallocate::<API>(block.ptr, block.layout);
                            }
                        }
                        let layout = layouts[(rng >> 8) as usize % layouts.len()];
                        let zeroed = (rng >> 16) & 7 == 0;
                        let ptr = allocate::<API>(layout, zeroed);
                        let byte = (rng >> 24) as u8;
                        assert_eq!(ptr.as_ptr() as usize % layout.align(), 0);
                        unsafe {
                            if zeroed {
                                assert_eq!(ptr.as_ptr().read(), 0);
                                assert_eq!(ptr.as_ptr().add(layout.size() - 1).read(), 0);
                            }
                            ptr.as_ptr().write(byte);
                        }
                        *slot = Some(LiveBlock { ptr, layout, byte });
                    }
                    let end = Instant::now();
                    for block in live.iter().flatten() {
                        unsafe { deallocate::<API>(block.ptr, block.layout) };
                    }
                    (start, end)
                })
            })
            .collect();
        let mut intervals = workers.into_iter().map(|worker| worker.join().unwrap());
        let first = intervals.next().unwrap();
        let (earliest, latest) = intervals.fold(first, |(earliest, latest), (start, end)| {
            (earliest.min(start), latest.max(end))
        });
        latest.duration_since(earliest)
    });
    let ns_per_op = elapsed.as_nanos() as f64 / (workers * ITERATIONS) as f64;
    println!("{workers}-threads\tmixed_churn\t{ns_per_op:.3}\t-");
}

fn run<const API: bool>(workload: &str) {
    match workload {
        "micro" => micro::<API>(),
        "churn-1" => churn::<API>(1),
        "churn-8" => churn::<API>(8),
        _ => panic!("workload must be micro, churn-1, or churn-8"),
    }
}

fn main() {
    let mut args = std::env::args()
        .skip(1)
        .filter(|arg| arg != "--bench" && arg != "--quiet");
    let mode = args.next();
    let workload = args.next().unwrap_or_else(|| "micro".to_owned());
    match mode.as_deref() {
        Some("allocator") => run::<true>(&workload),
        Some("global") => run::<false>(&workload),
        Some(_) => panic!("mode must be allocator or global"),
        None => {
            println!("Allocator");
            micro::<true>();
            println!("GlobalAlloc");
            micro::<false>();
        }
    }
}
