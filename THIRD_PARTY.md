# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `zeroize`

Copyright (c) 2018-2026 The RustCrypto Project Developers, under the [MIT](licenses/zeroize/LICENSE-MIT) or
[Apache-2.0](licenses/zeroize/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `zeroize/src/lib.rt`, `scalars.rt`, `tuples.rt`, `vectors.rt`, `wrapper.rt` | The interface of version 1.9.2, in its `src/lib.rs`: the names of the traits, of `Zeroizing`, `zeroize_stack` and `optimization_barrier`, the types that have an impl, and what each `zeroize` leaves |
| `zeroize/src/vectors.rt` | The order of the crate's `Vec::zeroize`: the unused room, then the elements, then `clear` |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository. The
code is new: the crate writes through raw pointers, with volatile writes and assembly, and this port has none of those.

## Zeroizing elsewhere in Rattle

The [README](README.md) names one other project that wipes buffers. Nothing here comes from it.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
