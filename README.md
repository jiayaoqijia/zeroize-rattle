<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">zeroize-rattle</h1>

<p align="center">
  <strong>Secrets set to zero, with the result proved</strong>
  <br />
  The Rust crate <a href="https://github.com/RustCrypto/utils/tree/master/zeroize"><code>zeroize</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#are-the-stores-kept"><img src="https://img.shields.io/badge/kept%20stores-tested%2C%20not%20proved-yellow" alt="kept stores: tested, not proved" /></a>
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20zeroize%201.9.2-2%2C040%20cases-blue" alt="tested against zeroize 1.9.2: 2,040 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/RustCrypto/utils/tree/master/zeroize"><img src="https://img.shields.io/badge/port%20of-zeroize-dea584?logo=rust&amp;logoColor=white" alt="port of: zeroize" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#are-the-stores-kept">Kept stores</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-nobody-promises">Limits</a> &middot;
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
> **This library makes two promises, and only the first is proved.**
>
> 1. *What the value is afterwards.* After `zeroize()` each element is zero, a `Vec` and a `String` are empty, and
>    a `Zeroizing` zeroizes its value when it is dropped. This is proved, for every input. For a `Vec`, a `String`
>    and an `Option` the proof says only that they are empty or `None` afterwards. That what they held was
>    overwritten first is **tested, not proved**.
> 2. *That the compiler keeps the stores.* A value that is zeroized just before it goes out of scope is never read
>    again, so an optimizer may remove the writes. No contract can say that it didn't. Rattle has no volatile write,
>    and its optimizer does remove such stores. It has `black_box` and `#[inline(never)]`, and this library uses
>    both. That they are enough is **tested, not proved**: a test reads the memory afterwards, and the disassembly of
>    one build was read. [Are the stores kept?](#are-the-stores-kept) says exactly what was checked.
>
> Rattle's own threat model makes no claim that old bytes stay secret. Take the second promise as what one
> compiler did on one day.

A key or a password should not stay in memory after its use. Setting it to zero sounds easy, but the compiler sees
writes that nobody reads and takes them out. The Rust crate `zeroize` writes the zeros so that they stay. This is that
crate in Rattle: the same traits and wrapper, each with a contract that says what is left.

```rust
use zeroize::{Zeroize, Zeroizing};

let mut key = [7u8; 32];
key.zeroize();
assert!(key == [0u8; 32]);

let mut password = String::from("hunter2");
password.zeroize();
assert!(password.is_empty());

{
    let mut secret = Zeroizing::new([0u8; 5]);
    secret.copy_from_slice(&[1, 2, 3, 4, 5]);
    // `secret` is zeroized here, where it is dropped.
}
```

| Claim | Basis |
|:--|:--|
| After `zeroize()` the value is what its type's `zeroed` says: 0, `false`, each element and part zeroized, `None`, empty | **Proved**, for every input |
| `Zeroizing<Z>` hands on the zeroized value when it is dropped, and reads and writes through to its value | **Proved** |
| Nothing reads or writes memory that it shouldn't, panics or runs forever. There is no `unsafe` code | **Proved** |
| The room of a `Vec` or a `String` beyond its length is overwritten too | **Tested**: a contract can't see that room |
| The stores are still there in an optimized build | **Tested**, by a read of the memory afterwards in 28 checks, and read in the disassembly of one build |
| It leaves the same values as the Rust crate, in 2,040 cases | **Tested** |
| Arrays, vectors and strings of bytes are zeroized 2 to 28 times as fast as by the Rust crate. `zeroize_bytes` is about equal from 1 KiB on and takes 1.4 times as long for 32 bytes, and a `[u64; 4]` takes 2.6 times as long | **Measured**, on one machine |
| Copies that a move or a reallocation left, registers, the stack, swap, core dumps | **No claim**, as in the Rust crate |

**Related work.** No other port of `zeroize` to Rattle was found on GitHub on 2026-12-20, by searches for the name in
repositories and in `.rt` files. [johnpyp/rattle-libs](https://github.com/johnpyp/rattle-libs/blob/e5e4f1ad5a638eefd3b581063ae24d91573d05be/lib/dbus/src/encode.rt)
has a helper inside its D-Bus library that fills a buffer with zeros and then calls `black_box` and `compiler_fence`,
without a contract. Rattle's own library and [apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds) have
nothing for it. This port adds the crate's traits for many types, contracts for what is left, and a test that reads
the memory.

## Features

- **Proved results**: each type says what `zeroize` leaves, and one contract on the trait covers all of them, also for
  types of your own.
- **The types of the Rust crate**: integers, floats, `bool`, `char`, arrays, slices, tuples of up to ten parts,
  `Option`, `Vec`, `String`, and `Zeroizing`.
- **No `unsafe` code**. The crate needs raw pointers for a vector's unused room, and this port fills it another
  way.
- **A test that looks at memory**: the program reads its own dead stack and freed heap, and finds the pattern only
  where nothing was zeroized.
- **One fill for numbers**: a slice, an array or a vector of numbers is zeroized by one call and not one element at a
  time.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/zeroize-rattle.git
cd zeroize-rattle
bazel build //...
bazel run //example

# Read the memory after zeroizing, in the optimized build and in the plain one
bazel run //tests/kept_stores
bazel run //tests/kept_stores:kept_stores_plain

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/zeroize.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/zeroize.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a minute more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "zeroize_rattle")
local_path_override(module_name = "zeroize_rattle", path = "../zeroize-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@zeroize_rattle//zeroize",
    ],
)
```

## Are the stores kept?

This is the crate's real point, and the part that no proof here covers.

**What the Rust crate does.** It writes each number with a volatile write, which a compiler has to keep. Version 1.9.2
fills a slice of numbers with a plain fill, and then passes the slice to an empty piece of inline assembly, which the
optimizer has to take for a reader.

**What Rattle has.** Its documents were read at commit `3237c1496`:

| Tool | In Rattle |
|:--|:--|
| A volatile write | None. The [library's notes](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/library/core/README.md) say that no access is volatile, and the [reference](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/REFERENCE.md) that `read_volatile` is refused |
| Inline assembly | None: the reference lists `asm!` among what is missing |
| `compiler_fence` | There, as another name for `fence`, which orders memory accesses between threads. It reads no buffer, and isn't used here |
| `core::hint::black_box` | There. Its documentation says that an optimizer keeps the work that gives the value, and assumes nothing of the result |
| `#[inline(never)]` | There |
| Dead-store removal | The [optimizer](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/backend/codegen/optimizing/README.md) drops the last stores to a local that has at most 256 bytes |
| A promise | None. The [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md) makes no claims about side channels, and its [details](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL_DETAILS.md) list "that old bytes stay secret" among what isn't claimed |

