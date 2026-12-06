# jemallocator-global

[![ci]][github actions] [![Latest Version]][crates.io] [![docs]][docs.rs]

> Sets `jemalloc` as the `#[global_allocator]` on targets that support it.

## Documentation / usage

Add it as a dependency:

```toml
# Cargo.toml
[dependencies]
tikv-jemallocator-global = "0.8"
```

Link the crate from your binary to select jemalloc on supported targets.

```rust
use tikv_jemallocator_global as _;
```

## Cargo features

* `force_global_jemalloc` (disabled by default): unconditionally sets `jemalloc`
  as the `#[global_allocator]`.

[`tikv-jemallocator`]: https://github.com/tikv/jemallocator#platform-support

## Platform support 

See the platform support for [`tikv-jemallocator`].

## Documentation

See the [crate documentation][docs.rs].

## License

This project is licensed under either of

 * Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or
   http://www.apache.org/licenses/LICENSE-2.0)
 * MIT license ([LICENSE-MIT](LICENSE-MIT) or
   http://opensource.org/licenses/MIT)

at your option.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in `tikv-jemallocator-global` by you, as defined in the Apache-2.0 license,
shall be dual licensed as above, without any additional terms or conditions.

[ci]: https://github.com/tikv/jemallocator/actions/workflows/main.yml/badge.svg
[github actions]: https://github.com/tikv/jemallocator/actions/workflows/main.yml
[Latest Version]: https://img.shields.io/crates/v/tikv-jemallocator-global.svg
[crates.io]: https://crates.io/crates/tikv-jemallocator-global
[docs]: https://docs.rs/tikv-jemallocator-global/badge.svg
[docs.rs]: https://docs.rs/tikv-jemallocator-global/
