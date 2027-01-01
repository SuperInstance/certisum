# RESULTS — certisum 0.2.0

Measured 2027-01-01 on the CPU-reference leg. Pre-registration sha256
`2fa2b0989b7350d33d05a898edfb67961fcfc332db804df9fa0854daef8cc4f2`
matched after the gates. The 0.1.0 pre-registration sha256 stayed
`19b2352226059b761a88d98ae60424ee79aa507e2d6453b465e092e79f6b1e63`.
No kill was retuned.

Named reference: `certisum-cpu-exact/1`.
GPU leg: `CouldNotLook`. An RTX 4050 is present. No MX kernel was launched.

## Format coverage

| format | coverage |
|---|---|
| MXFP4 E2M1 | covered, 0.1.0 path |
| MXFP6 E2M3 | covered through `dyadic-exact` 0.2.0 |
| MXFP6 E3M2 | covered through `dyadic-exact` 0.2.0 |
| MXFP8 E4M3 | covered through `dyadic-exact` 0.2.0 |
| MXFP8 E5M2 | covered through `dyadic-exact` 0.2.0 |
| MXINT8 | `not-covered`. `dyadic-exact` 0.2.0 has no MXINT8 decoder. |

## K0 — 0.1.0 suite re-fire

mxfp4_path_hashes/mxfp4_path_files = 7/7

The seven frozen MXFP4 files stayed byte-identical. The 0.1.0 in-bound
digest stayed `9337573d9b1fe772314aa9e698f119c69335d0abcba0ad4b6ea5ff9109f7180b`.
Exact `T` stayed 128.

| check | matched/checked |
|---|---|
| E2M1 codes | 16/16 |
| single products | 256/256 |
| length-2 bare reductions | 65536/65536 |
| finite UE8M0 scales | 255/255 |
| seeded 16-element bare reductions | 4096/4096 |
| two accumulation orders | 4096/4096 |
| seeded MXFP4 `K = 32` sums | 256/256 |
| two windows equal the 32-element block | 256/256 |
| planted digest changes | 3/3 |
| MXFP4 fixture classes | 2/2 |
| float-rounding-cert control | 1/1 |
| integer-island-cert control | 1/1 |
| matching CPU envelope | PASS 1/1 |
| planted digest envelope | FAIL 1/1 |

## K1 — new-format decode versus the independent oracle

The oracle decodes from the bit layout and does not call `dyadic-exact`.

| check | matched/checked |
|---|---|
| E2M3 codes | 64/64 |
| E3M2 codes | 64/64 |
| E4M3 finite codes | 254/254 |
| E5M2 finite codes | 248/248 |
| E4M3 non-finite refused | 2/2 |
| E5M2 non-finite refused | 8/8 |
| E2M3 code 64 refused | 1/1 |
| E3M2 code 64 refused | 1/1 |
| code 56 differs as E4M3 and E5M2 | 1/1 |
| seeded `K = 32`, seed `0xCE71500000000011` | 512/512 |
| seeded `K = 64`, seed `0xCE71500000000012` | 256/256 |
| heterogeneous scales `[120, 130]` | 4/4 |

Per format, seeded `K = 32` was 128/128 and seeded `K = 64` was 64/64.

## K2 — planted scale and NaN scale

planted_scale_digest_changes/formats = 4/4
nan_scale_refused/formats = 4/4

## K3 — exactness boundary

| fixture | format | K | exact T | class | certifiable |
|---|---|---|---|---|---|
| in-bound, code 56, scales 127 | E4M3 | 32 | 8388608 | native-exact-sufficient | true |
| in-bound, code 1, scales 127 | E5M2 | 32 | 32 | native-exact-sufficient | true |
| in-bound, code 8, scales 127 | E2M3 | 32 | 2048 | native-exact-sufficient | true |
| in-bound, code 12, scales 127 | E3M2 | 32 | 8192 | native-exact-sufficient | true |
| out-of-bound, code 126, scales `[127, 147]` | E4M3 | 64 | 1851167661286584550948864 | recompute-required | false |
| out-of-bound, code 123, scales `[127, 147]` | E5M2 | 64 | 496919035289917870616513540521984 | recompute-required | false |
| out-of-bound, code 31, scales `[127, 147]` | E2M3 | 64 | 126663739519910400 | recompute-required | false |
| out-of-bound, code 31, scales `[127, 147]` | E3M2 | 64 | 7061644215723360256 | recompute-required | false |
| all-ones code 60, scales 127 | E5M2 | 32 | 137438953472 | recompute-required | false |

inbound_classes/formats = 4/4
outbound_refused/formats = 4/4
e5m2_all_ones_refused/e5m2_all_ones = 1/1

`2^24 = 16777216`. Each out-of-bound fixture has `T >= 2^24` and was
refused as certifiable. The refusal is `recompute-required`. It is not a
claim that a native result is wrong.

The E5M2 all-ones fixture has exact sum 32. The refusal is the fine-grid
bound `T = 137438953472`, not a claim that the real sum is inexact.

The first measurement of K3 returned `Overflow` on the E4M3 and E5M2
out-of-bound fixtures: the row-bound product `q * q` exceeded `u128`.
The frozen `T` values and classes were not changed. The wide bound then
computed that product in 256 bits. The later gates recorded the table
above.

## Gates

| gate | result |
|---|---|
| `cargo test --locked` stable 1.99.1 | 20/20 (11 MXFP4, 6 wide, 3 doctest) |
| `cargo +1.75.0 test --locked` | 20/20 |
| `cargo +1.101.0 clippy --all-targets --locked -- -D warnings` | clean |
| `cargo fmt --check` | clean |
| Cargo.lock | version 3 |

The first clippy run failed on an unreachable `u8` comparison in the
E4M3 sampler. The sampled finite-code mapping was left unchanged.

## Negatives

- GPU MX accumulation: `CouldNotLook`. 0 kernels launched.
- OCP MX v1.1 leaves dot-product order and internal precision
  implementation-defined. This crate certifies the named CPU reference only.
- MXINT8: `not-covered`.
- The fine grid can refuse a mathematically exact sum.
- `determinism-cert` 0.2.0 requires `dyadic-exact ^0.1.0`, so the lock
  contains `dyadic-exact` 0.1.0 beside the direct `dyadic-exact` 0.2.0.
- Blast radius (0.2.0 gate-time measurement): `certisum` 0.1.0 was not yet
  published, crates.io `certisum` returned 404, and this tree had 0 consumers.
  Subsequent publication: `certisum` 0.1.0 and 0.2.0 are now live on crates.io.

## Exactness boundary

Certifiable means: against `certisum-cpu-exact/1`, exact `T < 2^24` and
`2^-126 <= lambda <= 2^103`. It does not mean a GPU accumulation is exact,
and it does not mean every MX-compliant implementation returns the same bits.
