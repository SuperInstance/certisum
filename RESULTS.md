# RESULTS — certisum 0.1.0

Measured 2027-01-01 on the CPU-reference leg. Pre-registration sha256
`19b2352226059b761a88d98ae60424ee79aa507e2d6453b465e092e79f6b1e63`
matched after the gates. No kill was retuned.

Named reference: `certisum-cpu-exact/1`.
GPU leg: `CouldNotLook`. An RTX 4050 is present. No MXFP4 kernel was launched.

## K1 — exact reduction versus the independent oracle

| check | matched/checked |
|---|---|
| E2M1 codes | 16/16 |
| single products | 256/256 |
| length-2 bare reductions | 65536/65536 |
| finite UE8M0 scales | 255/255 |
| seeded 16-element bare reductions, seed `0xCE71500000000001` | 4096/4096 |
| two accumulation orders of those reductions | 4096/4096 |
| seeded MXFP4 `K = 32` sums, seed `0xCE71500000000002` | 256/256 |
| two windows equal the 32-element block | 256/256 |
| Python check of ten oracle products | 10/10 |

UE8M0 code `0xFF` was refused. The oracle table is the half-unit form of
`{0, 0.5, 1, 1.5, 2, 3, 4, 6}` and does not call `dyadic-exact`.

## K2 — planted digest changes

planted_digest_changes/planted_cases = 3/3

- in-bound accumulation digest `9337573d9b1fe772314aa9e698f119c69335d0abcba0ad4b6ea5ff9109f7180b`
- one flipped element digest `4f97235e08cabba6f3086c6d5654f2d236e123139473398e9de7c9791170126f`
- one changed scale byte changed the digest
- two MXFP4 windows with the same codes and scales 127 versus 128 had different digests

## K3 — exactness boundary

fixture_classes/fixtures = 2/2

| fixture | K | exact T | class | certifiable |
|---|---|---|---|---|
| in-bound, codes 2, scales 127 | 32 | 128 | native-exact-sufficient | true |
| out-of-bound, codes 7, scales `[127, 147]` | 64 | 5066549580796416 | recompute-required | false |

`2^24 = 16777216`. The out-of-bound fixture has `T >= 2^24` and was refused
as certifiable. The refusal is `recompute-required`. It is not a claim that
a native result is wrong.

In-bound receipt: `lambda_exp = -2`, `t_bar = 128`, binary32 bits `42000000`
(32.0), `f32_inexact = false`.

A 16-element bare FP4 reduction has maximum absolute product sum 576, below
`2^24`. That does not certify a longer MXFP4 accumulation.

## K4 — composed controls

| check | result |
|---|---|
| float-rounding-cert 0.2.0 accepted, E4 control discriminated | 1/1 |
| integer-island-cert 0.1.0 accepted, claim `bit-identical` | 1/1 |
| determinism-cert 0.2.0 matching CPU digests | PASS 1/1 |
| determinism-cert planted digest mismatch | FAIL 1/1 |

Those pinned records are controls. They are not MXFP4 GPU measurements.

## Gates

| gate | result |
|---|---|
| `cargo test --locked` stable 1.99.1 | 13/13 (11 integration, 2 doctest) |
| `cargo +1.75.0 test --locked` | 13/13 |
| `cargo +1.101.0 clippy --all-targets --locked -- -D warnings` | clean |
| `cargo fmt --check` | clean |
| Cargo.lock | version 3 |

## Negatives

- GPU MXFP4 accumulation: `CouldNotLook`. 0 kernels launched.
- OCP MX v1.1 leaves dot-product order and internal precision
  implementation-defined. This crate certifies the named CPU reference only.
- `determinism-cert` 0.2.0 requires `dyadic-exact ^0.1.0`, so the lock
  contains `dyadic-exact` 0.1.0 beside the direct `dyadic-exact` 0.2.0.
- Blast radius: `certisum` is absent from crates.io, and this tree has 0
  consumers.

## Exactness boundary

Certifiable means: against `certisum-cpu-exact/1`, exact `T < 2^24` and
`2^-126 <= lambda <= 2^103`. It does not mean a GPU accumulation is exact,
and it does not mean every MX-compliant implementation returns the same bits.
