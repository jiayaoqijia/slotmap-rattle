// Copyright 2026 The slotmap-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The map of the Rust crate, for the benchmark.

use slotmap::Key as _;

pub type Map = slotmap::SlotMap<slotmap::DefaultKey, u64>;
pub type Key = slotmap::DefaultKey;

pub fn ffi(key: Key) -> u64 {
    key.data().as_ffi()
}
