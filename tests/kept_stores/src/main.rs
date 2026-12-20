// Copyright 2026 The zeroize-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Checks what no contract can say: that the zeroing writes are still in the compiled program.
//
// Each function below puts a pattern into a buffer of its own, uses it, zeroizes it and returns. The program then
// reads its own dead stack through /proc/self/mem and looks for the pattern. Two functions that don't zeroize show
// that the read would find it. The second half does the same for the heap, with the room of a vector beyond its
// length.

use std::fs::File;
use std::hint::black_box;
use std::os::fd::AsRawFd;
use std::os::linux::pread64;
use zeroize::{Zeroize, Zeroizing, zeroize_bytes, zeroize_slice};

const DEPTH: u32 = 1024;
const PAGE: usize = 4096;
const PAGES: usize = 512;

// Byte `i` of the pattern. No copy of the pattern is kept in memory, so a match is the buffer under test.
#[inline(never)]
fn pattern(seed: u8, i: usize) -> u8 {
    seed.wrapping_mul(37).wrapping_add((i as u8).wrapping_mul(11)) | 0x80
}

#[inline(never)]
fn mix(key: &[u8]) -> u64 {
    let mut sum: u64 = 0;
    for &byte in key.iter() {
        sum = sum.wrapping_mul(31).wrapping_add(byte as u64);
    }
    sum
}

fn fill(key: &mut [u8], seed: u8) {
    for i in 0..key.len() {
        key[i] = pattern(seed, i);
    }
}

// ---- The functions under test. Each is one frame, deep in the stack.

#[inline(never)]
fn left_alone(seed: u8) -> u64 {
    let mut key = [0u8; 32];
    fill(&mut key, seed);
    mix(&key)
}

// Plain stores of zeros, with no barrier: the optimizer may drop them.
#[inline(never)]
fn only_assigned(seed: u8) -> u64 {
    let mut key = [0u8; 32];
    fill(&mut key, seed);
    let sum = mix(&key);
    key = [0u8; 32];
    sum
}

#[inline(never)]
fn array_zeroized(seed: u8) -> u64 {
    let mut key = [0u8; 32];
    fill(&mut key, seed);
    let sum = mix(&key);
    key.zeroize();
    sum
}

#[inline(never)]
fn bytes_zeroized(seed: u8) -> u64 {
    let mut key = [0u8; 32];
    fill(&mut key, seed);
    let sum = mix(&key);
    zeroize_bytes(&mut key);
    sum
}

#[inline(never)]
fn slice_zeroized(seed: u8) -> u64 {
    let mut key = [0u8; 32];
    fill(&mut key, seed);
    let sum = mix(&key);
    zeroize_slice(&mut key[..]);
    sum
}

#[inline(never)]
fn wrapper_dropped(seed: u8) -> u64 {
    let mut key = Zeroizing::new([0u8; 32]);
    fill(&mut key[..], seed);
    mix(&key[..])
}

#[inline(never)]
fn option_zeroized(seed: u8) -> u64 {
    let mut key = Some([0u8; 32]);
    let mut sum = 0;
    if let Some(bytes) = &mut key {
        fill(bytes, seed);
        sum = mix(bytes);
    }
    key.zeroize();
    sum
}

#[inline(never)]
fn tuple_zeroized(seed: u8) -> u64 {
    let mut pair = ([0u8; 32], 0u64);
    fill(&mut pair.0, seed);
    pair.1 = mix(&pair.0);
    let sum = pair.1;
    pair.zeroize();
    sum
}

#[inline(never)]
fn words_zeroized(seed: u8) -> u64 {
    let mut words = [0u64; 4];
    for i in 0..4 {
        let mut word = 0u64;
        for j in 0..8 {
            word |= (pattern(seed, 8 * i + j) as u64) << (8 * j);
        }
        words[i] = word;
    }
    let sum = words[0] ^ words[1] ^ words[2] ^ black_box(words[3]);
    black_box(&words);
    words.zeroize();
    sum
}

// Each word by the `zeroize` of a `u64`, which is a store and the barrier.
#[inline(never)]
fn each_word_zeroized(seed: u8) -> u64 {
    let mut words = [0u64; 4];
    for i in 0..4 {
        let mut word = 0u64;
        for j in 0..8 {
            word |= (pattern(seed, 8 * i + j) as u64) << (8 * j);
        }
        words[i] = word;
    }
    let sum = words[0] ^ words[1] ^ words[2] ^ black_box(words[3]);
    black_box(&words);
    words[0].zeroize();
    words[1].zeroize();
    words[2].zeroize();
    words[3].zeroize();
    sum
}

// Each byte by the `zeroize` of a `u8`.
#[inline(never)]
fn each_byte_zeroized(seed: u8) -> u64 {
    let mut key = [0u8; 32];
    fill(&mut key, seed);
    let sum = mix(&key);
    for byte in key.iter_mut() {
        byte.zeroize();
    }
    sum
}

