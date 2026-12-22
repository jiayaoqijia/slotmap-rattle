# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `slotmap`

Copyright (c) 2021 Orson Peters, under the [zlib License](licenses/slotmap/LICENSE). Its
[repository](https://github.com/orlp/slotmap) lists who wrote it. This is an altered version of its design, and not the
original.

| Files | Follow |
|:--|:--|
| `slotmap/src` | The interface of version 1.1.1 of its `SlotMap` and `DefaultKey`, in its `src/basic.rs` and `src/lib.rs`: the names, the signatures and what each function does; the versions of a slot, odd while it holds a value; slot 0 held back; the last freed slot used first; the number that `as_ffi` gives |

The code inside is new, and has no `unsafe`. `tests/oracle` and `bench/rust` depend on the crate, and `cargo`
downloads it. No copy of it is in this repository.

## slab-rattle

The package `slab` is [slab-rattle](https://github.com/jiayaoqijia/slab-rattle/tree/fb8263cbc61ec81ad921643b79d68961a70e91d5), by the same author and
under the same license, copied whole with its proofs at commit `fb8263c`. It follows the Rust crate `slab` 0.4.12,
Copyright (c) 2019 Carl Lerche, under the [MIT license](licenses/slab/LICENSE). The benchmark and the vector test follow
those of slab-rattle and hashbrown-rattle.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
