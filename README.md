<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">qrcode-rattle</h1>

<p align="center">
  <strong>QR codes of versions 1 to 40, with the error correction and the bits of the data proved against the standard</strong>
  <br />
  The Rust crate <a href="https://github.com/kennytm/qrcode-rust/tree/6f45f7ed65a8be7bd8fd78f4d4a4db75cb0e0bac"><code>qrcode</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20qrcode%200.15.0-69%2C000%20cases-blue" alt="tested against qrcode 0.15.0: 69,000 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/kennytm/qrcode-rust"><img src="https://img.shields.io/badge/port%20of-qrcode-dea584?logo=rust&amp;logoColor=white" alt="port of: qrcode" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Proved:** the Reed-Solomon error correction of every block, against the division by the generator polynomial of
> the standard over GF(256), and the bits of segments of digits, of alphanumeric characters and of bytes, with their
> mode indicators and lengths, against the encoding of the standard. **Tested, but not proved:** the choice of
> segments and of the version, kanji, the terminator and padding, the placement of the modules, the masks and their
> penalty scores, and drawing a code as text or SVG; these are compared with the crate and proved only free of
> overflow. **Missing:** Micro QR codes, ECI, FNC1, and drawing to images, EPS and PIC. The
> [whole list](#what-is-missing) is below.

`qrcode` is the Rust crate that turns bytes into a QR code. It splits the data into segments of digits, letters, bytes
and kanji so that they take the fewest bits, picks the smallest version that holds them, adds the bytes of error
correction, places everything on the grid with the finder and timing patterns, and picks the mask with the lowest
penalty. Here two of those steps are proved for every input: the bytes of error correction are the remainder of the
data divided by the generator polynomial of the standard, and each segment is the bit string that the standard defines.

```rust
use qrcode::{EcLevel, QrCode};

let link: &[u8] = b"https://example.com";
let code = QrCode::with_error_correction_level(link, EcLevel::Q).unwrap();
println!("{}", code.width());                                                          // modules on a side
println!("{}", code.render_text().dark_color("##").light_color("  ").build());          // the code, as text
let svg = code.render_svg().min_dimensions(200, 200).build();                          // the code, as SVG
```

| Claim | Basis |
|:--|:--|
| `ec::create_error_correction_code` gives the remainder of the data times x^n divided by (x - α^0)(x - α^1)...(x - α^(n-1)) over GF(256), as [`qrcode/specs/Code.antt`](qrcode/specs/Code.antt) defines it | **Proved**, for every block and every n |
| The generator polynomial is that product, worked out in the code and not read from a table | **Proved** |
| `push_numeric_data`, `push_alphanumeric_data` and `push_byte_data` write the mode indicator, the length in the number of bits of the version, and the characters in 10, 7 and 4 bits, 11 and 6 bits, and 8 bits, as [`qrcode/specs/Bits.antt`](qrcode/specs/Bits.antt) defines them, where they succeed; an error is `DataTooLong` | **Proved**, for every segment and version |
| The arithmetic of GF(256) is that of the polynomial 0x11d | **Proved**, in reed-solomon-erasure-rattle, and copied here with its proofs |
| Every function of the library ends, and nothing panics or overflows (`#![total]` at the crate root) | **Proved** |
| It gives the same codes, bits, texts and pictures as the Rust crate, in 69,000 cases | **Tested** |
| It takes 3.5 times as long as the Rust crate for the error correction of a block, and less time to make a whole code and to write it as text | **Measured**, on one machine |

**Related work.** A search on GitHub found no other port of `qrcode` to Rattle. The field arithmetic comes from
[reed-solomon-erasure-rattle](https://github.com/jiayaoqijia/reed-solomon-erasure-rattle), copied here with its
proofs.

## Features

- **Versions 1 to 40, four levels of error correction**, chosen as the crate chooses them: the smallest version that
  holds the data, or the one you name.
- **Mixed data**: the crate's parser and optimizer split the data into segments of digits, letters, bytes and kanji in
  Shift JIS, and join neighbours where that takes fewer bits.
- **Every module as the crate places it**: the same patterns, the same eight masks and the same penalty scores, so the
  same data gives the same code.
- **Text and SVG**, with the crate's quiet zone, module sizes and colors.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/qrcode-rattle.git
cd qrcode-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release > ../vectors/qrcode.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/qrcode.txt
```

The first build also checks the proofs of Rattle's standard library, which took about 25 minutes on 8 cores. This
library's own proofs take a few minutes more. The test cases fill about 120 MB.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "qrcode_rattle")
local_path_override(module_name = "qrcode_rattle", path = "../qrcode-rattle")
```

Then add `"@qrcode_rattle//qrcode"` to the `deps` of your target, beside `"@rattle//library/std"`.

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The definitions in
[`qrcode/specs`](qrcode/specs) say what the standard, ISO/IEC 18004, asks for, in lists of whole numbers. The error
correction, for instance:

```
-- (x - α^0)(x - α^1)...(x - α^(n-1)), highest first; its first coefficient is 1
generator zero = [ 1 ]
generator (suc n) = times (generator n) (power n)

-- One step of the long division by g, whose leading coefficient is 1
divide g [] res = res
divide g (b ∷ rest) res = divide g rest (shift res g (bit_xor b (get_or res 0 0)))

error_correction message n = divide (generator n) message (zeros n)
```

`power n` is α^n, the element that doubling 1 n times gives, with the reduction by x^8 + x^4 + x^3 + x^2 + 1; `mul` is
the product in the field, through logarithms whose tables are proved against `power`. A segment's bits are written the
same way: `to_bits n x` is the low n bits of x, highest first, and `numeric` takes three digits at a time.

```mermaid
flowchart LR
    src["<b>qrcode/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>qrcode/specs</b><br/>the standard, as definitions"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>qrcode/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `ec::create_error_correction_code` | `error_correction`: the remainder of the long division of the data by the generator polynomial of degree n |
| `generator` (inside `ec`) | `generator`: the product of (x - α^i) for i below n, each factor multiplied in by `times` |
| `push_numeric_data` | The indicator 0001, the number of digits in 10, 12 or 14 bits, then three digits at a time in 10 bits and the last one or two in 4 or 7, where it succeeds; an error is `DataTooLong` |
| `push_alphanumeric_data` | The indicator 0010, the length, then two characters at a time as 45 a + b in 11 bits and the last one in 6 |
| `push_byte_data` | The indicator 0100, the length in 8 or 16 bits, then each byte in 8 bits |
| The field's `mul`, `power` and `log` | The product, the power of α and the logarithm, from reed-solomon-erasure-rattle |
| Everything else | That it ends, without a panic, an overflow or an index out of bounds |

The bits of a value are proved as a list of 0s and 1s, before they are packed into bytes; the packing, the
terminator and the padding are tested.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. The definitions follow the standard's text, and the tests show that they give the crate's answers.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about whether a phone can read the code: that rests on the parts that are only tested. They say
nothing about how long a call takes either.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones, in `qrcode` alone. The code counts the tables of the standard, about 140
lines:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 1,517 | 322 | 202 |

Rattle's default tactic proves the error correction by itself, once each loop has its invariant: the list built so
far is the definition's list up to that index. The bits of the segments need five lemmas, each of a few lines, that
read two or three characters off the front of a list, and a call of `grind` with the laws of `++` for each loop.

## Design

**The code follows the definition's shape.** Each step of the division builds a new list, coefficient by coefficient,
rather than changing one in place, so the invariant of each loop is that the list so far is the definition's list up
to that index. The generator polynomial is multiplied out the same way, one factor at a time, where the crate reads it
from a table of logarithms.

```mermaid
flowchart LR
    d["data"] --> seg["segments<br/>(parser, optimizer)"]
    seg --> bits["bits of each segment<br/><b>proved</b>"]
    bits --> pad["terminator, padding,<br/>bytes"]
    pad --> blocks["blocks"]
    blocks --> ec["error correction<br/><b>proved</b>"]
    ec --> grid["modules, masks,<br/>penalty"]
    grid --> out["text, SVG"]
    classDef step fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class bits,ec step
```

**The rest is the crate's code, with bounds.** The parser's state table, the optimizer, the patterns and the masks are
written as in the crate, with the crate's tables copied by a script. Their contracts say only that they end without
overflow; their answers are tested against the crate's, module by module.

**Characters outside a mode.** The crate's `push_numeric_data` takes only digits, as its documentation says; a byte
that is no digit here counts as its value modulo 10, so that the bits stay within their width, where the crate's would
spill into the bits before them. The parser gives only digits to that mode, so a whole code is not affected.

## API

| Part | Available |
|:--|:--|
| `QrCode` | `new`, `with_error_correction_level`, `with_version`, `with_bits`, `version`, `error_correction_level`, `width`, `max_allowed_errors`, `to_colors`, `to_vec`, `to_debug_str`, `render_text`, `render_svg` |
| `Bits` | `new`, `push_numeric_data`, `push_alphanumeric_data`, `push_byte_data`, `push_kanji_data`, `push_terminator`, `push_optimal_data`, `into_bytes`, `len`, `is_empty`, `max_len`, `version`, and `encode_auto` |
| `ec` | `create_error_correction_code` |
| `TextRenderer`, `SvgRenderer` | `dark_color`, `light_color`, `quiet_zone`, `module_dimensions`, `min_dimensions`, `max_dimensions`, `build` |
| Types | `Version`, `EcLevel`, `Color`, `Mode`, `QrError`, `Segment` |

### What is missing

- Micro QR codes: `Version::Micro` gives `InvalidVersion`.
- ECI designators, FNC1, and `push_mode_indicator` for those modes.
- Drawing to images, EPS, PIC and Unicode half blocks; only text of characters or strings and SVG.
- `is_functional`, `into_colors`, `into_vec`, and the `canvas`, `optimize` and `render` modules as public modules.

### How it differs

- `render::<char>()` and `render::<svg::Color>()` are `render_text()` and `render_svg()`, and the colors are given as
  `&str`. The builder methods take the renderer by value.
- `QrCode::new` and the rest take `&[u8]`, and not any `AsRef<[u8]>`.
- A version outside 1 to 40 gives `InvalidVersion` at once, where the crate may give `DataTooLong` first.
- A byte outside the mode that `push_numeric_data` or `push_alphanumeric_data` is given stays within its bits, as
  [Design](#design) says.

## Use it with an AI model

[`skills/qrcode-rattle`](skills/qrcode-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/qrcode-rattle
/plugin install qrcode-rattle@qrcode-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/qrcode-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Print a QR code for each ticket number, and prove that the error correction of every block is the standard's.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`qrcode/src`](qrcode/src) | The code, with its contracts |
| [`qrcode/specs`](qrcode/specs) | The definitions: the field, the error correction and the bits |
| [`qrcode/proofs`](qrcode/proofs) | The proofs |
| [`example`](example) | A small program to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 69,000 cases, and compares each answer with what the Rust crate 0.15.0 gave: every byte of
error correction and of data, the version, every module of each code, the number of errors it can take, and every byte
of each text and SVG picture. They are

- 20,000 blocks of 1 to 153 random bytes, each with 7 to 30 bytes of error correction, the sizes of the standard;
- 20,000 data in a random version and level, written with the crate's choice of segments, the terminator and the
  padding, or the crate's error;
- 20,000 data in the smallest version that holds them, from `encode_auto`;
- 4,000 whole codes in the smallest version, and 3,000 in a random version from 1 to 40, module by module;
- 1,000 codes drawn as text and 1,000 as SVG, with and without the quiet zone and with modules of 0 to 3 units.

The data mixes runs of digits, of alphanumeric characters, of any byte and of kanji in Shift JIS, with lengths from 0 to
7,200 bytes, so that every mode, every change of mode, data too long for any version, and every version come up. The
[quickstart](#quickstart) has the commands.

<details>
<summary><b>12 planted bugs, and the build refused each of them</b></summary>

| Planted bug | What refused it |
|:--|:--|
| The leading coefficient of the remainder isn't added to the next data byte | `error_correction`: the invariant of the loop over the data |
| A step of the division doesn't shift the remainder | `shift`: the invariant of its loop |
| A step uses the generator's leading 1 and drops its last coefficient | `shift` |
| The generator's roots start at α^1 | `generator` |
| A factor of the generator is multiplied by the wrong root | `times` |
| The first remainder is all ones | `zeros` |
| Bytes take 8 bits of length in versions 10 to 26 | `length_bits` |
| `$` has the value of `%` | `alphanumeric_digit` |
| Digits are counted from `1` | `digit` |
| Bytes are written with the indicator of alphanumeric mode | `bytes`: the invariant of the loop, at its entry |
| Digits are written with the indicator of byte mode | `numeric`, at the loop's entry |
| Alphanumeric data gets half its length in the header | `alphanumeric`, at the loop's entry |

Six more were refused by a call of `grind` in a hand proof that no longer went through: the bits of a number written
lowest first, the mode indicator reversed, two digits swapped, two digits in 8 bits, an alphanumeric pair swapped, and
a byte with its low bit flipped. They are not counted here, since the log shows no goal or value that fails.

</details>

## Benchmarks

One call, and the lower the better. `Rust` is `qrcode` 0.15.0, compiled by rustc 1.97 with LTO. Rattle always assumes
a processor with AVX2, and the last column lets rustc assume it too.

| Operation | This port | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| Error correction of a block of 120 bytes, 30 bytes | 19.1 µs | 5.4 µs | 5.4 µs |
| `QrCode::new` of a URL of 52 bytes | 0.54 ms | 0.83 ms | 0.83 ms |
| `QrCode::new` of 300 digits | 1.41 ms | 1.94 ms | 1.92 ms |
| `with_version` 40 at level L, 1,000 bytes | 18.6 ms | 24.7 ms | 25.0 ms |
| `to_debug_str` of the code of the URL | 3.2 µs | 6.9 µs | 9.3 µs |

These are the best of three runs on a shared cloud machine (AMD EPYC 7B12) that others were using at the time, so small
differences mean little. The error correction takes longer here because each step of the division builds a new list
and multiplies through logarithms, where the crate keeps one array and adds logarithms from a table of the generator.
Most of the time for a whole code goes to the eight masks and their penalty scores. `bazel run //bench` and
`cargo run --release` in `bench/rust` time the same source.

## FAQ

### Why are the masks and the placement only tested?

Their contracts would have to restate the crate's drawing, module by module, and the time for this port went to the
two steps where a wrong bit gives a code that reads as other data or not at all, but looks right. The placement and
the masks are proved free of overflow, and the tests compare every module of 7,000 codes with the crate's.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `qrcode` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //qrcode:qrcode.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/qrcode-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

qrcode-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with
its source.

The types, the functions, their answers and the tables of the standard follow
[`qrcode`](https://github.com/kennytm/qrcode-rust) by kennytm and its contributors, under the [MIT](licenses/qrcode/LICENSE-MIT.txt)
or [Apache 2.0](licenses/qrcode/LICENSE-APACHE.txt) license. It has no part in this port. The arithmetic of GF(256)
comes from reed-solomon-erasure-rattle, after
[`reed-solomon-erasure`](https://github.com/rust-rse/reed-solomon-erasure); its license is in
[`licenses`](licenses). [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
