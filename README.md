<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">slotmap-rattle</h1>

<p align="center">
  <strong>A slot map whose keys find their value until it is removed, and never again, with proofs</strong>
  <br />
  The Rust crate <a href="https://github.com/orlp/slotmap"><code>slotmap</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20slotmap%201.1.1-94%2C028%20cases-blue" alt="tested against slotmap 1.1.1: 94,028 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/orlp/slotmap"><img src="https://img.shields.io/badge/port%20of-slotmap-dea584?logo=rust&amp;logoColor=white" alt="port of: slotmap" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Only `SlotMap` with `DefaultKey`:** `HopSlotMap`, `DenseSlotMap`, the secondary maps and keys of your own type are
> missing, and so are `iter_mut`, `retain`, `drain` and [others](#what-is-missing). **Tested, but not proved:** that it
> gives the same answers and the same keys as the Rust crate.

`slotmap` stores values and hands out a key for each, made of the number of its slot and a version. When a value is
removed, its slot is used again under a later version, so the old key finds nothing. This is its `SlotMap` in Rattle,
on top of [slab-rattle](https://github.com/jiayaoqijia/slab-rattle). The proofs show that a key finds its value until
the value is removed, that no call gives a key that was given before, and that a key whose value was removed never
finds a value again.

```rust
use slotmap::{DefaultKey, SlotMap};

let mut players: SlotMap<u64> = SlotMap::new();
let ann = players.insert(30);
let bob = players.insert(45);
assert!(players.get(bob) == Some(&45));

assert!(players.remove(bob) == Some(45));
let dan = players.insert(50);              // takes the slot that bob had
assert!(players.get(bob) == None);         // and bob's key still finds nothing
assert!(players.get(dan) == Some(&50));
```

| Claim | Basis |
|:--|:--|
| A key finds its value until `remove`, and then nothing, whatever comes after. `insert` gives a key that no call gave before. Every other key finds what it found. Nothing reads or writes memory that it shouldn't | **Proved**, for every input |
| It gives the same answers and the same keys as the Rust crate on 94,028 cases | **Tested** |
| A lookup of a key that is there takes 1.3 to 2.1 times as long as in the Rust crate, and filling a new map less time | **Measured**, on one machine |
| How long a call takes, how much memory it uses, and what its timing gives away | **No claim** |

**Related work.** [slab-rattle](https://github.com/jiayaoqijia/slab-rattle), by the same author, is the store of slots
inside, and has its own proofs. [apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/4e7ee0d92c29f66f9c19b4340a8e11a98b28b30d/slab_pool)
has a pool of handles with generations in Rattle, with a proof about its bounds, and another interface.

## Features

- **Proved for every `V`**: each function does what its contract says, for all inputs and not only for tested ones.
- **Dead keys stay dead**: a key whose value was removed finds nothing, also after its slot is used again.
- **The keys of the crate**: slot 0 is held back, a version is odd while its slot holds a value, the slot freed last is
  used first, and `as_ffi` gives the same number.
- **No `unsafe`**: the map is a slab of slots and a `Vec` of versions.
- **Every call ends**, and only `insert` into a full map panics, if the destructors of your values end and don't
  panic.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. Then, beside the `rattle` folder:

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it: check every proof, run the example
git clone https://github.com/jiayaoqijia/slotmap-rattle.git
cd slotmap-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate (Rust 1.85 or later), and compare them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release > ../vectors/slotmap.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/slotmap.txt
```

The first build also checks the proofs of Rattle's standard library, which takes a while. This library's own proofs
take a few minutes more on 8 cores.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "slotmap_rattle")
local_path_override(module_name = "slotmap_rattle", path = "../slotmap-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@slotmap_rattle//slotmap",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. A contract sees a `SlotMap` as
its cells, a version and maybe a value for each slot, and a key as a slot and a version.
[`specs/Lib.antt`](slotmap/specs/Lib.antt) says what each function does to them. This is what `insert`, `remove` and
`get_mut` promise:

```
-- The key now finds this value, or nothing, and every other key finds what it found.
pub record Sets (key : Key) (value : Option V) (old new : Cells V) : Type 0 where
  pub here : resolve new key ≡ value
  pub others : (other : Key) → same_key other key ≡ false → resolve new other ≡ resolve old other
  pub ages : Ages old new
```

`resolve cells key` is what the key finds: the value of its slot, if the slot has the key's version. `Ages` says that a
dead key stays dead, and that no slot goes away. `insert` also promises that its key is `Unborn`, given by no call
before, and `remove` that its key is `Dead` after it.

```mermaid
flowchart LR
    src["<b>slotmap/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>slotmap/specs</b><br/>what the contracts mean"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>slotmap/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `insert` | The key is new: no call gave it before. It finds the value, and every other key finds what it found. The count goes up by one. |
| `get`, `contains_key` | What the key finds, and whether it finds a value. |
| `get_mut` | It lends what the key finds, if anything. What you write goes to this key only. |
| `remove` | What the key found comes back. After it the key is dead and finds nothing, and every other key finds what it found. |
| `len`, `is_empty`, `capacity` | The number of values, whether there are none, and at least the number of slots but slot 0. |
| `new`, `with_capacity`, `reserve` | An empty map, and one with the same cells. |
| `iter`, `keys`, `values` | They give each key and value once, in the order of the slots. |
| `DefaultKey::null`, `is_null`, `as_ffi` | A key that finds nothing, a test for it, and the key as one number. |

Every call keeps a dead key dead. Inside, the proof shows that the map is always sound: a version for each slot, a
count that is the number of values, and room in each free slot's version for the next one. Nothing overflows, and
nothing reads outside its memory.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. They are the
  part to review: [`lib.rt`](slotmap/src/lib.rt), [`iter.rt`](slotmap/src/iter.rt) and
  [`specs/Lib.antt`](slotmap/specs/Lib.antt).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes, how much memory it uses or what can be learnt from its timing. A
program can still end because it has no stack or heap left. Nor do the contracts say that values are dropped when
they go.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list. RustSec lists no advisory for the Rust crate.

## What it took

Lines, without comments and blank ones, of `slotmap` (the copied `slab` package has its own):

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 223 | 126 | 1,722 |

Most of the proof is about cells: what a write to one slot, or a slot added at the end, does to what every key finds,
and that the count of values follows. A reader can skip that, since the build checks it. The contracts and the
specification have to be read.

## Design

The map has a `Slab<Option<V>>` from slab-rattle, a `Vec<u32>` of versions, one for each slot, and a count. A slot of
the slab is in one of three states:

- **Vacant**: no value, and on the slab's list of free slots. Its version is even. `insert` takes the slot that was
  freed last, as the crate does, and gives it the next version.
- **Some value**: its version is odd. A key finds the value if it has this version.
- **Retired**: `Some(None)` in the slab. No value, and not on the list, so it is never used again. Slot 0 is retired
  from the start, as the crate keeps it as a sentinel.

```mermaid
flowchart LR
    v["vacant<br/>version 2n"] -- "insert<br/>version 2n + 1" --> o["has a value<br/>version 2n + 1"]
    o -- "remove<br/>version 2n + 2" --> v
    o -- "remove, when the version<br/>is 2<sup>32</sup> - 1" --> r["retired"]
    classDef live fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef free fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef gone fill:#f1f3f5,stroke:#868e96,color:#1b1b1b
    class o live
    class v free
    class r gone
```

A key is the slot's number and its version, so `as_ffi` gives the version times 2<sup>32</sup> plus the slot, as in
the crate. When a slot's version would run out, the crate lets it wrap round to 0, so that after 2<sup>31</sup> uses of
one slot an old key could find a new value. Here the slot is retired instead, which is what lets the proof say that a
dead key stays dead.

## API

| Part | `SlotMap<V>` |
|:--|:--|
| Create | `new`, `with_capacity` |
| Size | `len`, `is_empty`, `capacity`, `reserve` |
| Add | `insert` |
| Find | `get`, `get_mut`, `contains_key` |
| Remove | `remove` |
| All values | `iter`, `keys`, `values` |

`DefaultKey` is `Copy`, and has `null`, `is_null` and `as_ffi`.

### What is missing

- **Other maps**: `HopSlotMap`, `DenseSlotMap`, `SecondaryMap`, `SparseSecondaryMap`, and keys of your own type with
  `new_key_type!`. Here the map is `SlotMap<V>`, with `DefaultKey` only.
- **Of the map**: `insert_with_key`, `try_insert_with_key`, `iter_mut`, `values_mut`, `into_iter`, `for` over `&map`,
  `drain`, `retain`, `clear`, `get_unchecked`, `get_disjoint_mut`, `map[key]`, `shrink_to_fit`, `Clone`, `Debug`,
  `Extend`, `FromIterator` and serde.
- **Of a key**: `==`, ordering, hashing and `from_ffi`. Compare two keys by their `as_ffi()`.
- **Memory.** The slots are never given back, as in the crate.
- **The last values.** `insert` panics when no slot is free and the map has 2<sup>32</sup> - 2 slots, slot 0 with
  them. The crate holds one value more.

## Use it with an AI model

[`skills/slotmap-rattle`](skills/slotmap-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/slotmap-rattle
/plugin install slotmap-rattle@slotmap-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/slotmap-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Keep the players of a game in a slot map, and prove that a player who left is never found again.

## Layout

| Path | What it holds |
|:--|:--|
| [`slotmap/src`](slotmap/src) | The code, with its contracts: the map, its keys and its iterators |
| [`slotmap/specs`](slotmap/specs) | The definitions that the contracts use |
| [`slotmap/proofs`](slotmap/proofs) | The proofs |
| [`slab`](slab) | The store of slots, copied from slab-rattle with its proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that records what the Rust crate does |
| [`tests/vector_test`](tests/vector_test) | The proved program that compares with it |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program goes through 94,028 cases and compares each answer with that of the Rust crate 1.1.1, down to
the number of each key (`as_ffi`): 40,000 random inserts, lookups and removals; 40,000 on a map of a few values that
change all the time, so that slots are used again and again; 9,928 lookups with keys whose value is gone, also after
another value took the slot; 4,000 writes through `get_mut`; and 100 walks with an iterator, compared in order. The
[quickstart](#quickstart) has the commands.

<details>
<summary><b>The proofs refused 11 of 14 planted bugs in a way that counts</b></summary>

Each bug changed one or a few lines of the code and kept its contracts. A refusal counts when the build leaves a
contract goal open, or when a proof stops at a value that the bug made wrong.

| Bug | Where | Refused by |
|:--|:--|:--|
| A new slot gets version 3, and its key version 1 | insert | the proof of `insert`, over the version `3` |
| A free slot keeps its version when it is used again | insert | the proof of `insert`, over `version + 0` |
| `insert` doesn't count the value | insert | the proof of `insert`, over the count |
| `get` ignores the version | get | goal `returns-then-idx-len` |
| `get_mut` ignores the version | get_mut | goal `returns-then-idx-len` |
| `contains_key` ignores the version | contains_key | goal `returns-then-idx-len` |
| `remove` keeps the version | remove | the proof of `remove`, over the version |
| `remove` doesn't count the value that goes | remove | the proof of `remove`, over the count |
| An iterator gives the same pair again | iteration | the proof of `next`, over the place |
| An iterator gives a key with the next version | iteration | goal `overflow_add-key` |
| A new map holds back no slot for the sentinel | new | goal `invariant_of-result` |

Three more are left out of the count. Two were refused only because a proof names a step or a branch that the bug
took away or changed: `remove` that retires a slot one version late, and `contains_key` that says true for a free
slot. One, `remove` that gives nothing back, was refused before any proof, since the value that it drops has no
`Drop`.

</details>

## Benchmarks

Nanoseconds for one step, with values of 8 bytes, and the lower the better. `Rust` is `slotmap` 1.1.1, compiled by
rustc 1.97 with LTO, and in the last column also with `-C target-feature=+avx2`, which Rattle always assumes. The keys
are looked up in a random order.

With 1,000 values:

| | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `get`, the key is there | 3.02 | **1.42** | **1.42** |
| `get` with an old key, whose value is gone | **1.14** | 1.16 | 1.15 |
| `get_mut`, the key is there | 2.42 | **1.63** | **1.63** |
| `iter`, for each value | 1.01 | **0.85** | **0.85** |
| `insert` into a new map, for each value | **4.70** | 6.00 | 6.18 |
| `remove`, then `insert` | 6.51 | 5.39 | **2.51** |

With 1,000,000 values:

| | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `get`, the key is there | 22.0 | **14.3** | 14.6 |
| `get` with an old key, whose value is gone | **4.74** | 13.1 | 12.2 |
| `get_mut`, the key is there | 26.4 | 18.7 | **16.4** |
| `iter`, for each value | 1.78 | 1.75 | **1.43** |
| `insert` into a new map, for each value | **6.89** | 32.4 | 31.1 |
| `remove`, then `insert` | 43.8 | 27.5 | **24.6** |

**Where it's slower.** A lookup of a key that is there takes 1.3 to 2.1 times as long as in the Rust crate, and
`remove` then `insert` 1.2 to 2.6 times. The crate keeps the version and the value of a slot side by side, and this
port keeps the versions in a vector of their own beside the slab, so a lookup reads two places in memory. That also
makes a lookup of an old key faster here, since it stops at the version. Filling a new map is faster here as well: the
crate's slots are bigger, and dropping its map looks at each slot.

These are the best of five runs on a shared cloud machine, so small differences mean little. `bazel run //bench` and
`cargo run --release` in `bench/rust` time the same source, also with 10 and 100,000 values.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `slotmap` there.

### Why does a slot retire instead of wrapping round?

So that a key whose value was removed can never find a value again. That takes 2<sup>31</sup> uses of one slot to
matter, and then the slot is lost, which costs a few bytes.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //slotmap:slotmap.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/slotmap-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

slotmap-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface and the keys follow [`slotmap`](https://github.com/orlp/slotmap), which is under the
[zlib License](licenses/slotmap/LICENSE). Its authors have no part in this port, which is an altered version and not
the original. The slots are kept by [slab-rattle](https://github.com/jiayaoqijia/slab-rattle).
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
