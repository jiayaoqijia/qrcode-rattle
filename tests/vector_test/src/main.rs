// Copyright 2026 The qrcode-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, works out each case with this library, and
// compares the answers. The first lines of tests/oracle say how to read a case.

use qrcode::ec::create_error_correction_code;
use qrcode::{encode_auto, Bits, EcLevel, QrCode, QrError, Version};

fn hex(bytes: &[u8]) -> String {
    let mut text = String::from("x");
    for b in bytes {
        text.push_str(&format!("{:02x}", b));
    }
    text
}

fn unhex(token: &[u8]) -> Vec<u8> {
    let value = |c: u8| if c <= b'9' { c - b'0' } else { c - b'a' + 10 };
    let mut bytes = Vec::new();
    let mut i = 1;
    while i + 1 < token.len() {
        bytes.push(value(token[i]) * 16 + value(token[i + 1]));
        i += 2;
    }
    bytes
}

fn number(token: &[u8]) -> usize {
    let mut n: usize = 0;
    for &b in token {
        n = n * 10 + (b - b'0') as usize;
    }
    n
}

fn level(token: &[u8]) -> EcLevel {
    match number(token) {
        0 => EcLevel::L,
        1 => EcLevel::M,
        2 => EcLevel::Q,
        _ => EcLevel::H,
    }
}

fn error(e: QrError) -> String {
    match e {
        QrError::DataTooLong => "DataTooLong".to_string(),
        QrError::InvalidVersion => "InvalidVersion".to_string(),
        QrError::UnsupportedCharacterSet => "UnsupportedCharacterSet".to_string(),
        QrError::InvalidEciDesignator => "InvalidEciDesignator".to_string(),
        QrError::InvalidCharacter => "InvalidCharacter".to_string(),
    }
}

fn modules(code: &QrCode) -> String {
    let dark = code.to_vec();
    let mut bytes = Vec::new();
    let mut b = 0u8;
    let mut i = 0;
    for &d in dark.as_slice() {
        if d {
            b |= 0x80 >> (i % 8);
        }
        i += 1;
        if i % 8 == 0 {
            bytes.push(b);
            b = 0;
        }
    }
    if i % 8 != 0 {
        bytes.push(b);
    }
    hex(&bytes)
}

fn version_number(v: Version) -> i16 {
    match v {
        Version::Normal(n) => n,
        Version::Micro(n) => -n,
    }
}

fn main() {
    let file = match std::env::args().nth(1) {
        Some(file) => file,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&file) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", file);
            std::process::exit(2);
        }
    };
    let names: [&[u8]; 7] = [b"ec", b"bits", b"auto", b"code", b"with", b"text", b"svg"];
    let mut passed = [0usize; 7];
    let mut failed = [0usize; 7];
    for line in data.split(|&b| b == b'\n') {
        if line.is_empty() {
            continue;
        }
        let tokens: Vec<&[u8]> = line.split(|&b| b == b' ').collect();
        let op = tokens[0];
        let colon = tokens.iter().position(|t| *t == b":").unwrap();
        let want = tokens[colon + 1..].join(&b' ');
        let k = names.iter().position(|n| *n == op).unwrap();
        let got = match k {
            0 => hex(&create_error_correction_code(&unhex(tokens[1]), number(tokens[2]))),
            1 => {
                let mut bits = Bits::new(Version::Normal(number(tokens[1]) as i16));
                let d = unhex(tokens[3]);
                match bits.push_optimal_data(&d).and_then(|_| bits.push_terminator(level(tokens[2]))) {
                    Ok(()) => hex(&bits.into_bytes()),
                    Err(e) => error(e),
                }
            }
            2 => match encode_auto(&unhex(tokens[2]), level(tokens[1])) {
                Ok(bits) => {
                    let v = version_number(bits.version());
                    format!("{} {}", v, hex(&bits.into_bytes()))
                }
                Err(e) => error(e),
            },
            3 => match QrCode::with_error_correction_level(&unhex(tokens[2]), level(tokens[1])) {
                Ok(code) => format!(
                    "{} {} {} {}",
                    version_number(code.version()),
                    code.width(),
                    modules(&code),
                    code.max_allowed_errors()
                ),
                Err(e) => error(e),
            },
            4 => {
                let v = Version::Normal(number(tokens[1]) as i16);
                match QrCode::with_version(&unhex(tokens[3]), v, level(tokens[2])) {
                    Ok(code) => format!("{} {}", code.width(), modules(&code)),
                    Err(e) => error(e),
                }
            }
            _ => {
                let code = QrCode::with_error_correction_level(&unhex(tokens[2]), level(tokens[1])).unwrap();
                let quiet = tokens[3] == b"1";
                let (mw, mh) = (number(tokens[4]) as u32, number(tokens[5]) as u32);
                let text = if k == 5 {
                    code.render_text().quiet_zone(quiet).module_dimensions(mw, mh).build()
                } else {
                    code.render_svg().quiet_zone(quiet).module_dimensions(mw, mh).dark_color("#800000").build()
                };
                hex(text.as_bytes())
            }
        };
        if got.as_bytes() == want.as_slice() {
            passed[k] += 1;
        } else {
            failed[k] += 1;
            if failed[k] <= 3 {
                let shown = if line.len() < 300 { line.len() } else { 300 };
                println!("differs: {}", String::from_utf8_lossy(&line[..shown]));
                let g = got.as_bytes();
                let gs = if g.len() < 300 { g.len() } else { 300 };
                println!("  got:   {}", String::from_utf8_lossy(&g[..gs]));
            }
        }
    }
    let mut all_passed = 0;
    let mut all_failed = 0;
    for k in 0..7 {
        println!("{}: {} agree, {} differ", String::from_utf8_lossy(names[k]), passed[k], failed[k]);
        all_passed += passed[k];
        all_failed += failed[k];
    }
    println!("{} cases agree, {} differ", all_passed, all_failed);
    if all_failed != 0 {
        std::process::exit(1);
    }
}
