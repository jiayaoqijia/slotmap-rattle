// Copyright 2026 The slotmap-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times a slot map. This file also compiles against the Rust crate `slotmap`, with which it compares: see README.md.

use crate::map::{Key, Map};
use std::hint::black_box;
use std::time::Instant;

fn report(name: &str, size: usize, start: Instant, steps: usize) {
    let nanos = start.elapsed().as_nanos() as u64;
    let hundredths = nanos * 100 / steps as u64;
    println!("{:<34} {:>8} {:>5}.{:02} ns", name, size, hundredths / 100, hundredths % 100);
}

fn next(state: u64) -> u64 {
    state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407)
}

const STEPS: usize = 10_000_000;

fn full(size: usize) -> (Map, Vec<Key>) {
    let mut s = Map::new();
    let mut keys = Vec::new();
    for i in 0..size {
        keys.push(s.insert(i as u64));
    }
    (s, keys)
}

// The keys in a random order.
fn shuffled(keys: &Vec<Key>) -> Vec<Key> {
    let mut out: Vec<Key> = Vec::new();
    let mut state: u64 = 20261223;
    for _ in 0..keys.len() {
        state = next(state);
        out.push(keys[((state >> 33) % keys.len() as u64) as usize]);
    }
    out
}

fn looked(size: usize) {
    let (s, keys) = full(size);
    let keys = shuffled(&keys);
    let rounds = STEPS / size;
    let mut sum: u64 = 0;
    let start = Instant::now();
    for _ in 0..rounds {
        for key in &keys {
            if let Some(value) = s.get(black_box(*key)) {
                sum = sum.wrapping_add(*value);
            }
        }
    }
    black_box(sum);
    report("get, the key is there", size, start, rounds * size);
}

fn looked_old(size: usize) {
    let (mut s, keys) = full(size);
    for key in &keys {
        s.remove(*key);
    }
    for i in 0..size {
        s.insert(i as u64);
    }
    let keys = shuffled(&keys);
    let rounds = STEPS / size;
    let mut sum: u64 = 0;
    let start = Instant::now();
    for _ in 0..rounds {
        for key in &keys {
            if let Some(value) = s.get(black_box(*key)) {
                sum = sum.wrapping_add(*value);
            }
        }
    }
    black_box(sum);
    report("get, an old key", size, start, rounds * size);
}

fn fill(size: usize) {
    let rounds = STEPS / size;
    let start = Instant::now();
    for _ in 0..rounds {
        black_box(full(black_box(size)));
    }
    report("insert, into a new map", size, start, rounds * size);
}

fn churn(size: usize) {
    let (mut s, keys) = full(size);
    let mut keys = shuffled(&keys);
    let rounds = STEPS / size;
    let start = Instant::now();
    for _ in 0..rounds {
        for key in keys.iter_mut() {
            if let Some(value) = s.remove(black_box(*key)) {
                *key = s.insert(value);
            }
        }
    }
    black_box(&s);
    report("remove, then insert", size, start, rounds * size);
}

fn change(size: usize) {
    let (mut s, keys) = full(size);
    let keys = shuffled(&keys);
    let rounds = STEPS / size;
    let start = Instant::now();
    for _ in 0..rounds {
        for key in &keys {
            if let Some(value) = s.get_mut(black_box(*key)) {
                *value = value.wrapping_add(1);
            }
        }
    }
    black_box(&s);
    report("get_mut, the key is there", size, start, rounds * size);
}

fn walk(size: usize) {
    let (s, _) = full(size);
    let rounds = STEPS / size;
    let mut sum: u64 = 0;
    let start = Instant::now();
    for _ in 0..rounds {
        for (_, value) in black_box(&s).iter() {
            sum = sum.wrapping_add(*value);
        }
    }
    black_box(sum);
    report("a step of an iterator", size, start, rounds * size);
}

pub fn all() {
    for size in [10, 1000, 100_000, 1_000_000] {
        looked(size);
        looked_old(size);
        change(size);
        walk(size);
        fill(size);
        churn(size);
    }
}