**What this library does.** Every path that writes zeros ends in one of two ways. A single number, an `Option` and
`zeroize_stack` pass a reference to the value to `black_box` after the store, through `optimization_barrier`. Slices
of numbers are filled inside `zeroize_bytes` or a function like it, which is marked `#[inline(never)]`, so its caller
sees a call that may do anything, and which calls `black_box` on the slice as well.

**What was checked**, on x86-64 Linux, with Rattle at `3237c1496` and its optimizing generator (`o3 = True`):

1. *By a read of the memory.* [`tests/kept_stores`](tests/kept_stores) runs nine functions 1,024 calls deep. Each
   puts a pattern of 32 bytes into a local, uses it, zeroizes it in one way and returns: an array of bytes,
   `zeroize_bytes`, `zeroize_slice`, a `Zeroizing` that is dropped, an `Option`, a tuple, an array of `u64`, four `u64`
   one by one, and 32 `u8` one by one. Then the program reads its own dead stack through `/proc/self/mem` and looks
   for the pattern. It does the same on the heap for `Vec<u8>`, `Vec<u64>`, `Vec<[u8; 16]>`, `Vec<Vec<u8>>`, `String`
   and a dropped `Zeroizing<Vec<u8>>`, where it also reads the room beyond the length and the buffers that were
   freed. It prints `kept_stores: 28 passed, 0 failed`.
2. *The read can find something.* A tenth function, which doesn't zeroize, leaves its pattern, and the test fails
   if the read misses it. An eleventh, which stores zeros with a plain loop and no barrier, leaves its pattern too,
   in the optimized build: the test prints that the compiler removed those stores. So the removal is real here, and
   the checks would see it.
