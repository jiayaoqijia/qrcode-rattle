# Third-party sources

The new code, specifications, tests and proofs are under [GPL-3.0-only](LICENSE).

## The Rust crate qrcode

The types, the function names, the answers, and the tables of the standard (the capacities, the blocks, the
positions of the alignment patterns, the format and version information and their coordinates, and the parser's state
table) follow [qrcode 0.15.0](https://github.com/kennytm/qrcode-rust/tree/6f45f7ed65a8be7bd8fd78f4d4a4db75cb0e0bac)
by kennytm and its contributors, under the MIT or Apache-2.0 license. Both texts are in
[`licenses/qrcode`](licenses/qrcode). The tables were copied from the crate's source by a script and are compared,
through the codes they give, with the crate's in the tests. The crate's own table of generator polynomials is not
used: the generator is worked out in the code.

Cargo downloads this release for the oracle and the benchmark. No Rust code of the crate is included here.

## reed-solomon-erasure-rattle

[`qrcode/src/field.rt`](qrcode/src/field.rt), [`qrcode/specs/Field.antt`](qrcode/specs/Field.antt) and
[`qrcode/proofs/Field.antt`](qrcode/proofs/Field.antt), the arithmetic of GF(256) and its proofs, are copied from
[reed-solomon-erasure-rattle](https://github.com/jiayaoqijia/reed-solomon-erasure-rattle/tree/5152c309a77d0fd3d8f3717b6d176ed8fa1b65ce),
under GPL-3.0-only, with the module paths changed. [`qrcode/specs/Twice.antt`](qrcode/specs/Twice.antt) is the
definition of doubling in the field from the same repository's `specs/StripeCode.antt`. That port follows
[reed-solomon-erasure](https://github.com/rust-rse/reed-solomon-erasure), whose [MIT license](licenses/reed-solomon-erasure/LICENSE)
is included. Its field is the one of QR codes: the polynomial x^8 + x^4 + x^3 + x^2 + 1.

## Build tools

[Rattle and its standard library](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)
are under Apache-2.0. They live outside this repository. Programs built here include parts of them.
