# Security

**Don't use this in production.** It is a research project, nobody has audited it, and only the newest commit on `main`
gets fixes.

## Report a bug

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/zeroize-rattle/security/advisories/new),
and not in a public issue. Say which commit you used, and give the value or the code that shows the bug.

These count as security bugs:

- A value that isn't zero after `zeroize`, or a contract that is proved but says the wrong thing or too little.
- An optimized program in which the stores of a `zeroize` are missing, so that the old bytes can still be read from the
  place where the value lay. Please send the source and the disassembly, with the commit of Rattle.
- Room of a `Vec` or a `String` that still holds old bytes after `zeroize`.
- Undefined behaviour in a program that Rattle has verified, or a proof that rests on an axiom.

These are known, so they need no report. The [README](README.md#what-nobody-promises) says more about each:

- Copies that a move, a reallocation, a register or the stack left behind aren't zeroized. Neither are swap and core
  dumps.
- That the stores are kept is tested and not proved, and Rattle itself doesn't claim that old bytes stay secret.
- The proofs say nothing about time, memory use or timing attacks, and a program can end because it has no stack or
  heap left.

Bugs in the compiler, the proof checker or the standard library belong to
[Rattle](https://github.com/anthropics/rattle).