3. *In the disassembly.* `objdump -d -M intel` of that optimized test program, read by hand once. The function with
   the plain loop has no store after its last use of the buffer. The one that calls `key.zeroize()` on a `[u8; 32]` has
   `call zeroize::zeroize_bytes` there, and that function has the stores (`mov BYTE PTR [rdi+rax*1],0x0` and wider
   ones). The one that zeroizes four `u64` has `mov QWORD PTR [rsp+0x8],0x0` and so on, each followed by a store of the
   word's address, which is all that `black_box` leaves. The one with 32 `u8` has a loop around
   `mov BYTE PTR [rbp+0x0],0x0`.
4. *The same test passes in the plain build*, where nothing is removed at all.

Four bugs that only this test can see were planted, one at a time: the unused room of a vector left alone, the barrier
left out after the store of a `u64`, `zeroize_bytes` inlined with no barrier, and a barrier that does nothing. The
build accepted each, as it must, and the test failed each time in the optimized build.

**What this doesn't show.** It is one compiler version, one target, and these shapes of code. Of the 16 number
types, only `u8` and `u64` are read back one by one, and the others have the same two lines of code. Another version of
Rattle may treat `black_box` differently, and nothing would tell you but this test. Run it after each update of
Rattle, and add your own function to it if much depends on it.

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The trait has a ghost member,
which exists only for contracts, and one contract over it. This is from [`zeroize/src/lib.rt`](zeroize/src/lib.rt):

```rust
pub trait Zeroize {
    /// The value that `zeroize` leaves.
    ghost zeroed: { Self → Self };

    /// Sets the value to its zero, with writes that the optimizer is told to keep.
    fn zeroize(&mut self)
        ensures { self.new ≡ zeroed self.old };
}
```

Each impl says what `zeroed` is, and the build asks for a proof that its code leaves exactly that:

```mermaid
flowchart LR
    src["<b>zeroize/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>zeroize/specs</b><br/>laws for callers"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>zeroize/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Type or function | What is left |
|:--|:--|
| `u8` to `u128`, `usize`, `i8` to `i128`, `isize` | 0 |
| `bool`, `char` | `false`, and the character 0 |
| `f32`, `f64` | The float whose bits are all 0 |
| `()` | Itself |
| `[Z; N]`, for every `N` | Each element zeroized, and so the same length |
| `zeroize_slice` | The same for a slice |
| `zeroize_bytes` | As many zeros as the slice had bytes |
| Tuples of 1 to 10 parts | Each part zeroized |
| `Option<Z>` | `None` |
| `Vec<Z>`, `String` | Empty |
| `Zeroizing<Z>`: `zeroize` | What `Z` says |
| `Zeroizing<Z>`: `new`, `Deref`, `DerefMut` | The wrapper is its value: `new` gives it, a read sees it, and a write goes to it |
| `Zeroizing<Z>`: `Drop` | What is handed on to be dropped is the zeroized value |

Nothing panics, and every call ends. [`zeroize/specs/Lemmas.antt`](zeroize/specs/Lemmas.antt) has laws for callers:

| Lemma | Says |
|:--|:--|
| `same-zero` | A list whose elements all become `z` is `z`, repeated. So a zeroized array of numbers is all zeros |
| `same-length` | A zeroized slice is as long as before |
| `each-zeroed` | Element `i` of a zeroized slice is the zeroized element `i` |

[`example`](example) uses the first one, for a function whose own contract says that its key is 32 zeros afterwards.
It also has a struct with an impl written by hand.

Three things are in the code and in no contract. The first is that a `Vec`, a `String` and an `Option` overwrite
what they hold before they let go of it. Their contracts say what is left, and a vector that was only cleared is
empty too: with the line that zeroizes the elements of a `Vec` taken out, the build still passes, and
`tests/kept_stores` fails in five checks. The second is the room of a `Vec` beyond its length: Rattle's model of a
`Vec` is the list of its elements, and `capacity()` promises only that it is at least the length. The third is that
the stores are kept. [`tests/kept_stores`](tests/kept_stores) checks all three.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. They are the
  part to review: the trait above, and each `ghost zeroed` in [`zeroize/src`](zeroize/src).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs are about values. They say nothing about which bytes of memory hold a value, about copies of it, or about
how long a call takes. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What nobody promises

The Rust crate says what it can't do, and all of it holds here too:

- **Copies made by moves.** Passing or returning a value, or wrapping it with `Zeroizing::new`, may copy its bytes.
  Only the last place is zeroized.
- **A `Vec` or a `String` that grew.** When it reallocates, the old buffer is freed as it is. Make it once with
  the capacity that it needs.
- **Registers and the stack.** Code that worked with a secret leaves parts of it in registers and in its frames.
  `zeroize_stack` overwrites some stack below the caller, and which frames that covers isn't known.
- **Swap, hibernation and core dumps.** The crate points to `mlock` and `madvise` for these, and neither it nor this
  port calls them.
- **Time.** Nothing here is about timing.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 625 | 80 | 120 |

Most of the code is the same few lines for each of 16 number types and 10 tuples. The proofs are short, because a
contract about one value follows from the store. The proofs by hand are for the loop over a slice, where each step
turns one more element of `map zeroed (take i old) ++ drop i old`, and for the loop that fills a vector's room, which
keeps the elements that were there.

## Design

```mermaid
flowchart LR
    num["a number, bool, char"] -- "store 0" --> bar["<b>optimization_barrier</b><br/>black_box of a reference"]
    opt["Option"] -- "zeroize inside,<br/>store None" --> bar
    arr["array, slice"] --> bulk{"numbers?"}
    bulk -- "yes" --> fill["<b>one fill</b><br/>never inlined, then black_box"]
    bulk -- "no" --> each["each element's<br/>own zeroize"]
    vec["Vec, String"] -- "push fillers<br/>up to the capacity" --> arr
    arr -. "then, for a Vec" .-> clear["clear"]
    classDef keep fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class bar,fill keep
    class clear done
