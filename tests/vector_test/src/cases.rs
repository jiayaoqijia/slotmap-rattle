// Copyright 2026 The slotmap-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The cases of the vector test, and what the library gives for them, as text. This file compiles against this library
// and against the Rust crate, so what it writes says where they differ. Both give the same keys, so each line has the
// key as one number.

use crate::map::{ffi, Key, Map};

pub const GROUPS: usize = 5;

pub const NAMES: [&str; 5] = [
    "insert, get, remove",
    "few values, many changes",
    "old keys",
    "get_mut",
    "iteration",
];

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }
}

fn shown(value: Option<u64>) -> String {
    match value {
        Some(v) => format!("some {}", v),
        None => "none".to_string(),
    }
}

fn shown_ref(value: Option<&u64>) -> String {
    match value {
        Some(v) => format!("some {}", *v),
        None => "none".to_string(),
    }
}

pub fn group(number: usize) -> Vec<String> {
    let mut random = Random { state: number as u64 + 1 };
    let mut out = Vec::new();
    match number {
        0 => changes(&mut random, &mut out, 40000, 6),
        1 => changes(&mut random, &mut out, 40000, 2),
        2 => old_keys(&mut random, &mut out),
        3 => in_place(&mut random, &mut out),
        _ => iteration(&mut random, &mut out),
    }
    out
}

// Random inserts, lookups and removals. A lookup or removal takes any key that was given, also one whose value went.
// Of ten calls, `inserts` insert.
fn changes(random: &mut Random, out: &mut Vec<String>, steps: usize, inserts: u64) {
    let mut map = Map::new();
    let mut keys: Vec<Key> = Vec::new();
    let mut step = 0;
    while step < steps {
        let pick = random.below(10);
        if pick < inserts || keys.is_empty() {
            let value = random.next();
            let key = map.insert(value);
            keys.push(key);
            out.push(format!("insert {} gives {} len {}", value, ffi(key), map.len()));
        } else {
            let key = keys[random.below(keys.len() as u64) as usize];
            if random.below(2) == 0 {
                out.push(format!("get {} gives {} has {}", ffi(key), shown_ref(map.get(key)), map.contains_key(key)));
            } else {
                let old = map.remove(key);
                out.push(format!("remove {} gives {} len {}", ffi(key), shown(old), map.len()));
            }
        }
        step += 1;
    }
}

// A few slots used many times: every old key has to find nothing.
fn old_keys(random: &mut Random, out: &mut Vec<String>) {
    let mut map = Map::new();
    let mut old: Vec<Key> = Vec::new();
    let mut live: Vec<Key> = Vec::new();
    let mut round = 0;
    while round < 20000 {
        if live.len() < 4 || random.below(2) == 0 {
            live.push(map.insert(round as u64));
        } else {
            let at = random.below(live.len() as u64) as usize;
            let key = live.swap_remove(at);
            let value = map.remove(key);
            old.push(key);
            out.push(format!("remove {} gives {}", ffi(key), shown(value)));
        }
        round += 1;
    }
    let mut found = 0;
    for key in &old {
        if map.contains_key(*key) || map.get(*key).is_some() {
            found += 1;
        }
    }
    out.push(format!("old keys {} found {} len {}", old.len(), found, map.len()));
}

// Changing values through `get_mut`.
fn in_place(random: &mut Random, out: &mut Vec<String>) {
    let mut map = Map::new();
    let mut keys: Vec<Key> = Vec::new();
    let mut i = 0;
    while i < 4000 {
        if keys.is_empty() || random.below(3) == 0 {
            keys.push(map.insert(i));
        }
        let key = keys[random.below(keys.len() as u64) as usize];
        if random.below(5) == 0 {
            map.remove(key);
        }
        match map.get_mut(key) {
            Some(value) => {
                *value = *value * 3 + 1;
                out.push(format!("change {} to {}", ffi(key), *value));
            }
            None => out.push(format!("change {} has none", ffi(key))),
        }
        i += 1;
    }
}

// What the iterators give, in order.
fn iteration(random: &mut Random, out: &mut Vec<String>) {
    let mut round = 0;
    while round < 100 {
        let mut map = Map::with_capacity(random.below(20) as usize);
        let mut keys: Vec<Key> = Vec::new();
        let count = random.below(200);
        let mut i = 0;
        while i < count {
            keys.push(map.insert(random.below(1000)));
            if random.below(3) == 0 {
                let key = keys[random.below(keys.len() as u64) as usize];
                map.remove(key);
            }
            i += 1;
        }
        let mut line = format!("round {} len {}:", round, map.len());
        for (key, value) in map.iter() {
            line = format!("{} {}={}", line, ffi(key), *value);
        }
        let mut keys_seen = 0;
        let mut key_sum = 0u64;
        for key in map.keys() {
            keys_seen += 1;
            key_sum = key_sum.wrapping_add(ffi(key));
        }
        let mut value_sum = 0;
        for value in map.values() {
            value_sum += *value;
        }
        out.push(format!("{} keys {} {} values {}", line, keys_seen, key_sum, value_sum));
        round += 1;
    }
}
