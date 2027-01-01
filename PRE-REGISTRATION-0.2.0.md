# PRE-REGISTRATION — certisum 0.2.0

Frozen before the first `cargo test`, clippy, or fmt of this 0.2.0 lane.
Do not retune after measurement. A miss is a deliverable.

Lane: grok6. Branch: `grok/grok6-certisum-mx-20270101`.
Worktree: `/home/proart/tmp/wt-grok6-certisum-mx`.
Base: `grok/grok6-certisum-20270101` tip `cd9b095d5f8475c4e1a47052e6d1e1017d5d0055`.
The 0.1.0 pre-registration sha256 stays `19b2352226059b761a88d98ae60424ee79aa507e2d6453b465e092e79f6b1e63`.

## Published organs, fetched 2027-01-01

| crate | version | rust-version | checksum |
|---|---|---|---|
| dyadic-exact | 0.2.0 | 1.74 | `5a3bace4784280c746e35d0f418f7a0de5e5e093bee863df3c3cbf25adcde60d` |
| float-rounding-cert | 0.2.0 | 1.75 | `949f8af88e76d7bc6ca9d175d29622a2bdffd24053754e6d20deb150e281749b` |
| integer-island-cert | 0.1.0 | 1.75 | `39d9df367a12dd9068680eb40b5ee48adfb3e17d3b9ecd79371563fb660b23eb` |
| determinism-cert | 0.2.0 | 1.75 | `27538e7a49642f46956b86eeb9a3c1f454e4bfadb774f72946364527a202cdc4` |

`certisum` remains absent from crates.io. Pins stay `=0.2.0`, `=0.2.0`, `=0.1.0`, `=0.2.0`. MSRV stays 1.75. Lock stays v3.

## Format coverage

`dyadic-exact` 0.2.0 `mx::MxFormat` decodes MXFP4, MXFP6 E2M3, MXFP6 E3M2, MXFP8 E4M3, and MXFP8 E5M2. This release adds the four new formats through those decoders only.

MXINT8 is an OCP MX v1.1 format. `dyadic-exact` 0.2.0 has no MXINT8 decoder. MXINT8 is `not-covered`. This crate does not hand-roll an INT8 decoder.

## Byte-identical 0.1.0 MXFP4 path

These files stay byte-identical to the 0.1.0 crate commit `7e913c1ea340260d44225ea2eb7ba4e04b53fcf8`:

| file | sha256 |
|---|---|
| `src/reduce.rs` | `dfd781fd8490432f9568ced1c49c76fedeae3398fc389bcc1dfb124322b7b3cd` |
| `src/bound.rs` | `3f287a7e75f5eeb00ad685b5d3c19a4255820e897b0375680db0bc38feb8864a` |
| `src/cert.rs` | `f5c284dc7a6449f9bc79df9dbcbff8be591f262231731d162802dc1f8fb4e19c` |
| `src/digest.rs` | `714ed0a528f40c07490a22b445ec6668e7a87fc0cf67be17414ee9f6e419ca06` |
| `src/error.rs` | `a0e83c14ef6790778b9d9cd58f8bf756e58da133956088862696d54a825fdd1a` |
| `src/compose.rs` | `43e9a55f9bf639b0bc56534252114499f12afba26166f2a9052ac2bda8a12b6a` |
| `tests/kills.rs` | `a980d06aea1c44cf4ff1a6c9b5fd30430d436b01de8c088261232114ae82263c` |

The 0.1.0 in-bound MXFP4 digest stays `9337573d9b1fe772314aa9e698f119c69335d0abcba0ad4b6ea5ff9109f7180b`. Exact `T` stays 128.

## Named reference and exactness boundary

The named reference stays `certisum-cpu-exact/1`. A certificate says the exact CPU reduction is inside the bound. It does not say a GPU returned that sum. OCP MX v1.1 leaves dot-product order and internal precision implementation-defined. The GPU leg stays `CouldNotLook`.

For the new formats, `lambda_x` is the smallest nonzero-block UE8M0 scale times the element grid:

| format | grid |
|---|---|
| MXFP6 E2M3 | `2^-3` |
| MXFP6 E3M2 | `2^-4` |
| MXFP8 E4M3 | `2^-9` |
| MXFP8 E5M2 | `2^-16` |

Certifiable only when exact `T < 2^24` and `2^-126 <= lambda <= 2^103`. The fine grid is a sufficient condition. It can refuse a sum that is mathematically exact. That refusal is `recompute-required`, not a claim that the sum is wrong.

E5M2 code 60 is 1.0, integer 65536. `K = 32` all those codes, scales 127, has exact `T = 137438953472`, which is at least `2^24`. That fixture is a frozen conservative refusal. Code `0x7C` is E5M2 infinity and is refused as non-finite. It is not the all-ones code.