```

**Numbers in one fill.** The trait has a second method with a default, `zeroize_in_bulk`, which the Rust crate
doesn't have. It takes a slice and says whether it zeroized all of it. The default says no, and then the elements are
zeroized one by one. The numbers say yes, after one fill. Its contract is that the slice is zeroized if the answer is
yes, and untouched if not, so an impl can't lie.

**A vector's unused room, without `unsafe`.** The Rust crate writes zero bytes over the whole buffer through a raw
pointer. Here, `zeroize` first pushes values up to the capacity, which never allocates, then zeroizes all elements
where they lie, and then clears the vector. The values come from a small trait of this port, `Filler`. After this, the
room holds zeroized values of the element type. For numbers, those are zero bytes. For a `Vec<Vec<u8>>`, the outer
room holds empty vectors, which have a pointer that isn't zero but nothing of the old data.

**A `String`** gives up its buffer as a `Vec<u8>`, which is zeroized, and takes the same buffer back.

## API

| Part | Available |
|:--|:--|
| `Zeroize` | For `u8` to `u128`, `usize`, `i8` to `i128`, `isize`, `f32`, `f64`, `bool`, `char`, `()`, `[Z; N]`, tuples of 1 to 10 parts, `Option<Z>`, `Vec<Z>`, `String`, `Zeroizing<Z>` |
| Slices | `zeroize_slice(&mut [Z])`, `zeroize_bytes(&mut [u8])` |
| `Zeroizing<Z>` | `new`, `Deref`, `DerefMut`, `Zeroize`, `Drop`, `ZeroizeOnDrop` |
| `ZeroizeOnDrop` | The marker, with the crate's impls for arrays, tuples, `Option`, `Vec` and `Zeroizing` |
| Others | `optimization_barrier`, `zeroize_stack::<N>()` |
| Of this port only | `Filler`, and `Zeroize::zeroize_in_bulk` |

### What is missing

- **The derive macros** `#[derive(Zeroize, ZeroizeOnDrop)]`. Rattle has derive macros of its own, but the text of a
  contract can't repeat over the fields yet, so a derive couldn't write `zeroed`. Write the impl by hand, as the
  [example](example/src/main.rt) does.
- **`zeroize_flat_type`**, which zeroes the bytes of any type through a raw pointer. It would need `unsafe` code and
  a proof by hand, and its contract could say little, since a contract sees values and not bytes.
- **`Zeroize` as a method on a slice, on `str` and on `IterMut`.** `[Z]` and `str` aren't types in Rattle. Use the two
  functions.
- **Impls for** `NonZero*`, `Wrapping`, `MaybeUninit`, `PhantomData`, `PhantomPinned`, `Box<[Z]>`, `Box<str>`,
  `CString` and the SIMD registers.
- **`TryZeroize`** and **`DefaultIsZeroes`**.
- **Of `Zeroizing`**: `Clone`, `From`, `AsRef`, `AsMut`, `Debug`, `Default`, `PartialEq`, a value that isn't sized,
  and `serde`.

