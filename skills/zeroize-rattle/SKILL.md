---
name: zeroize-rattle
description: "Use zeroize-rattle, the `zeroize` crate for Rattle: values set to zero in place, with proved contracts and stores that the optimizer is told to keep. Use when Rattle code (.rt files) holds keys, passwords or other secrets that should be overwritten after use, when porting Rust code that uses `zeroize`, `Zeroizing` or `ZeroizeOnDrop`, or when a proof has to say that a buffer is all zeros afterwards."
license: GPL-3.0-only
---

# zeroize-rattle

Sets a value to zero where it lies: numbers, arrays, slices, tuples, `Option`, `Vec`, `String`, and a wrapper that does
it when it is dropped. Two things are claimed, and they aren't of the same kind:

- **Proved**: what the value is afterwards. Your own proofs can build on that.
- **Tested, not proved**: that an optimized build still has the stores, and that a `Vec`, a `String` or an `Option`
  overwrites what it held before it is emptied (their contracts say only empty or `None`). No contract can say
  either, and Rattle itself doesn't claim that old bytes stay secret. Tell the user so when they rely on it.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `zeroize-rattle`. If there is none, clone `https://github.com/jiayaoqijia/zeroize-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "zeroize_rattle")
   local_path_override(module_name = "zeroize_rattle", path = "../zeroize-rattle")
   ```

3. Add `"@zeroize_rattle//zeroize"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use zeroize::{Zeroize, Zeroizing};

let mut key = [7u8; 32];
key.zeroize();                                  // [0; 32]

let mut numbers = (5u8, -3i64, true, 'x');
numbers.zeroize();                              // (0, 0, false, '\0')

let mut pin = Some(1234u32);
pin.zeroize();                                  // None

let mut words: Vec<u32> = Vec::with_capacity(8);
words.push(0xdead_beef);
words.zeroize();                                // empty, and the capacity is still 8

let mut password = String::from("hunter2");
password.zeroize();                             // empty

let mut bytes = [1u8, 2, 3];
zeroize::zeroize_bytes(&mut bytes);             // a slice of bytes, in one fill

let mut secret = Zeroizing::new([0u8; 5]);      // zeroized where it is dropped
secret.copy_from_slice(&[1, 2, 3, 4, 5]);
```

- **A slice has no method.** `[Z]` and `str` aren't types in Rattle, so write `zeroize::zeroize_slice(&mut items[..])`
  for `items[..].zeroize()` and for `items.iter_mut().zeroize()`, and `zeroize::zeroize_bytes` for bytes.
- **A `Vec<Z>` needs `Z: Filler + Drop`.** `Filler` is this port's own trait, and gives a value to overwrite the unused
  room with. Every type of the library has it. For a type of your own, write
  `impl Filler for Key { fn filler() -> Key { .. } }` with any value, beside its `Zeroize`.
- **`Option<Z>` and `Zeroizing<Z>` need `Z: Drop`.** Numbers, arrays of them, `Vec` and `String` are.
- **There is no derive.** Write the impl by hand, as below: one `zeroize()` call for each field, and for
  `ghost zeroed` the value with each field zeroized.
- **Missing**: `zeroize_flat_type`, `TryZeroize`, `DefaultIsZeroes`, the impls for `NonZero*`, `Wrapping`,
  `MaybeUninit`, `PhantomData`, `Box<[Z]>`, `Box<str>`, `CString` and the SIMD registers, and the traits that the
  crate's `Zeroizing` has beside `Deref` and `DerefMut` (`Clone`, `From`, `Debug`, `Default`, `PartialEq`, `AsRef`).
- **Zeroize where the secret lies.** A move, a `Vec` that grew, a value returned from a function or held in a register
  left copies that no call reaches. Make the buffer once, with its full capacity, fill it in place, and wrap it in
  `Zeroizing` early.
- **In a function of your own that writes zeros**, end with `zeroize::optimization_barrier(&value)`. Without it,
  Rattle's optimizer removes stores to a local that nobody reads afterwards.

A type of your own, from [`example/src/main.rt`](../../example/src/main.rt). The default tactic proves it:

```rattle
ghost { from std.List use map };

pub struct Session {
    key: [u8; 16],
    uses: u32,
}

impl Zeroize for Session {
    ghost zeroed = { λ it. record { key = map (λ _. 0) it.key; uses = 0 } };

    #[total]
    fn zeroize(&mut self) {
        self.key.zeroize();
        self.uses.zeroize();
    }
}

impl Drop for Session {
    #[total]
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for Session {}
```

## Prove with it

The trait has a ghost member, `zeroed`, which says what `zeroize` leaves, and one contract:

```rattle
pub trait Zeroize {
    ghost zeroed: { Self → Self };

    fn zeroize(&mut self)
        ensures { self.new ≡ zeroed self.old };
}
```

| Type | `zeroed` |
|:--|:--|
| An unsigned integer | `λ _. 0` |
| A signed integer | `λ _. pos 0` |
| `bool`, `char` | `λ _. false`, `λ _. 0` |
| `f32`, `f64` | The float whose bits are all 0 |
| `[Z; N]` | `map Z-Zeroize.zeroed` |
| A tuple | Each part by its own `zeroed` |
| `Option<Z>` | `λ _. None` |
| `Vec<Z>`, `String` | `λ _. []` |
| `Zeroizing<Z>` | `Z-Zeroize.zeroed`; a contract sees the wrapper as its value |

| After | The fact is |
|:--|:--|
| `key.zeroize()` on a `[u8; 32]` | `known.zeroize.ensures.value : key.new ≡ map (λ _. 0) key.old` |
| `zeroize::zeroize_bytes(bytes)` | `known.zeroize_bytes.ensures.value : bytes.new ≡ replicate (length bytes.old) 0` |
| `zeroize::zeroize_slice(items)` | `known.zeroize_slice.ensures.value : items.new ≡ map Z-Zeroize.zeroed items.old` |
| `Zeroizing::new(value)` | `known.new.ensures.value : result ≡ value` |

`Rattle.zeroize.specs.Lemmas` turns the `map` into what a caller wants:

| Lemma | Says |
|:--|:--|
| `same-zero z items` | `map (λ _. z) items ≡ replicate (length items) z` |
| `same-length f items` | `length (map f items) ≡ length items` |
| `each-zeroed f items i x found` | `get_elem? (map f items) i ≡ Some (f x)`, from `found : get_elem? items i ≡ Some x` |

So for an array of 32 bytes, as in [`example/proofs/Lib.antt`](../../example/proofs/Lib.antt):

```antt
spend-returns-clause-wiped known =
    known.zeroize.ensures.value ∙ same-zero 0 known.args.key.old ∙ ap (λ n. replicate n 0) known.ranges.key-length
```

When a `Zeroizing<Z>` is dropped, the `Drop` trait's `dropped` is `λ it. Z-Drop.dropped (Z-Zeroize.zeroed it)`: what
is handed on is the zeroized value.

In a generic function, the facts name the member through the bound: `Z-Zeroize.zeroed` in a clause, and
`generics.Z-Zeroize.zeroed` in a proof.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- A proof doesn't show that the stores are in the executable. To see that for the user's own function, build it with
  `o3 = True` and read the disassembly (`objdump -d -M intel`), or copy a check from
  [`tests/kept_stores`](../../tests/kept_stores), which reads the memory afterwards.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
