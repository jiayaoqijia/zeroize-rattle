// Copyright 2026 The zeroize-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `zeroize` 1.9.2.
//!
//! A case is a line `KIND INPUT OUTPUT`. INPUT and OUTPUT are bytes in hexadecimal, or `-` for none. INPUT says
//! what the value is before `zeroize`, and OUTPUT what the Rust crate leaves. Numbers are written with the least
//! significant byte first. The kinds are:
//!
//! - `u1 u2 u4 u8 ug us`, `i1 i2 i4 i8 ig is`: the unsigned and signed integers of 1 to 16 bytes, and of a word
//! - `bo ch f4 f8 un`: `bool`, `char` as a `u32`, the floats as their bits, and `()`
//! - `a0 a1 a5 ag aw ax a6`: `[u8; N]` for N = 0, 1, 5, 16, 32, 33 and 64
//! - `w8`: `[u32; 8]`. `n3`: `[[u8; 2]; 3]`. `oa`: `[Option<u8>; 4]`, each as a flag and a byte, and then only flags
//! - `sl`: a slice of bytes, by `Zeroize` on `[u8]`. `ws`: a slice of `u16`. `im`: a slice by `iter_mut().zeroize()`
//! - `zb`: `zeroize_bytes`
//! - `op`: `Option<u32>`, as a flag and four bytes. OUTPUT is the flag.
//! - `ov`: `Option<Vec<u8>>`, as a flag and the bytes. OUTPUT is the flag.
//! - `t1` to `t9` and `ta`: tuples of 1 to 10 parts, which are `u8 u16 u32 u64 i8 bool i16 i32 i64 [u8; 2]`
//! - `ve vw`: `Vec<u8>` and `Vec<u32>`. OUTPUT is the length as 8 bytes, and then 1 if the capacity is the same.
//! - `vv`: `Vec<Vec<u8>>`, with the input cut into rows of 3 bytes. OUTPUT as for `ve`.
//! - `st`: `String`. OUTPUT as for `ve`.
//! - `zg`: `Zeroizing<[u8; 8]>` after its own `zeroize`. `zv`: `Zeroizing<Vec<u8>>` likewise, OUTPUT as for `ve`
//! - `zd`: what `Deref` reads from a `Zeroizing<[u8; 8]>`. `zm`: the same after 170 is written to byte 0 by `DerefMut`

use std::io::Write;
use zeroize::{Zeroize, Zeroizing};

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

    fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }

    fn bytes(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| self.next() as u8).collect()
    }
}

fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".to_string();
    }
    bytes.iter().map(|byte| format!("{:02x}", byte)).collect()
}

fn array<const N: usize>(bytes: &[u8]) -> [u8; N] {
    let mut array = [0u8; N];
    array.copy_from_slice(&bytes[..N]);
    array
}

fn after_array<const N: usize>(bytes: &[u8]) -> Vec<u8> {
    let mut value: [u8; N] = array(bytes);
    value.zeroize();
    value.to_vec()
}

// The length, and whether the capacity is what it was.
fn shape(len: usize, capacity: usize, before: usize) -> Vec<u8> {
    let mut out = (len as u64).to_le_bytes().to_vec();
    out.push((capacity == before) as u8);
    out
}

macro_rules! number {
    ($ty:ty, $bytes:expr) => {{
        let mut value = <$ty>::from_le_bytes(array($bytes));
        value.zeroize();
        value.to_le_bytes().to_vec()
    }};
}


fn tuple(parts: usize, b: &[u8]) -> Vec<u8> {
    let p0 = b[0];
    let p1 = u16::from_le_bytes(array(&b[1..]));
    let p2 = u32::from_le_bytes(array(&b[3..]));
    let p3 = u64::from_le_bytes(array(&b[7..]));
    let p4 = b[15] as i8;
    let p5 = b[16] & 1 == 1;
    let p6 = i16::from_le_bytes(array(&b[17..]));
    let p7 = i32::from_le_bytes(array(&b[19..]));
    let p8 = i64::from_le_bytes(array(&b[23..]));
    let p9: [u8; 2] = array(&b[31..]);
    let mut out = Vec::new();
    macro_rules! put {
        ($value:expr, $($index:tt)*) => {{
            let mut value = $value;
            value.zeroize();
            $(out.extend_from_slice(&part(&value.$index));)*
        }};
    }
    match parts {
        1 => put!((p0,), 0),
        2 => put!((p0, p1), 0 1),
        3 => put!((p0, p1, p2), 0 1 2),
        4 => put!((p0, p1, p2, p3), 0 1 2 3),
        5 => put!((p0, p1, p2, p3, p4), 0 1 2 3 4),
        6 => put!((p0, p1, p2, p3, p4, p5), 0 1 2 3 4 5),
        7 => put!((p0, p1, p2, p3, p4, p5, p6), 0 1 2 3 4 5 6),
        8 => put!((p0, p1, p2, p3, p4, p5, p6, p7), 0 1 2 3 4 5 6 7),
        9 => put!((p0, p1, p2, p3, p4, p5, p6, p7, p8), 0 1 2 3 4 5 6 7 8),
        _ => put!((p0, p1, p2, p3, p4, p5, p6, p7, p8, p9), 0 1 2 3 4 5 6 7 8 9),
    }
    out
}

