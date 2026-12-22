// Copyright 2026 The qrcode-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The same benchmark, with the Rust crate.

#[path = "../../src/codes.rs"]
mod codes;

fn main() {
    codes::all();
}
