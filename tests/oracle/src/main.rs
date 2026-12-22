// Copyright 2026 The qrcode-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes one case a line, with the answer that qrcode 0.15.0 gives: `OP ARGS : ANSWER`. Data and answers in bytes are
// written as `x` and their bytes in hex, a level as 0 to 3 for L, M, Q and H, and an error as its name.
//
//   ec DATA N : CODE             the N bytes of error correction for a block of data
//   bits V LEVEL DATA : BYTES    the data in version V, in its best segments, with the terminator
//   auto LEVEL DATA : V BYTES    the same in the smallest version that holds it
//   code LEVEL DATA : V W MODULES ERRORS   a whole code; MODULES is the dark ones as bits, row by row
//   with V LEVEL DATA : W MODULES          a whole code in version V
//   text LEVEL DATA QUIET MW MH : TEXT     the code drawn as text, with or without the quiet zone
//   svg LEVEL DATA QUIET MW MH : TEXT      the code drawn as SVG

use qrcode::bits::{encode_auto, Bits};
use qrcode::ec::create_error_correction_code;
use qrcode::render::svg;
use qrcode::{EcLevel, QrCode, Version};
use std::io::Write;

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn hex(bytes: &[u8]) -> String {
    let mut text = String::from("x");
    for b in bytes {
        text.push_str(&format!("{:02x}", b));
    }
    text
}

const LEVELS: [EcLevel; 4] = [EcLevel::L, EcLevel::M, EcLevel::Q, EcLevel::H];
const ALNUM: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";

/// Data of a length, mixing runs of digits, letters, bytes and kanji in Shift JIS
fn data(r: &mut Random, length: usize) -> Vec<u8> {
    let mut out = Vec::new();
    let style = r.below(6);
    while out.len() < length {
        let kind = if style < 4 { style } else { r.below(4) };
        let run = 1 + r.below(if style < 4 { 1000 } else { 12 }) as usize;
        for _ in 0..run {
            if out.len() >= length {
                break;
            }
            match kind {
                0 => out.push(b'0' + r.below(10) as u8),
                1 => out.push(ALNUM[r.below(45) as usize]),
                2 => out.push(r.below(256) as u8),
                _ => {
                    let hi = if r.below(4) == 0 { 0xe0 + r.below(12) as u8 } else { 0x81 + r.below(31) as u8 };
                    let lo = 0x40 + r.below(189) as u8;
                    out.push(hi);
                    if out.len() < length {
                        out.push(lo);
                    }
                }
            }
        }
    }
    out
}

fn length(r: &mut Random) -> usize {
    match r.below(10) {
        0 => r.below(4) as usize,
        1..=5 => r.below(60) as usize,
        6..=8 => r.below(600) as usize,
        _ => r.below(7200) as usize,
    }
}

fn modules(code: &QrCode) -> String {
    let dark: Vec<bool> = code.to_vec();
    let mut bytes = Vec::new();
    for chunk in dark.chunks(8) {
        let mut b = 0u8;
        for (i, &d) in chunk.iter().enumerate() {
            if d {
                b |= 0x80 >> i;
            }
        }
        bytes.push(b);
    }
    hex(&bytes)
}

fn main() {
    let mut r = Random(0x9e37_79b9_7f4a_7c15);
    let out = std::io::stdout();
    let mut out = std::io::BufWriter::new(out.lock());
    for _ in 0..20000 {
        let n = [7, 10, 13, 15, 16, 17, 18, 20, 22, 24, 26, 28, 30][r.below(13) as usize];
        let len = 1 + r.below(153) as usize;
        let block: Vec<u8> = (0..len).map(|_| r.below(256) as u8).collect();
        writeln!(out, "ec {} {} : {}", hex(&block), n, hex(&create_error_correction_code(&block, n))).unwrap();
    }
    for _ in 0..20000 {
        let v = 1 + r.below(40) as i16;
        let level = r.below(4) as usize;
        let len = length(&mut r);
        let d = data(&mut r, len);
        let mut bits = Bits::new(Version::Normal(v));
        let answer = match bits.push_optimal_data(&d).and_then(|_| bits.push_terminator(LEVELS[level])) {
            Ok(()) => hex(&bits.into_bytes()),
            Err(e) => format!("{:?}", e),
        };
        writeln!(out, "bits {} {} {} : {}", v, level, hex(&d), answer).unwrap();
    }
    for _ in 0..20000 {
        let level = r.below(4) as usize;
        let len = length(&mut r);
        let d = data(&mut r, len);
        let answer = match encode_auto(&d, LEVELS[level]) {
            Ok(bits) => match bits.version() {
                Version::Normal(v) => format!("{} {}", v, hex(&bits.into_bytes())),
                Version::Micro(v) => format!("micro {}", v),
            },
            Err(e) => format!("{:?}", e),
        };
        writeln!(out, "auto {} {} : {}", level, hex(&d), answer).unwrap();
    }
    for _ in 0..4000 {
        let level = r.below(4) as usize;
        let len = length(&mut r) / 2;
        let d = data(&mut r, len);
        let answer = match QrCode::with_error_correction_level(&d, LEVELS[level]) {
            Ok(code) => match code.version() {
                Version::Normal(v) => format!("{} {} {} {}", v, code.width(), modules(&code), code.max_allowed_errors()),
                Version::Micro(v) => format!("micro {}", v),
            },
            Err(e) => format!("{:?}", e),
        };
        writeln!(out, "code {} {} : {}", level, hex(&d), answer).unwrap();
    }
    for _ in 0..3000 {
        let v = 1 + r.below(40) as i16;
        let level = r.below(4) as usize;
        let len = length(&mut r) / 2;
        let d = data(&mut r, len);
        let answer = match QrCode::with_version(&d, Version::Normal(v), LEVELS[level]) {
            Ok(code) => format!("{} {}", code.width(), modules(&code)),
            Err(e) => format!("{:?}", e),
        };
        writeln!(out, "with {} {} {} : {}", v, level, hex(&d), answer).unwrap();
    }
    for i in 0..2000 {
        let level = r.below(4) as usize;
        let len = r.below(120) as usize;
        let d = data(&mut r, len);
        let quiet = r.below(2) == 0;
        let (mw, mh) = (r.below(4) as u32, r.below(4) as u32);
        let code = QrCode::with_error_correction_level(&d, LEVELS[level]).unwrap();
        if i % 2 == 0 {
            let text: String = code.render::<char>().quiet_zone(quiet).module_dimensions(mw, mh).build();
            writeln!(out, "text {} {} {} {} {} : {}", level, hex(&d), quiet as u8, mw, mh, hex(text.as_bytes())).unwrap();
        } else {
            let text: String = code
                .render::<svg::Color>()
                .quiet_zone(quiet)
                .module_dimensions(mw, mh)
                .dark_color(svg::Color("#800000"))
                .build();
            writeln!(out, "svg {} {} {} {} {} : {}", level, hex(&d), quiet as u8, mw, mh, hex(text.as_bytes())).unwrap();
        }
    }
}
