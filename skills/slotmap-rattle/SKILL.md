---
name: slotmap-rattle
description: "Use slotmap-rattle, a proved `SlotMap<V>` for Rattle, as in the Rust crate `slotmap`: a value gets a key with a version, the key finds it until it is removed, and a removed key never finds a value again, also when its slot is used again. Use when Rattle code (.rt files) needs stable handles to values, when porting Rust code that uses `slotmap`, or when a proof has to say what each key finds after inserts and removals."
license: GPL-3.0-only
---

# slotmap-rattle

A `SlotMap<V>` stores values in slots and gives each value a `DefaultKey`: the slot's index and a version. A removed
value's slot is used again under a later version, so an old key finds nothing. The contracts are proved, and they say
what each key finds, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `slotmap-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/slotmap-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "slotmap_rattle")
   local_path_override(module_name = "slotmap_rattle", path = "../slotmap-rattle")
   ```

3. Add `"@slotmap_rattle//slotmap"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract that is proved with this library's contracts. Copy from
it, since every build of the library checks it.

## Call it

```rattle
use slotmap::{DefaultKey, SlotMap};

let mut players: SlotMap<u64> = SlotMap::new();
let ann = players.insert(30);                  // a new key, which no call gave before
if let Some(score) = players.get(ann) { }
if let Some(score) = players.get_mut(ann) { *score = score.saturating_add(5); }
let gone = players.remove(ann);                // Some(value) if the key had one; then the key is dead
let none = players.get(ann);                   // None, also after other inserts
for (key, score) in players.iter() { }         // in the order of the slots
```

There are also `with_capacity`, `len`, `is_empty`, `capacity`, `reserve`, `contains_key`, `keys` and `values`, and on
a key `null`, `is_null` and `as_ffi`. Missing are `iter_mut`, `values_mut`, `drain`, `retain`, `clear`, `get_disjoint_mut`,
`map[key]`, `insert_with_key`, `HopSlotMap`, `DenseSlotMap`, the secondary maps, and keys of your own type.

- **A key is a value**: `DefaultKey` is `Copy`, so keep as many as you like. Compare two with `as_ffi()`.
- **A full map**: `insert` panics when the map has 2<sup>32</sup> - 2 slots and none is free.
- **A slot that was used 2<sup>31</sup> times** is retired, and never used again, so that no key comes back. The
  crate lets the version wrap round instead.

## Prove with it

A contract sees a `SlotMap<V>` as its `Cells V`, a `List (ℕ × Option V)`: for each slot its version and maybe a
value. Slot 0 is held back, so a new map is `[ (0, None) ]`. A key is seen as a pair `(idx, version)`. The words are in `Rattle.slotmap.specs`:

| Word | Meaning |
|:--|:--|
| `resolve cells key` | What the key finds: the slot's value if the slot has the key's version, and else `none` |
| `Sets key value old new` | What `insert`, `remove` and `get_mut` did: `.here` says that the key now finds `value`, `.others` that every other key finds what it found, `.ages` that dead keys stay dead |
| `Dead cells key` | The key had a value and lost it. `remove` promises this, and every later call keeps it. |
| `Unborn cells key` | No call gave the key yet. `insert` promises this of the key that it gives. |
| `count cells` | The number of values, which `len` gives |
| `pairs cells` | The key and value of each slot that has one, in the order of the slots |

After `map.insert(v)` the facts are `known.insert.ensures.after` (`Sets result (Some v) …`), `.fresh` and `.counted`.
After `map.remove(k)` they are `known.remove.ensures.value` (the value is `resolve old k`), `.after`, `.dead` and
`.counted`.

The default tactic often needs nothing more. This function in [`example`](../../example) is proved without one line of
proof:

```rattle
ghost { from Rattle.slotmap.specs use is_some, resolve };

#[total]
pub fn in_and_out(map: &mut SlotMap<u64>, value: u64) -> DefaultKey
    ensures { is_some (resolve map.new result) ≡ false }
{
    let key = map.insert(value);
    map.remove(key);
    key
}
```

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes a while.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