trait Part {
    fn bytes(&self) -> Vec<u8>;
}

macro_rules! parts {
    ($($ty:ty),*) => {$(
        impl Part for $ty {
            fn bytes(&self) -> Vec<u8> {
                self.to_le_bytes().to_vec()
            }
        }
    )*};
}

parts!(u8, u16, u32, u64, i8, i16, i32, i64);

impl Part for bool {
    fn bytes(&self) -> Vec<u8> {
        vec![*self as u8]
    }
}

impl Part for [u8; 2] {
    fn bytes(&self) -> Vec<u8> {
        self.to_vec()
    }
}

fn part<P: Part>(value: &P) -> Vec<u8> {
    value.bytes()
}

fn answer(kind: &str, b: &[u8]) -> Vec<u8> {
    match kind {
        "u1" => number!(u8, b),
        "u2" => number!(u16, b),
        "u4" => number!(u32, b),
        "u8" => number!(u64, b),
        "ug" => number!(u128, b),
        "us" => number!(usize, b),
        "i1" => number!(i8, b),
        "i2" => number!(i16, b),
        "i4" => number!(i32, b),
        "i8" => number!(i64, b),
        "ig" => number!(i128, b),
        "is" => number!(isize, b),
        "bo" => {
            let mut value = b[0] == 1;
            value.zeroize();
            vec![value as u8]
        }
        "ch" => {
            let mut value = char::from_u32(u32::from_le_bytes(array(b))).unwrap();
            value.zeroize();
            (value as u32).to_le_bytes().to_vec()
        }
        "f4" => {
            let mut value = f32::from_bits(u32::from_le_bytes(array(b)));
            value.zeroize();
            value.to_bits().to_le_bytes().to_vec()
        }
        "f8" => {
            let mut value = f64::from_bits(u64::from_le_bytes(array(b)));
            value.zeroize();
            value.to_bits().to_le_bytes().to_vec()
        }
        "un" => {
            let mut value = ();
            value.zeroize();
            Vec::new()
        }
        "a0" => after_array::<0>(b),
        "a1" => after_array::<1>(b),
        "a5" => after_array::<5>(b),
        "ag" => after_array::<16>(b),
        "aw" => after_array::<32>(b),
        "ax" => after_array::<33>(b),
        "a6" => after_array::<64>(b),
        "w8" => {
            let mut value = [0u32; 8];
            for i in 0..8 {
                value[i] = u32::from_le_bytes(array(&b[4 * i..]));
            }
            value.zeroize();
            value.iter().flat_map(|word| word.to_le_bytes()).collect()
        }
        "n3" => {
            let mut value: [[u8; 2]; 3] = [array(b), array(&b[2..]), array(&b[4..])];
            value.zeroize();
            value.concat()
        }
        "oa" => {
            let mut value = [None; 4];
            for i in 0..4 {
                if b[2 * i] == 1 {
                    value[i] = Some(b[2 * i + 1]);
                }
            }
            value.zeroize();
            value.iter().map(|item| item.is_some() as u8).collect()
        }
        "sl" => {
            let mut value = b.to_vec();
            value.as_mut_slice().zeroize();
            value
        }
        "im" => {
            let mut value = b.to_vec();
            value.iter_mut().zeroize();
            value
        }
        "ws" => {
            let mut value: Vec<u16> = b.chunks(2).map(|pair| u16::from_le_bytes(array(pair))).collect();
            value.as_mut_slice().zeroize();
            value.iter().flat_map(|word| word.to_le_bytes()).collect()
        }
        "zb" => {
            let mut value = b.to_vec();
            zeroize::zeroize_bytes(&mut value);
            value
        }
        "op" => {
            let mut value = if b[0] == 1 { Some(u32::from_le_bytes(array(&b[1..]))) } else { None };
            value.zeroize();
            vec![value.is_some() as u8]
        }
        "ov" => {
            let mut value = if b[0] == 1 { Some(b[1..].to_vec()) } else { None };
            value.zeroize();
            vec![value.is_some() as u8]
        }
        "ve" => {
            let mut value = Vec::with_capacity(b.len() + 7);
            value.extend_from_slice(b);
            let before = value.capacity();
            value.zeroize();
            shape(value.len(), value.capacity(), before)
        }
        "vw" => {
            let mut value: Vec<u32> = Vec::with_capacity(b.len() / 4 + 3);
            value.extend(b.chunks(4).map(|word| u32::from_le_bytes(array(word))));
            let before = value.capacity();
            value.zeroize();
            shape(value.len(), value.capacity(), before)
        }
        "vv" => {
            let mut value: Vec<Vec<u8>> = Vec::with_capacity(b.len() / 3 + 2);
            value.extend(b.chunks(3).map(|row| row.to_vec()));
            let before = value.capacity();
            value.zeroize();
            shape(value.len(), value.capacity(), before)
        }
        "st" => {
            let mut value = String::with_capacity(b.len() + 5);
            value.push_str(std::str::from_utf8(b).unwrap());
            let before = value.capacity();
            value.zeroize();
            shape(value.len(), value.capacity(), before)
        }
        "zg" => {
            let mut value = Zeroizing::new(array::<8>(b));
            value.zeroize();
            value.to_vec()
        }
        "zv" => {
            let mut value = Zeroizing::new(Vec::with_capacity(b.len() + 7));
            value.extend_from_slice(b);
            let before = value.capacity();
            value.zeroize();
            shape(value.len(), value.capacity(), before)
        }
        "zd" => {
            let value = Zeroizing::new(array::<8>(b));
            value.to_vec()
        }
        "zm" => {
            let mut value = Zeroizing::new(array::<8>(b));
            value[0] = 170;
            value.to_vec()
        }
        _ => tuple(if kind == "ta" { 10 } else { (kind.as_bytes()[1] - b'0') as usize }, b),
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    let mut random = Random { state: 0x7a65_726f_697a_65 };
    let mut out = Vec::new();
    let mut count = 0;
    let fixed: [(&str, usize); 34] = [
        ("u1", 1), ("u2", 2), ("u4", 4), ("u8", 8), ("ug", 16), ("us", 8),
        ("i1", 1), ("i2", 2), ("i4", 4), ("i8", 8), ("ig", 16), ("is", 8),
        ("f4", 4), ("f8", 8), ("un", 0),
        ("a0", 0), ("a1", 1), ("a5", 5), ("ag", 16), ("aw", 32), ("ax", 33), ("a6", 64),
        ("w8", 32), ("n3", 6), ("zg", 8), ("zd", 8), ("zm", 8),
        ("t1", 33), ("t2", 33), ("t3", 33), ("t4", 33), ("t5", 33), ("t6", 33), ("t7", 33),
    ];
    let mut case = |kind: &str, input: &[u8]| {
        let output = answer(kind, input);
        writeln!(out, "{} {} {}", kind, hex(input), hex(&output)).unwrap();
        count += 1;
    };
    for round in 0..40 {
        for &(kind, len) in fixed.iter() {
            let mut input = random.bytes(len);
            if round < 2 {
                // All zeros, and all ones.
                input = vec![if round == 0 { 0 } else { 255 }; len];
            }
            case(kind, &input);
        }
        for kind in ["t8", "t9", "ta"] {
            case(kind, &random.bytes(33));
        }
        case("bo", &[(round % 2) as u8]);
        let scalar = [0u32, 0x41, 0x7f, 0xe9, 0x4e2d, 0xd7ff, 0xe000, 0x1f600, 0x10ffff][round % 9];
        case("ch", &scalar.to_le_bytes());
        for kind in ["sl", "im", "zb", "ve", "zv"] {
            let len = if round == 0 { 0 } else { random.below(100) };
            case(kind, &random.bytes(len));
        }
        let len = random.below(20);
        case("ws", &random.bytes(2 * len));
        let len = random.below(20);
        case("vw", &random.bytes(4 * len));
        let len = random.below(12);
        case("vv", &random.bytes(3 * len));
        let mut flags = random.bytes(8);
        for i in 0..4 {
            flags[2 * i] &= 1;
        }
        case("oa", &flags);
        let mut option = random.bytes(5);
        option[0] = (round % 2) as u8;
        case("op", &option);
        let len = random.below(30);
        let mut inner = random.bytes(1 + len);
        inner[0] = ((round / 2) % 2) as u8;
        case("ov", &inner);
        let words = ["", "a", "hunter2", "pässwörd", "密码", "🔑 key", "correct horse battery staple"];
        let mut text = words[round % 7].to_string();
        for _ in 0..random.below(4) {
            text.push_str(words[random.below(7)]);
        }
        case("st", text.as_bytes());
    }
    std::fs::write(&path, &out).expect("cannot write the file");
    println!("oracle: {} cases", count);
}