fn run(which: u8, seed: u8) -> u64 {
    match which {
        0 => left_alone(seed),
        1 => only_assigned(seed),
        2 => array_zeroized(seed),
        3 => bytes_zeroized(seed),
        4 => slice_zeroized(seed),
        5 => wrapper_dropped(seed),
        6 => option_zeroized(seed),
        7 => tuple_zeroized(seed),
        8 => words_zeroized(seed),
        9 => each_word_zeroized(seed),
        _ => each_byte_zeroized(seed),
    }
}

// Calls `run` far below the frames of the code that reads the stack afterwards.
#[inline(never)]
fn deep(levels: u32, which: u8, seed: u8) -> u64 {
    let mut padding = [0u8; 256];
    padding[1] = seed;
    black_box(&padding);
    let sum = if levels == 0 { run(which, seed) } else { deep(levels - 1, which, seed) };
    // Nothing is called here, so no later frame overwrites what `run` left. Reading `padding` keeps this frame.
    sum.wrapping_add(padding[0] as u64)
}

// ---- Reading this program's own memory

fn read_memory(memory: &File, at: usize, into: &mut [u8]) -> bool {
    pread64(memory.as_raw_fd() as u32, into, at) == into.len() as isize
}

// How often the 32 bytes of the pattern lie in the `PAGES` pages below `top`.
fn count_in_stack(memory: &File, top: usize, seed: u8, stack: &mut Vec<u8>) -> usize {
    let start = top / PAGE * PAGE - (PAGES - 1) * PAGE;
    for page in 0..PAGES {
        let from = page * PAGE;
        if !read_memory(memory, start + from, &mut stack[from..from + PAGE]) {
            for byte in stack[from..from + PAGE].iter_mut() {
                *byte = 0;
            }
        }
    }
    let mut found = 0;
    let mut at = 0;
    while at + 32 <= stack.len() {
        let mut same = 0;
        while same < 32 && stack[at + same] == pattern(seed, same) {
            same += 1;
        }
        if same == 32 {
            found += 1;
        }
        at += 1;
    }
    found
}

struct Tally {
    passed: usize,
    failed: usize,
}

impl Tally {
    fn check(&mut self, name: &str, holds: bool) {
        if holds {
            self.passed += 1;
        } else {
            self.failed += 1;
            println!("wrong: {}", name);
        }
    }
}

// The bytes at an address, or nothing if they can't be read.
fn bytes_at(memory: &File, at: usize, count: usize) -> Vec<u8> {
    let mut bytes = vec![0xffu8; count];
    if !read_memory(memory, at, &mut bytes) {
        bytes.clear();
    }
    bytes
}

fn all_zero(bytes: &[u8], count: usize) -> bool {
    bytes.len() == count && bytes.iter().all(|&byte| byte == 0)
}

// Whether eight or more bytes still hold their byte of the pattern that starts at index `from`. A freed block may
// hold a few words of the allocator's, so single bytes say nothing.
fn has_pattern(bytes: &[u8], seed: u8, from: usize) -> bool {
    let mut same = 0;
    for i in 0..bytes.len() {
        if bytes[i] == pattern(seed, from + i) {
            same += 1;
        }
    }
    same >= 8
}

