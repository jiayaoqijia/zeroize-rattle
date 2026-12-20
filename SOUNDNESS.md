# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**After `zeroize()`, the value is what its type's `zeroed` says.** The trait `Zeroize` has that one contract, in
[`zeroize/src/lib.rt`](zeroize/src/lib.rt), and each impl says what `zeroed` is: 0 for a number, `false`, the character
0, each element of an array and each part of a tuple zeroized, `None` for an `Option`, and empty for a `Vec` and a
`String`.

For an `Option`, a `Vec` and a `String` that is all the contract says. That what they held was overwritten before
they were emptied is in the code and in no contract: a `Vec` that is only cleared passes the build too. The test
`tests/kept_stores` checks it.

**`zeroize_slice` and `zeroize_bytes` leave each element zeroized**, in a slice of the same length.

**`Zeroizing<Z>` is its value.** `new` gives it, `Deref` reads it and `DerefMut` writes it. When the wrapper is
dropped, what is handed on to be dropped is the zeroized value.

**A type that zeroizes a slice in one fill does zeroize it.** `zeroize_in_bulk` leaves the slice zeroized if it says
yes, and as it was if it says no.

**They never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test`, `tests/kept_stores` and `bench`. None reads or writes out of bounds, or uses freed or
uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate has `unsafe` code, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Are the stores of the zeros in the executable? | **Not proved, and no contract can say it.** [`tests/kept_stores`](tests/kept_stores) reads the memory afterwards, in the optimized build and in the plain one. The [README](README.md#are-the-stores-kept) says what was checked |
| Is the room of a `Vec` or a `String` beyond its length overwritten? | The code does it, and the same test reads that room. A contract sees a `Vec` as the list of its elements, and nothing beyond |
| Are the bytes zero, and not just the value? | For numbers, the value 0 is zero bytes. For an `Option` or a tuple, bytes that belong to no value (padding, or what an earlier `Some` left) have no contract, and may keep what they held |
| Are there copies elsewhere? | Nothing. Moves, reallocation, registers, the stack, swap and core dumps are outside, as in the Rust crate |
| Does `zeroize_stack` clear the frames that held a secret? | Nothing. It has no contract |
| Does it behave as the Rust crate does? | 2,040 cases leave the same values. The contracts say nothing of the crate |
| Is it fast? Does the time depend on the data? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

The proof of an executable holds for the executable with the stores and would hold for one without them. That is why
the first row is a test.

## What the proofs rest on

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. Each
  `ghost zeroed` in [`zeroize/src`](zeroize/src) is one line.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- Rattle makes no claim that old bytes stay secret, and has no volatile write. The barrier that this library uses,
  `black_box`, is documented as advice to an optimizer.
- The proofs and the test of the stores were checked with commit `3237c1496` of Rattle only, and on one kind of
  machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none. For the stores, run both programs of `tests/kept_stores`, and read the disassembly of your own
program with `objdump -d -M intel`.