### Differences from the Rust crate

The 2,040 cases found no value that differs. These are the differences in the interface and underneath:

- **Bounds.** `Vec<Z>` needs `Z: Filler + Drop`, and `Option<Z>` and `Zeroizing<Z>` need `Z: Drop`. In Rattle a
  type without `Drop` is linear, and can't be overwritten or cleared.
- **How a store is kept.** `black_box` and a function that is never inlined, in place of volatile writes and
  assembly.
- **A vector's unused room** is overwritten with zeroized values and not with zero bytes, as said above.
- **An `Option` that is already `None`.** The crate overwrites all bytes of the option, so also what an earlier
  `Some` left in them. This port stores `None` and can't reach those bytes.
- **Arrays and vectors of numbers** take one fill here. The crate does that for slices of numbers, and zeroizes
  arrays and vectors one element at a time.

The crate's documentation and its code agree in all cases that were compared. The [RustSec
database](https://github.com/rustsec/advisory-db) had no advisory for `zeroize` on 2026-12-20. It has one for the derive
crate, [RUSTSEC-2021-0115](https://rustsec.org/advisories/RUSTSEC-2021-0115.html),
which doesn't concern this port, since it has no derive.

## Use it with an AI model

[`skills/zeroize-rattle`](skills/zeroize-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each type promises, how
to use that in a proof, and what isn't proved. In Claude Code:

```
/plugin marketplace add jiayaoqijia/zeroize-rattle
/plugin install zeroize-rattle@zeroize-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/zeroize-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Keep the session key in a `Zeroizing`, and prove that the buffer is all zeros when `finish` returns.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`zeroize/src`](zeroize/src) | The code, with its contracts |
| [`zeroize/specs`](zeroize/specs) | Laws for callers |
| [`zeroize/proofs`](zeroize/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/kept_stores`](tests/kept_stores) | The program that reads memory after zeroizing |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

There are two tests, for the two promises.

`tests/vector_test` replays 2,040 cases, and compares each with what the Rust crate 1.9.2 left: every number type,
`bool`, `char`, the floats as their bits, arrays of 0 to 64 bytes, of words, of arrays and of options, slices, tuples of
1 to 10 parts, `Option`, `Vec<u8>`, `Vec<u32>`, `Vec<Vec<u8>>` and `String` with their length and whether the capacity
stayed, and `Zeroizing` with its reads and writes. The proofs already say all of this but the capacity, so this test
mostly checks that the contracts mean what the crate does.

`tests/kept_stores` is described [above](#are-the-stores-kept). It is the only check that a `Vec`, a `String` and an `Option` overwrite
what they held, of the unused room, and of the stores.

<details>
<summary><b>Twenty-nine planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time. Each
left a goal of a contract open, or made a proof by hand fail at a value that the checker printed:

- a `u8` is set to 1
- an `i64` isn't written at all
- a `bool` is set to `true`
- a `char` is set to `a`
- an `f64` is set to 1.0
- a slice of `u8` is said to be zeroized in one fill, and nothing was filled
- the same for a slice of `i32`
- a slice of `u32` is filled with 1
- a slice of `u16` is filled, and said not to be
- `zeroize_bytes` fills with 1
- the fill for other numbers does nothing
- the loop over a slice starts at the second element
- the loop over a slice stops at the half
- a slice whose type has no fill is left alone
- the default of `zeroize_in_bulk` says yes
- an array isn't touched
- an `Option` stays `Some`
- an `Option` is set to `None` only if it was `None`
- the last part of a tuple of three is left
- the first part of a pair is zeroized twice, and the second not
- part 7 of a tuple of ten is left
- a `Vec` isn't cleared
- a `Vec` keeps one element
- the bytes of a `String` aren't zeroized
- a `String` has one character afterwards
- `Zeroizing::zeroize` does nothing
- `Zeroizing`'s `drop` skips the call
- `Zeroizing::new` zeroizes the value that it wraps
- filling a vector's unused room empties the vector first

Two more were refused for another reason first, an addition that could overflow, and aren't counted: a loop that
stops one element early by `i + 1 < len`, and one that takes every other element.

Four more bugs are of the kind that no contract can see. The build accepts them, and `tests/kept_stores` fails:

- `Vec::zeroize` leaves the unused room alone
- a `u64` is set to 0 with no barrier after the store
- `zeroize_bytes` is inlined and has no barrier
- `optimization_barrier` does nothing

</details>

## Benchmarks

One call, and the lower the better. `Rust` is `zeroize` 1.9.2, compiled by rustc 1.97 with LTO. Rattle always assumes
a processor with AVX2, and the last column lets rustc assume it too.

| Call | Size | This crate | Rust | Rust with AVX2 |
|:--|:--|--:|--:|--:|
| `u64.zeroize()` | 8 bytes | 1.5 ns | **1.4 ns** | **1.4 ns** |
| `[u64; 4].zeroize()` | 32 bytes | 5.4 ns | **2.1 ns** | **2.1 ns** |
| `[u8; N].zeroize()` | 32 bytes | **4.4 ns** | 11.8 ns | 12.2 ns |
| | 1 KiB | **13.2 ns** | 370 ns | 376 ns |
| `Zeroizing<[u8; 32]>`, made and dropped | 32 bytes | **4.7 ns** | 13.1 ns | 12.6 ns |
| `zeroize_bytes` | 32 bytes | 3.9 ns | **2.8 ns** | 2.9 ns |
| | 1 KiB | 14.0 ns | **12.9 ns** | **12.9 ns** |
| | 1 MiB | **25.1 µs** | 31.4 µs | 35.7 µs |
| `Vec<u8>`: fill and `zeroize` | 32 bytes | **7.9 ns** | 15.7 ns | 15.3 ns |
| | 1 KiB | **30.8 ns** | 406 ns | 399 ns |
| | 1 MiB | **107 µs** | 501 µs | 500 µs |
| `Vec<u8>`: fill and `clear`, to compare | 32 bytes | 4.4 ns | 4.4 ns | **4.1 ns** |
| | 1 KiB | **19.0 ns** | 21.7 ns | 20.7 ns |
| | 1 MiB | 68.9 µs | **58.6 µs** | 61.7 µs |
| `String`: fill and `zeroize` | 1 KiB | **35.5 ns** | 405 ns | 399 ns |

These are the best of 27 runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little. A
vector is empty after `zeroize`, so each round fills it again, and the rows with `clear` show what the filling alone
costs.

Where this port is faster, it is because it fills arrays, vectors and strings of numbers in one call, and the Rust
crate writes them one element at a time with a volatile write. Where both fill, in `zeroize_bytes`, they are about
equal from 1 KiB on, and this port is slower for 32 bytes, since its fill is a call that is never inlined. A
`[u64; 4]` takes 2.6 times as long here for the same reason. A vector whose elements aren't numbers, which wasn't
measured, costs more here than in Rust: its unused room is filled with values that are then zeroized one by one.
`bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Can I use it to protect real secrets?

Not yet. That the result is zero is proved. That the zeros reach memory rests on a test and on a compiler that makes
no promise about it, and nobody has audited this code. In a Rust program, use the Rust crate.

### Why isn't the second promise proved?

A proof here is about what a program computes. A program with the stores and one without them compute the same
values, since nobody reads the buffer again. To tell them apart, the model would need an attacker who reads memory
afterwards, and Rattle's doesn't have one.

### Is `black_box` a guarantee?

No. Its documentation says that an optimizer keeps the work that gives the value. It is meant for benchmarks, and a
later version may see through it. Rust's own `black_box` is documented as a best effort too, and the Rust crate uses
it only on targets without inline assembly.

### Why is there no `unsafe` code?

The crate needs it for one thing here, the room of a vector beyond its length. Pushing values up to the capacity
reaches the same room through safe calls. It costs a trait, `Filler`, and it writes values and not zero bytes.

### Why does a `Vec<Z>` need `Filler`?

To have a value to push into the unused room. Every type of this library has it. For your own type, any value will
do, since it is zeroized before the vector is cleared.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //zeroize:zeroize.dev` is faster than a build and lists the
goals that are open, but it gives no verdict. Run `tests/kept_stores` too, since the proofs don't see a barrier that
went missing.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `zeroize` there.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/zeroize-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A store that an optimized build drops does, and so does a contract
that is proved but says the wrong thing.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

zeroize-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface follows [`zeroize`](https://github.com/RustCrypto/utils/tree/master/zeroize), copyright (c) 2018-2026 The
RustCrypto Project Developers, which is under the Apache-2.0 or MIT license, as you choose. Its authors have no part in
this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
