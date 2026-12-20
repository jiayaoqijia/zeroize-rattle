// Copyright 2026 The zeroize-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

use zeroize::{Zeroize, Zeroizing, zeroize_bytes, zeroize_slice};

fn digit(c: u8) -> u8 {
    if c <= b'9' { c - b'0' } else { c - b'a' + 10 }
}

// The bytes that a field of the file stands for.
fn unhex(text: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::new();
    if text == b"-" {
        return bytes;
    }
    let mut i = 0;
    while i + 1 < text.len() {
        bytes.push(digit(text[i]) * 16 + digit(text[i + 1]));
        i += 2;
    }
    bytes
}

// The number whose bytes these are, least significant first.
fn number(bytes: &[u8], count: usize) -> u128 {
    let mut value: u128 = 0;
    for i in 0..count {
        value |= (bytes[i] as u128) << (8 * i);
    }
    value
}

// The first `count` bytes of a number.
fn put(out: &mut Vec<u8>, value: u128, count: usize) {
    for i in 0..count {
        out.push((value >> (8 * i)) as u8);
    }
}

fn array<const N: usize>(bytes: &[u8]) -> [u8; N] {
    let mut array = [0u8; N];
    for i in 0..N {
        array[i] = bytes[i];
    }
    array
}

fn after_array<const N: usize>(bytes: &[u8]) -> Vec<u8> {
    let mut value: [u8; N] = array(bytes);
    value.zeroize();
    let mut out = Vec::new();
    out.extend_from_slice(&value);
    out
}

// The length, and whether the capacity is what it was.
fn shape(len: usize, capacity: usize, before: usize) -> Vec<u8> {
    let mut out = Vec::new();
    put(&mut out, len as u128, 8);
    out.push((capacity == before) as u8);
    out
}

fn tuple(parts: usize, b: &[u8]) -> Vec<u8> {
    let p0 = b[0];
    let p1 = number(&b[1..], 2) as u16;
    let p2 = number(&b[3..], 4) as u32;
    let p3 = number(&b[7..], 8) as u64;
    let p4 = b[15] as i8;
    let p5 = b[16] & 1 == 1;
    let p6 = number(&b[17..], 2) as u16 as i16;
    let p7 = number(&b[19..], 4) as u32 as i32;
    let p8 = number(&b[23..], 8) as u64 as i64;
    let p9: [u8; 2] = array(&b[31..]);
    let mut out = Vec::new();
    // What the first `parts` of these are after `zeroize`, written in order.
    let mut q = (p0, p1, p2, p3, p4, p5, p6, p7, p8, p9);
    match parts {
        1 => {
            let mut t = (p0,);
            t.zeroize();
            q.0 = t.0;
        }
        2 => {
            let mut t = (p0, p1);
            t.zeroize();
            (q.0, q.1) = t;
        }
        3 => {
            let mut t = (p0, p1, p2);
            t.zeroize();
            (q.0, q.1, q.2) = t;
        }
        4 => {
            let mut t = (p0, p1, p2, p3);
            t.zeroize();
            (q.0, q.1, q.2, q.3) = t;
        }
        5 => {
            let mut t = (p0, p1, p2, p3, p4);
            t.zeroize();
            (q.0, q.1, q.2, q.3, q.4) = t;
        }
        6 => {
            let mut t = (p0, p1, p2, p3, p4, p5);
            t.zeroize();
            (q.0, q.1, q.2, q.3, q.4, q.5) = t;
        }
        7 => {
            let mut t = (p0, p1, p2, p3, p4, p5, p6);
            t.zeroize();
            (q.0, q.1, q.2, q.3, q.4, q.5, q.6) = t;
        }
        8 => {
            let mut t = (p0, p1, p2, p3, p4, p5, p6, p7);
            t.zeroize();
            (q.0, q.1, q.2, q.3, q.4, q.5, q.6, q.7) = t;
        }
        9 => {
            let mut t = (p0, p1, p2, p3, p4, p5, p6, p7, p8);
            t.zeroize();
            (q.0, q.1, q.2, q.3, q.4, q.5, q.6, q.7, q.8) = t;
        }
        _ => q.zeroize(),
    }
    put(&mut out, q.0 as u128, 1);
    if parts > 1 {
        put(&mut out, q.1 as u128, 2);
    }
    if parts > 2 {
        put(&mut out, q.2 as u128, 4);
    }
    if parts > 3 {
        put(&mut out, q.3 as u128, 8);
    }
    if parts > 4 {
        put(&mut out, q.4 as u8 as u128, 1);
    }
    if parts > 5 {
        out.push(q.5 as u8);
    }
    if parts > 6 {
        put(&mut out, q.6 as u16 as u128, 2);
    }
    if parts > 7 {
        put(&mut out, q.7 as u32 as u128, 4);
    }
    if parts > 8 {
        put(&mut out, q.8 as u64 as u128, 8);
    }
    if parts > 9 {
        out.extend_from_slice(&q.9);
    }
    out
}

