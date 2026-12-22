// Copyright 2026 The slotmap-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The map of this library, for the benchmark.

pub type Map = slotmap::SlotMap<u64>;
pub type Key = slotmap::DefaultKey;

pub fn ffi(key: Key) -> u64 {
    key.as_ffi()
}
