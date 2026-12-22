---
name: qrcode-rattle
description: "Use qrcode-rattle, the Rust crate `qrcode` rewritten in Rattle, with its error correction and the bits of its data proved against the QR standard. Use when Rattle code (.rt files) needs to make a QR code from bytes or text, draw one as text or SVG, compute Reed-Solomon error correction over GF(256) for QR, write segments of digits, letters or bytes in QR's bit format, when porting Rust code that uses `qrcode::QrCode`, or when a proof has to say what such bytes of error correction or bits are."
license: GPL-3.0-only
---

# qrcode-rattle

`QrCode`: normal QR codes of versions 1 to 40 at the levels L, M, Q and H, with the answers of the Rust crate `qrcode`
0.15.0. `ec::create_error_correction_code` and the writers of digit, alphanumeric and byte segments are proved against
definitions of the standard, so your own proofs can build on them. The choice of segments and version, kanji, the
placement, the masks and the renderers are only tested against the crate, and proved free of overflow.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `qrcode-rattle`. If there is none, clone `https://github.com/jiayaoqijia/qrcode-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "qrcode_rattle")
   local_path_override(module_name = "qrcode_rattle", path = "../qrcode-rattle")
   ```

3. Add `"@qrcode_rattle//qrcode"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) draws a code for a link as text and SVG. Copy from it, since every build of the library
checks it.

## Call it

```rattle
use qrcode::ec::create_error_correction_code;
use qrcode::{EcLevel, QrCode, Version};

let data: &[u8] = b"hello";
let code = QrCode::new(data).unwrap();                                       // level M, smallest version
let code = QrCode::with_error_correction_level(data, EcLevel::H).unwrap();
let fixed = QrCode::with_version(data, Version::Normal(2), EcLevel::L);       // Result
let text = code.render_text().dark_color("##").light_color("  ").quiet_zone(false).build();
let svg = code.render_svg().min_dimensions(200, 200).dark_color("#800000").build();
let dark: Vec<bool> = code.to_vec();                                          // row by row
let ec = create_error_correction_code(data, 10);                              // 10 bytes
```

- **Data is `&[u8]`.** Pass `text.as_bytes()` for a `&str`.
- **Renderers differ from the crate's:** `render_text()` and `render_svg()` stand for `render::<char>()` and
  `render::<svg::Color>()`, colors are `&str`, and each builder method takes and returns the renderer by value.
- There are no Micro QR codes (`Version::Micro` gives `InvalidVersion`), no ECI or FNC1, and no images. The README has
  the list.

## Prove with it

`Rattle.qrcode.specs` has the definitions. A byte is a `ℕ` below 256 and a list of bytes a `List ℕ`.

| Word | Meaning |
|:--|:--|
| `power n`, `mul a b`, `log a` | α^n, the product and the logarithm in GF(256) modulo 0x11d |
| `generator n` | The n + 1 coefficients, highest first, of (x - α^0)(x - α^1)...(x - α^(n-1)) |
| `error_correction message n` | The n bytes of the remainder of `message` times x^n divided by `generator n` |
| `to_bits n x` | The low n bits of x, highest first, as a list of 0s and 1s |
| `length_bits m v` | The width of the character count in mode m (0 numeric, 1 alphanumeric, 2 byte, 3 kanji) and version v |
| `header m width count` | The mode indicator `to_bits 4 (2 ^ m)`, then `to_bits width count` |
| `numeric data`, `alphanumeric data`, `bytes data` | The bits of the characters of a segment, without its header |

| After | The fact is |
|:--|:--|
| `create_error_correction_code(data, n)` | `result ≡ error_correction data.now n` |
| `bits.push_numeric_data(data)` | `result ≡ Ok tt → self.new.bits ≡ self.old.bits ++ header 0 (length_bits 0 self.old.v) (length data.now) ++ numeric data.now`, and an `Err` is `DataTooLong` |
| `bits.push_alphanumeric_data(data)` | The same with mode 1 and `alphanumeric` |
| `bits.push_byte_data(data)` | The same with mode 2 and `bytes` |

The fields `bits` (the list of bits) and `v` (the version, 1 to 40, else 0) of `Bits` are private, so these facts help
a proof inside a copy of the library more than one outside it. A program outside can still cite
`error_correction`, which has no hidden part.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