## Decode domain

- E2M3: 64/64 codes finite. Code 64 and above refused.
- E3M2: 64/64 codes finite. Code 64 and above refused.
- E4M3: 254/256 finite. `0x7F` and `0xFF` refused.
- E5M2: 248/256 finite. Magnitude `>= 0x7C` refused.
- UE8M0 `0xFF` refused.

The independent oracle decodes from the bit layout in the new test file. It does not call `dyadic-exact` or `certisum`.

Cross-format check: code 56 is E4M3 value 1 and E5M2 value 1/2. The two decodes must differ.

## Frozen fixtures

In-bound, `K = 32`, scales 127, both sides the same code:

| format | code | exact T | class |
|---|---|---|---|
| E4M3 | 56 | 8388608 | native-exact-sufficient |
| E5M2 | 1 | 32 | native-exact-sufficient |
| E2M3 | 8 | 2048 | native-exact-sufficient |
| E3M2 | 12 | 8192 | native-exact-sufficient |

Out-of-bound, `K = 64`, scales `[127, 147]`, max finite code:

| format | code | exact T |
|---|---|---|
| E4M3 | 126 | 1851167661286584550948864 |
| E5M2 | 123 | 496919035289917870616513540521984 |
| E2M3 | 31 | 126663739519910400 |
| E3M2 | 31 | 7061644215723360256 |

Each out-of-bound fixture is `recompute-required` and `certifiable = false`.

Heterogeneous scales: `K = 64`, left and right scales `[120, 130]`, in-bound codes from the table above. The exact sum must match the independent oracle. A reducer that applies one scale to both blocks fails this check.

Seeded campaigns use SplitMix64. Scales are `120 + (draw % 16)`, drawn separately for each block and each side.

- `K = 32`: seed `0xCE71500000000011`, 128 reductions per format
- `K = 64`: seed `0xCE71500000000012`, 64 reductions per format

## Consult that changed this freeze

Claude Haiku 4.5 and Gemini 3.5 Flash reviewed the draft. Replies: `/home/proart/tmp/certisum-mx-consult/`.

Adopted:

- Fine-grid `T` is the format-specific sufficient condition. Disclose that it certifies less often.
- E5M2 all-ones is a frozen negative, not an in-bound fixture.
- Refuse non-finite FP8 codes and FP6 codes outside `0..=63`.
- Cross-format decode of code 56.
- Heterogeneous-scale fixture and seeded `K = 64` with per-block scales.
- Refuse UE8M0 `0xFF`.
- Leave the 0.1.0 MXFP4 files byte-identical.

Not adopted:

- Claude named E5M2 code `0x7C` as the all-ones 1.0 pattern. `0x7C` is E5M2 infinity. The frozen all-ones code is 60.
- Claude treated the E5M2 all-ones refusal as proof that the real sum is outside exact arithmetic. The refusal is the sufficient grid bound. The real sum 32 is disclosed as mathematically exact.

## Kills

K0. The 0.1.0 suite re-fires: `tests/kills.rs` stays byte-identical and passes. The MXFP4 golden digest stays `9337573d9b1fe772314aa9e698f119c69335d0abcba0ad4b6ea5ff9109f7180b`. The seven frozen file hashes stay unchanged.

K1. New-format decode matches the independent oracle.

- E2M3 64/64, E3M2 64/64, E4M3 finite 254/254, E5M2 finite 248/248.
- Non-finite and out-of-width codes refused: E4M3 2/2, E5M2 8/8, E2M3 code 64 refused 1/1, E3M2 code 64 refused 1/1.
- Code 56 decodes differently as E4M3 and E5M2: 1/1.
- Seeded `K = 32` exact sums: 128/128 per format, denominator 512/512.
- Seeded `K = 64` heterogeneous-scale exact sums: 64/64 per format, denominator 256/256.
- Frozen heterogeneous fixture matches the oracle: 4/4 formats.

K2. A planted wrong scale changes the digest: 4/4 formats. UE8M0 `0xFF` refused: 4/4 formats.

K3. Out-of-bound accumulation refused as certifiable: 4/4 formats take the frozen `T` and class `recompute-required`. In-bound fixtures: 4/4 take `native-exact-sufficient`. E5M2 all-ones code 60 refused: 1/1.

## Gates

- stable and 1.75.0 `cargo test --locked`
- `cargo +1.101.0 clippy --all-targets -- -D warnings`
- `cargo fmt --check`
- README doctest
- RESULTS denominators

Blast radius: `certisum` 0.1.0 unpublished, 0 consumers. Disclose.
Publish nothing.
