// Copyright 2026 The qrcode-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark. It also compiles against the Rust crate `qrcode`, with which it compares: see README.md.

use qrcode::ec::create_error_correction_code;
use qrcode::{EcLevel, QrCode, Version};
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 15;

fn report(name: &str, count: usize, best: u64) {
    let per = best / count as u64;
    println!("{:<34} {:>10} ns", name, per);
}

fn time<F: FnMut(usize)>(name: &str, count: usize, mut f: F) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for i in 0..count {
            f(black_box(i));
        }
        let took = start.elapsed().as_nanos() as u64;
        if took < best {
            best = took;
        }
    }
    report(name, count, best);
}

pub fn all() {
    let url: &[u8] = b"https://example.com/orders/2026/12/22?id=0042&ref=qr";
    let digits: Vec<u8> = (0..300).map(|i| b'0' + (i * 7 % 10) as u8).collect();
    let mut state: u64 = 20261222;
    let mut block: Vec<u8> = Vec::new();
    for _ in 0..120 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        block.push((state >> 56) as u8);
    }
    let text: Vec<u8> = (0..1000).map(|i| block[i % 120]).collect();
    time("error correction, 120 + 30 bytes", 2000, |_| {
        black_box(create_error_correction_code(black_box(&block[..]), 30));
    });
    time("new, a URL of 52 bytes", 200, |_| {
        black_box(QrCode::new(black_box(url)).unwrap());
    });
    time("new, 300 digits", 100, |_| {
        black_box(QrCode::new(black_box(&digits[..])).unwrap());
    });
    time("with_version 40 at L, 1000 bytes", 10, |_| {
        black_box(QrCode::with_version(black_box(&text[..]), Version::Normal(40), EcLevel::L).unwrap());
    });
    let code = QrCode::new(url).unwrap();
    time("to_debug_str of the URL", 2000, |_| {
        black_box(code.to_debug_str('#', ' '));
    });
}
