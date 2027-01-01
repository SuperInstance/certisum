# certisum

A native MX multiply can be exact, or it can be a rounded sum whose bits
depend on the order of addition. OCP MX Specification v1.1 leaves that
order, and the internal precision, to the implementation. This crate does
not guess what a GPU did. It computes the exact sum on the CPU, names that
reference `certisum-cpu-exact/1`, and certifies the accumulation as already
exact only when the exact bound holds.

The GPU leg is `CouldNotLook`. No MX kernel was launched.

## What a stranger can check

```text
cargo test --locked
cargo +1.75.0 test --locked
cargo +1.101.0 clippy --all-targets -- -D warnings
cargo fmt --check
cargo run --example summary --locked
```

## Format coverage

| format | status |
|---|---|
| MXFP4 E2M1 | covered, 0.1.0 path, goldens unchanged |
| MXFP6 E2M3 | covered through `dyadic-exact` 0.2.0 |
| MXFP6 E3M2 | covered through `dyadic-exact` 0.2.0 |
| MXFP8 E4M3 | covered through `dyadic-exact` 0.2.0 |
| MXFP8 E5M2 | covered through `dyadic-exact` 0.2.0 |
| MXINT8 | `not-covered`. `dyadic-exact` 0.2.0 has no MXINT8 decoder. This crate does not hand-roll one. |

Codes are unpacked element bytes. Packing is not prescribed by the spec
and is not decoded here.

## Two reductions, kept apart

A 16-element reduction is the bare FP4 sum, or an MXFP4 window with one
scale on each side. A window is not an OCP MX block. An OCP MXFP4 block
has 32 elements and one UE8M0 scale.

```rust
use certisum::{reduce16_bare, reduce32_mxfp4_block};

let left = [2u8; 16];
let right = [2u8; 16];
let bare = reduce16_bare(&left, &right).unwrap();
// sixteen products of 1*1
assert_eq!(bare.exact, dyadic_exact::Dyadic::from_int(16));
assert!(!bare.f32_inexact);

let block_l = [2u8; 32];
let block_r = [2u8; 32];
let block = reduce32_mxfp4_block(&block_l, 127, &block_r, 127).unwrap();
assert_eq!(block.exact, dyadic_exact::Dyadic::from_int(32));
```

Decode, the exact dot, the binary32 rounding, and the SHA-256 come from
`dyadic-exact` 0.2.0. The digest binds the codes, the scales, the exact
sum, and the binary32 bits. Changing one element or one scale changes it.

## When the accumulation is already exact

For an MXFP4 accumulation, each value is written as an integer times a
power-of-two unit. `T` is the sum of the absolute integer products. The
accumulation is certifiable against the named CPU reference only when
`T < 2^24` and `2^-126 <= lambda <= 2^103`.

```rust
use certisum::{certify_mxfp4, Class};

let left = [2u8; 32];
let right = [2u8; 32];
let receipt = certify_mxfp4(&left, &[127], &right, &[127]).unwrap();
assert_eq!(receipt.bound.exact_t, 128);
assert_eq!(receipt.class, Class::NativeExactSufficient);
assert!(receipt.certifiable);
assert_eq!(receipt.block_size, 32);
assert_eq!(receipt.reference, "certisum-cpu-exact/1");
```

If `T` is at least `2^24`, the class is `recompute-required`. That refusal
is not a claim that a native result is wrong. The exact sum is still
returned.

A 16-element bare FP4 reduction cannot reach that bound: the largest
absolute product sum is 576. That fact does not certify a longer
accumulation.

## MXFP6 and MXFP8

The same certificate applies to the four wider formats. `lambda` is the
smallest nonzero-block UE8M0 scale times that format's element grid:
`2^-3` for E2M3, `2^-4` for E3M2, `2^-9` for E4M3, and `2^-16` for E5M2.
The fine grid is a sufficient condition. It can refuse a sum that is
mathematically exact.

```rust
use certisum::wide::{certify_wide, WideFormat};
use certisum::Class;

let left = [56u8; 32];
let receipt = certify_wide(WideFormat::Fp8E4m3, &left, &[127], &left, &[127]).unwrap();
assert_eq!(receipt.bound.exact_t, 8_388_608);
assert_eq!(receipt.class, Class::NativeExactSufficient);
assert!(receipt.certifiable);
assert_eq!(receipt.format, "MXFP8-E4M3");
assert_eq!(receipt.reference, "certisum-cpu-exact/1");

let e5 = [1u8; 32];
let fine = certify_wide(WideFormat::Fp8E5m2, &e5, &[127], &e5, &[127]).unwrap();
assert_eq!(fine.bound.exact_t, 32);
assert!(fine.certifiable);
```

E5M2 code 60 is 1.0. A length-32 block of those codes has exact sum 32,
and exact `T = 137438953472`, which is at least `2^24`. That fixture is
refused as certifiable. The refusal is the grid bound. It is not a claim
that the real sum is inexact. E5M2 code `0x7C` is infinity and is refused
as non-finite.

## What this crate does not claim

- It does not claim that any GPU MX result equals the CPU reference.
- It does not claim that all GPUs agree.
- It does not treat the MX dot product as specified.
- It does not relabel the pinned `float-rounding-cert` or
  `integer-island-cert` records as MX GPU measurements. Those records stay
  controls: the float control must still discriminate, and the integer
  island must still verify.
- E2M1 code `0x8` is negative zero, folded to zero. FP4 has no NaN code.
  UE8M0 code `0xFF` is NaN and is refused.
- FP6 codes above 63 are refused. E4M3 codes `0x7F` and `0xFF` are NaN
  and are refused. E5M2 codes with magnitude at least `0x7C` are refused.
- MXINT8 is not covered.

`RESULTS.md` prints every measured rate with its denominator.

## License

MIT OR Apache-2.0, at your option. See `LICENSE-MIT` and `LICENSE-APACHE`.
