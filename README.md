# certisum

A native MXFP4 multiply can be exact, or it can be a rounded sum whose bits
depend on the order of addition. OCP MX Specification v1.1 leaves that
order, and the internal precision, to the implementation. This crate does
not guess what a GPU did. It computes the exact sum on the CPU, names that
reference `certisum-cpu-exact/1`, and certifies the accumulation as already
exact only when the exact bound holds.

The GPU leg is `CouldNotLook`. No MXFP4 kernel was launched.

## What a stranger can check

```text
cargo test --locked
cargo +1.75.0 test --locked
cargo +1.101.0 clippy --all-targets -- -D warnings
cargo fmt --check
cargo run --example summary --locked
```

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

## What this crate does not claim

- It does not claim that any GPU MXFP4 result equals the CPU reference.
- It does not claim that all GPUs agree.
- It does not treat the MX dot product as specified.
- It does not relabel the pinned `float-rounding-cert` or
  `integer-island-cert` records as MXFP4 measurements. Those records stay
  controls: the float control must still discriminate, and the integer
  island must still verify.
- E2M1 code `0x8` is negative zero, folded to zero. FP4 has no NaN code.
  UE8M0 code `0xFF` is NaN and is refused.

`RESULTS.md` prints every measured rate with its denominator.
