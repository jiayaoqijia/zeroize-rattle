// Copyright 2026 The zeroize-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times zeroizing. This file also compiles against the Rust crate `zeroize`, with which it compares: see README.md.

use std::hint::black_box;
use std::time::Instant;
use zeroize::{Zeroize, Zeroizing, zeroize_bytes};

const RUNS: usize = 9;

// `best` is the time of all rounds together.
fn report(name: &str, size: &str, best: u64, rounds: usize) {
    let tenths = best * 10 / rounds as u64;
    println!("{:<28} {:<8} {:>9}.{} ns", name, size, tenths / 10, tenths % 10);
}

fn array<const N: usize>(size: &str, rounds: usize) {
    let mut key = [7u8; N];
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            key[0] = 1;
            black_box(&mut key).zeroize();
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("[u8; N].zeroize()", size, best, rounds);
}

fn bytes(size: &str, len: usize, rounds: usize) {
    let mut data: Vec<u8> = Vec::new();
    data.resize(len, 7);
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            data[0] = 1;
            zeroize_bytes(black_box(&mut data));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("zeroize_bytes", size, best, rounds);
}

// A vector is empty after `zeroize`, so each round fills it again. The second line is the filling alone.
fn vector(size: &str, len: usize, rounds: usize) {
    let mut source: Vec<u8> = Vec::new();
    source.resize(len, 7);
    let mut data: Vec<u8> = Vec::with_capacity(len);
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            data.extend_from_slice(black_box(&source));
            black_box(&mut data).zeroize();
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("Vec<u8>: fill and zeroize", size, best, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            data.extend_from_slice(black_box(&source));
            black_box(&mut data).clear();
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("Vec<u8>: fill and clear", size, best, rounds);
}

fn text(size: &str, len: usize, rounds: usize) {
    let mut source = String::new();
    for _ in 0..len {
        source.push('k');
    }
    let mut data = String::with_capacity(len);
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            data.push_str(black_box(&source));
            black_box(&mut data).zeroize();
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("String: fill and zeroize", size, best, rounds);
}

fn others(rounds: usize) {
    let mut word = 7u64;
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            word |= 1;
            black_box(&mut word).zeroize();
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("u64.zeroize()", "8 bytes", best, rounds);

    let mut words = [7u64; 4];
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            words[0] = 1;
            black_box(&mut words).zeroize();
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("[u64; 4].zeroize()", "32 bytes", best, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let key = Zeroizing::new(black_box([7u8; 32]));
            black_box(&key);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("Zeroizing<[u8; 32]>, dropped", "32 bytes", best, rounds);
}

pub fn all() {
    others(1000000);
    array::<32>("32 bytes", 1000000);
    array::<1024>("1 KiB", 100000);
    bytes("32 bytes", 32, 1000000);
    bytes("1 KiB", 1024, 1000000);
    bytes("1 MiB", 1048576, 500);
    vector("32 bytes", 32, 1000000);
    vector("1 KiB", 1024, 100000);
    vector("1 MiB", 1048576, 100);
    text("1 KiB", 1024, 100000);
}
