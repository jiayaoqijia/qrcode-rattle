# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**The error correction is the standard's.** For every block of data and every number n, `create_error_correction_code`
gives `error_correction` in [`qrcode/specs/Code.antt`](qrcode/specs/Code.antt): the long division of the data, as a
polynomial over GF(256) with the first byte highest, by the generator polynomial (x - α^0)(x - α^1)...(x - α^(n-1)),
from a remainder of n zeros, one byte at a time. The generator is that product, multiplied out factor by factor in the
code. The field's product, powers of α and logarithms are proved against doubling modulo x^8 + x^4 + x^3 + x^2 + 1, in
[`qrcode/specs/Field.antt`](qrcode/specs/Field.antt) and [`qrcode/proofs/Field.antt`](qrcode/proofs/Field.antt), which
come from reed-solomon-erasure-rattle.

**The bits of a segment are the standard's.** For every segment and version, `push_numeric_data`,
`push_alphanumeric_data` and `push_byte_data` append to the bits so far exactly `header` and `numeric`, `alphanumeric`
or `bytes` in [`qrcode/specs/Bits.antt`](qrcode/specs/Bits.antt): the 4-bit mode indicator, the number of characters
in the width that the version gives the mode, and the characters, highest bit first. An error is always
`DataTooLong`; when it comes is tested, not proved. A bit is kept as a list item, 0 or 1, before the bits are packed
into bytes.

**Every call ends, nothing panics, nothing overflows, and no index is out of bounds,** in every function of the library,
also those that are only tested. The crate root has `#![total]`, so no function is left out: each loop has a measure
that shrinks, and a planted `panic!()` or a loop that doesn't end is refused.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with the library below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- There is no `unsafe`. No crate here calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Are the definitions the crate's? | They follow the standard, and the tests show that they give the crate's answers |
| Which segments and which version are chosen? | Tested against the crate: 20,000 data in a given version, 20,000 in the smallest one |
| Are kanji, the terminator, the padding and the packing into bytes right? | Tested against the crate, in the same cases |
| When does a writer give `DataTooLong`? | Tested: the contracts say only that an error is `DataTooLong` |
| Does every call end? | Every loop is bounded, but no contract says so; the tests end |
| Are the patterns, the placement of the data, the masks and the penalty scores right? | Tested: every module of 7,000 codes is compared with the crate's |
| Are the text and the SVG right? | Tested: 2,000 pictures are compared byte for byte |
| Does the code read? | Nothing here. It rests on the tested parts and on the crate's choices |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

The crate's `push_numeric_data` and `push_alphanumeric_data` are documented to take only the characters of their mode.
For another byte, the crate's bits spill into the bits written before; here they stay within their width, and the
definitions say what they are. The parser never gives such a byte to those modes.

## What the proofs rest on

- **The definitions** in [`qrcode/specs`](qrcode/specs), and those of the field copied from
  reed-solomon-erasure-rattle, which are proved in the same build.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