fn main() {
    let memory = match File::open("/proc/self/mem") {
        Ok(memory) => memory,
        Err(_) => {
            println!("cannot open /proc/self/mem");
            std::process::exit(2);
        }
    };
    let mut tally = Tally { passed: 0, failed: 0 };
    let seed = black_box(std::env::args().count() as u8).wrapping_add(40);
    let marker = 0u8;
    let top = (&marker as *const u8).addr();
    let mut stack = vec![0u8; PAGES * PAGE];
    let names = [
        "left alone", "only assigned", "array.zeroize()", "zeroize_bytes", "zeroize_slice", "Zeroizing dropped",
        "Option.zeroize()", "tuple.zeroize()", "[u64; 4].zeroize()", "u64.zeroize(), four times",
        "u8.zeroize(), 32 times",
    ];

    // ---- The stack
    for which in 0..11u8 {
        let seed = seed.wrapping_add(which);
        let sum = deep(DEPTH, which, seed);
        let found = count_in_stack(&memory, top, seed, &mut stack);
        black_box(sum);
        let name = names[which as usize];
        if which == 0 {
            tally.check("the read finds a buffer that was left alone", found > 0);
        } else if which == 1 {
            // Not a check: it says whether this build removes dead stores.
            println!("note: after plain stores of zeros with no barrier, the pattern is {}", if found > 0 {
                "still there: the compiler removed them"
            } else {
                "gone: the compiler kept them"
            });
        } else {
            tally.check(name, found == 0);
        }
    }

    // ---- The heap: a vector's elements, and the room beyond its length
    {
        let mut bytes: Vec<u8> = Vec::with_capacity(64);
        for i in 0..64 {
            bytes.push(pattern(seed, i));
        }
        bytes.truncate(20);
        let at = bytes.as_slice().as_ptr().addr();
        tally.check("the read finds a vector's stale room", has_pattern(&bytes_at(&memory, at + 20, 44), seed, 20));
        bytes.zeroize();
        tally.check("Vec<u8>: empty", bytes.is_empty());
        tally.check("Vec<u8>: same capacity", bytes.capacity() == 64);
        tally.check("Vec<u8>: same buffer", bytes.as_slice().as_ptr().addr() == at);
        tally.check("Vec<u8>: elements and spare room are zero", all_zero(&bytes_at(&memory, at, 64), 64));
    }
    {
        let mut bytes: Vec<u8> = Vec::with_capacity(64);
        for i in 0..64 {
            bytes.push(pattern(seed, i));
        }
        let at = bytes.as_slice().as_ptr().addr();
        bytes.clear();
        tally.check("Vec<u8> cleared first: the read finds its stale room", has_pattern(&bytes_at(&memory, at, 64), seed, 0));
        bytes.zeroize();
        tally.check("Vec<u8> cleared first: all of the room is zero", all_zero(&bytes_at(&memory, at, 64), 64));
    }
    {
        let mut words: Vec<u64> = Vec::with_capacity(16);
        for i in 0..16 {
            words.push(0x8080_8080_8080_8080 | i as u64);
        }
        words.truncate(3);
        let at = words.as_slice().as_ptr().addr();
        words.zeroize();
        tally.check("Vec<u64>: empty, same capacity", words.is_empty() && words.capacity() == 16);
        tally.check("Vec<u64>: elements and spare room are zero", all_zero(&bytes_at(&memory, at, 128), 128));
    }
    {
        let mut keys: Vec<[u8; 16]> = Vec::with_capacity(4);
        for i in 0..4 {
            let mut key = [0u8; 16];
            fill(&mut key, seed.wrapping_add(i));
            keys.push(key);
        }
        keys.truncate(1);
        let at = keys.as_slice().as_ptr().addr();
        keys.zeroize();
        tally.check("Vec<[u8; 16]>: elements and spare room are zero", all_zero(&bytes_at(&memory, at, 64), 64));
    }
    {
        let mut text = String::with_capacity(48);
        for i in 0..48 {
            text.push((b'a' + (pattern(seed, i) % 26)) as char);
        }
        text.truncate(10);
        let at = text.as_bytes().as_ptr().addr();
        tally.check("the read finds a text's stale room", bytes_at(&memory, at + 10, 38).iter().any(|&byte| byte != 0));
        text.zeroize();
        tally.check("String: empty, same capacity", text.is_empty() && text.capacity() == 48);
        tally.check("String: same buffer", text.as_bytes().as_ptr().addr() == at);
        tally.check("String: bytes and spare room are zero", all_zero(&bytes_at(&memory, at, 48), 48));
    }
    {
        // Elements that own memory: each inner buffer is zeroized before the outer vector drops it.
        let mut rows: Vec<Vec<u8>> = Vec::with_capacity(4);
        let mut places = Vec::new();
        for i in 0..2u8 {
            let mut row: Vec<u8> = Vec::with_capacity(32);
            for j in 0..32 {
                row.push(pattern(seed.wrapping_add(i), j));
            }
            places.push(row.as_slice().as_ptr().addr());
            rows.push(row);
        }
        let at = rows.as_slice().as_ptr().addr();
        rows.zeroize();
        tally.check("Vec<Vec<u8>>: empty, same capacity", rows.is_empty() && rows.capacity() == 4);
        // An inner buffer is freed after it is zeroized. The allocator may write its own words into a free block,
        // so only the pattern has to be gone.
        for i in 0..2 {
            let left = bytes_at(&memory, places[i], 32);
            tally.check("Vec<Vec<u8>>: an inner buffer has no pattern left", !has_pattern(&left, seed.wrapping_add(i as u8), 0));
        }
        black_box(at);
    }
    {
        let mut boxed = Zeroizing::new(Vec::<u8>::with_capacity(32));
        for i in 0..32 {
            boxed.push(pattern(seed, i));
        }
        let at = boxed.as_slice().as_ptr().addr();
        drop(boxed);
        tally.check("Zeroizing<Vec<u8>> dropped: no pattern left", !has_pattern(&bytes_at(&memory, at, 32), seed, 0));
    }

    println!("kept_stores: {} passed, {} failed", tally.passed, tally.failed);
    if tally.failed > 0 {
        std::process::exit(1);
    }
}