// What this library leaves for a case.
fn answer(kind: &[u8], b: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    match kind {
        b"u1" => {
            let mut value = number(b, 1) as u8;
            value.zeroize();
            put(&mut out, value as u128, 1);
        }
        b"u2" => {
            let mut value = number(b, 2) as u16;
            value.zeroize();
            put(&mut out, value as u128, 2);
        }
        b"u4" => {
            let mut value = number(b, 4) as u32;
            value.zeroize();
            put(&mut out, value as u128, 4);
        }
        b"u8" => {
            let mut value = number(b, 8) as u64;
            value.zeroize();
            put(&mut out, value as u128, 8);
        }
        b"ug" => {
            let mut value = number(b, 16);
            value.zeroize();
            put(&mut out, value, 16);
        }
        b"us" => {
            let mut value = number(b, 8) as usize;
            value.zeroize();
            put(&mut out, value as u128, 8);
        }
        b"i1" => {
            let mut value = number(b, 1) as u8 as i8;
            value.zeroize();
            put(&mut out, value as u8 as u128, 1);
        }
        b"i2" => {
            let mut value = number(b, 2) as u16 as i16;
            value.zeroize();
            put(&mut out, value as u16 as u128, 2);
        }
        b"i4" => {
            let mut value = number(b, 4) as u32 as i32;
            value.zeroize();
            put(&mut out, value as u32 as u128, 4);
        }
        b"i8" => {
            let mut value = number(b, 8) as u64 as i64;
            value.zeroize();
            put(&mut out, value as u64 as u128, 8);
        }
        b"ig" => {
            let mut value = number(b, 16) as i128;
            value.zeroize();
            put(&mut out, value as u128, 16);
        }
        b"is" => {
            let mut value = number(b, 8) as u64 as isize;
            value.zeroize();
            put(&mut out, value as usize as u128, 8);
        }
        b"bo" => {
            let mut value = b[0] == 1;
            value.zeroize();
            out.push(value as u8);
        }
        b"ch" => {
            let mut value = char::from_u32(number(b, 4) as u32).unwrap();
            value.zeroize();
            put(&mut out, value as u32 as u128, 4);
        }
        b"f4" => {
            let mut value = f32::from_bits(number(b, 4) as u32);
            value.zeroize();
            put(&mut out, value.to_bits() as u128, 4);
        }
        b"f8" => {
            let mut value = f64::from_bits(number(b, 8) as u64);
            value.zeroize();
            put(&mut out, value.to_bits() as u128, 8);
        }
        b"un" => {
            let mut value = ();
            value.zeroize();
        }
        b"a0" => return after_array::<0>(b),
        b"a1" => return after_array::<1>(b),
        b"a5" => return after_array::<5>(b),
        b"ag" => return after_array::<16>(b),
        b"aw" => return after_array::<32>(b),
        b"ax" => return after_array::<33>(b),
        b"a6" => return after_array::<64>(b),
        b"w8" => {
            let mut value = [0u32; 8];
            for i in 0..8 {
                value[i] = number(&b[4 * i..], 4) as u32;
            }
            value.zeroize();
            for i in 0..8 {
                put(&mut out, value[i] as u128, 4);
            }
        }
        b"n3" => {
            let mut value: [[u8; 2]; 3] = [array(b), array(&b[2..]), array(&b[4..])];
            value.zeroize();
            for row in value.iter() {
                out.extend_from_slice(row);
            }
        }
        b"oa" => {
            let mut value: [Option<u8>; 4] = [None; 4];
            for i in 0..4 {
                if b[2 * i] == 1 {
                    value[i] = Some(b[2 * i + 1]);
                }
            }
            value.zeroize();
            for item in value.iter() {
                out.push(item.is_some() as u8);
            }
        }
        b"sl" | b"im" => {
            out.extend_from_slice(b);
            zeroize_slice(out.as_mut_slice());
        }
        b"ws" => {
            let mut value: Vec<u16> = Vec::new();
            let mut i = 0;
            while i < b.len() {
                value.push(number(&b[i..], 2) as u16);
                i += 2;
            }
            zeroize_slice(value.as_mut_slice());
            for &word in value.iter() {
                put(&mut out, word as u128, 2);
            }
        }
        b"zb" => {
            out.extend_from_slice(b);
            zeroize_bytes(out.as_mut_slice());
        }
        b"op" => {
            let mut value = if b[0] == 1 { Some(number(&b[1..], 4) as u32) } else { None };
            value.zeroize();
            out.push(value.is_some() as u8);
        }
        b"ov" => {
            let mut value = None;
            if b[0] == 1 {
                let mut inner = Vec::new();
                inner.extend_from_slice(&b[1..]);
                value = Some(inner);
            }
            value.zeroize();
            out.push(value.is_some() as u8);
        }
        b"ve" => {
            let mut value: Vec<u8> = Vec::with_capacity(b.len() + 7);
            value.extend_from_slice(b);
            let before = value.capacity();
            value.zeroize();
            return shape(value.len(), value.capacity(), before);
        }
        b"vw" => {
            let mut value: Vec<u32> = Vec::with_capacity(b.len() / 4 + 3);
            let mut i = 0;
            while i < b.len() {
                value.push(number(&b[i..], 4) as u32);
                i += 4;
            }
            let before = value.capacity();
            value.zeroize();
            return shape(value.len(), value.capacity(), before);
        }
        b"vv" => {
            let mut value: Vec<Vec<u8>> = Vec::with_capacity(b.len() / 3 + 2);
            let mut i = 0;
            while i < b.len() {
                let mut row = Vec::new();
                row.extend_from_slice(&b[i..i + 3]);
                value.push(row);
                i += 3;
            }
            let before = value.capacity();
            value.zeroize();
            return shape(value.len(), value.capacity(), before);
        }
        b"st" => {
            let mut value = String::with_capacity(b.len() + 5);
            value.push_str(std::str::from_utf8(b).unwrap());
            let before = value.capacity();
            value.zeroize();
            return shape(value.len(), value.capacity(), before);
        }
        b"zg" => {
            let mut value = Zeroizing::new(array::<8>(b));
            value.zeroize();
            out.extend_from_slice(&value[..]);
        }
        b"zv" => {
            let mut value = Zeroizing::new(Vec::<u8>::with_capacity(b.len() + 7));
            value.extend_from_slice(b);
            let before = value.capacity();
            value.zeroize();
            return shape(value.len(), value.capacity(), before);
        }
        b"zd" => {
            let value = Zeroizing::new(array::<8>(b));
            out.extend_from_slice(&value[..]);
        }
        b"zm" => {
            let mut value = Zeroizing::new(array::<8>(b));
            value[0] = 170;
            out.extend_from_slice(&value[..]);
        }
        _ => return tuple(if kind == b"ta" { 10 } else { (kind[1] - b'0') as usize }, b),
    }
    out
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut from = 0;
    let mut line = 1;
    while from < data.len() {
        let mut end = from;
        while end < data.len() && data[end] != b'\n' {
            end += 1;
        }
        let mut first = from;
        while data[first] != b' ' {
            first += 1;
        }
        let mut second = first + 1;
        while data[second] != b' ' {
            second += 1;
        }
        let input = unhex(&data[first + 1..second]);
        let expected = unhex(&data[second + 1..end]);
        if answer(&data[from..first], &input) == expected {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong: the case on line {}", line);
        }
        from = end + 1;
        line += 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
