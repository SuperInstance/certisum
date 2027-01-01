# PRE-REGISTRATION — certisum 0.1.0

Frozen before the first `cargo test`, clippy, fmt, or consumer check of this lane.
Do not retune after measurement. A miss is a deliverable.

Lane: grok6. Branch: `grok/grok6-certisum-20270101`.
Worktree: `/home/proart/tmp/wt-grok6-certisum`.
Crate path: `.research-cache/rnd/certisum/certisum/`.
Base: Tripartite-LFM `f35dae201f97d106bdfaaf57be2481d4b9918ff9`.

## Published organs, fetched 2027-01-01

| crate | version | rust-version | tarball sha256 |
|---|---|---|---|
| dyadic-exact | 0.2.0 | 1.74 | `5a3bace4784280c746e35d0f418f7a0de5e5e093bee863df3c3cbf25adcde60d` |
| float-rounding-cert | 0.2.0 | 1.75 | `949f8af88e76d7bc6ca9d175d29622a2bdffd24053754e6d20deb150e281749b` |
| integer-island-cert | 0.1.0 | 1.75 | `39d9df367a12dd9068680eb40b5ee48adfb3e17d3b9ecd79371563fb660b23eb` |
| determinism-cert | 0.2.0 | 1.75 | `27538e7a49642f46956b86eeb9a3c1f454e4bfadb774f72946364527a202cdc4` |

`certisum` itself was absent from crates.io (404). `mx-block-exact` 0.1.0 is live and is prior art only: it pins `dyadic-exact =0.1.0`, which has no MX decoder. This crate composes `dyadic-exact =0.2.0` and does not depend on `mx-block-exact`.

MSRV is 1.75, the maximum of the composed organs. Zero third-party dependencies. `#![forbid(unsafe_code)]`. Cargo.lock is v3 because MSRV is below 1.78.

## Named reference and exactness boundary

The named reference is `certisum-cpu-exact/1`: the exact dyadic sum of decoded FP4 products, computed with `dyadic-exact` 0.2.0, plus the correctly rounded binary32 bits of that sum from `dyadic-exact::downcast::to_f32_bits`.

OCP MX Specification v1.1 leaves MX dot-product internal precision and order of operations implementation-defined. This crate certifies the exact reduction against that named CPU reference. It does not claim that any GPU agrees, that all GPUs agree, or that the MX specification fixes the accumulation.

The GPU leg is `CouldNotLook`. An RTX 4050 is present on this host. No MXFP4 kernel is launched. Ada sm_89 is not treated as a native MXFP4 device.

Two objects stay separate:

- A 16-element bare FP4 reduction, and a 16-element MXFP4 window with two UE8M0 scales. A window is a partial block. It is not an OCP MX block.
- An OCP MXFP4 block of 32 elements, and an accumulation whose length is a positive multiple of 32.

E2M1 has 16 finite codes and no NaN encoding. Code `0x8` is negative zero and is folded to the canonical zero, matching `dyadic-exact` 0.2.0. Codes outside `0..=15` are refused. UE8M0 `0xFF` is refused as non-finite.

## Sufficient condition

For an MXFP4 accumulation, `lambda_x` is half the smallest UE8M0 scale among blocks that contain a nonzero element. Elements are written `x_k = lambda_x * a_k` with `a_k` an integer. `T = sum |a_k b_k|`.

The accumulation is certifiable as already exact against the named reference only when both hold:

- exact `T < 2^24`
- `2^-126 <= lambda <= 2^103`, with `lambda = lambda_x * lambda_y`

`T-bar` is the CertiSum row bound and is recorded. Certification uses exact `T`, not `T-bar`. If exact `T` exceeds the recorded `T-bar`, the bound is unsound and the receipt is refused.

A 16-element bare FP4 reduction has maximum absolute product sum 576, which is below `2^24`. That fact is disclosed. It does not certify a longer MXFP4 accumulation.

Refusal class is `recompute-required`. Refusal is not a claim that a native result is wrong. The exact sum is still returned.

## Digest

SHA-256, via `dyadic-exact::sha256`, over:

```text
domain tag
|| left codes
|| right codes
|| left scale bytes
|| right scale bytes
|| canonical dyadic bytes of the exact sum (i128 mantissa LE, i32 exponent LE)
|| binary32 bits LE
```

Domain tags:

- `certisum/1/reduce16-bare`
- `certisum/1/reduce16-mxfp4-window`
- `certisum/1/reduce32-mxfp4-block`
- `certisum/1/mxfp4-accumulation`

Bare reductions write empty scale fields. A changed element, a changed scale, or a scale swap with different scale bytes must change the digest.

## Independent oracle

The test oracle is a separately written E2M1 half-unit table

```text
[0, 1, 2, 3, 4, 6, 8, 12, 0, -1, -2, -3, -4, -6, -8, -12]
```

and integer arithmetic. A product contributes `half_a * half_b` quarter-units. The oracle does not call `certisum` or `dyadic-exact`. The table is the OCP E2M1 magnitude set `{0, 0.5, 1, 1.5, 2, 3, 4, 6}` doubled, with the sign bit applied. A Python check of ten products is recorded in RESULTS after the run; it is not a substitute for the kill.

## Consult that changed this freeze

Claude Haiku 4.5 and Gemini 3.5 Flash reviewed the draft before this freeze. Replies: `/home/proart/tmp/certisum-consult/claude-haiku.txt` and `/home/proart/tmp/certisum-consult/gemini-flash.txt`.

Adopted:

- Keep 16-element and 32-element reductions as different functions and domain tags. A window is not certified as an OCP MX block.
- Digest binds codes and scales. Add kills for a planted element change and a scale change.
- Exact reduction must agree across two accumulation orders.
- Certification and the out-of-bound kill use exact `T`.
- `float-rounding-cert` and `integer-island-cert` stay pinned controls. Their receipts are not relabeled as MXFP4 GPU measurements.
- A planted digest mismatch in the `determinism-cert` envelope must FAIL.
- Two 16-element windows of one MXFP4 block, same scales, must sum to the 32-element block reduction.

Not adopted:

- Gemini treated E2M1 code `0x8` as NaN. OCP MX v1.1 FP4 E2M1 has no NaN encoding. The freeze keeps the `dyadic-exact` fold of negative zero.
- Gemini asked the harness to set the host MXCSR FTZ bit. This crate forbids unsafe code and does not use host floating-point arithmetic on the exact path. The binary32 bits come from the integer downcast.
- Gemini's scale formula `S_x + S_y - 254` is not the UE8M0 rule. Scales decode as `2^(code-127)`.

## Frozen fixtures

In-bound MXFP4 accumulation:

- `K = 32`
- every element code `2` (E2M1 value 1)
- every scale `127`
- exact `T = 128`
- class `native-exact-sufficient`

Out-of-bound MXFP4 accumulation:

- `K = 64`
- every element code `7` (E2M1 value 6, half-unit 12)
- left scales `[127, 147]`, right scales `[127, 147]`
- exact `T = 5066549580796416`
- `T >= 2^24`
- class `recompute-required`
- certifiable = false

Seeded campaigns use SplitMix64.

- 16-element bare reductions: seed `0xCE71500000000001`, count 4096
- MXFP4 `K = 32` accumulations: seed `0xCE71500000000002`, count 256

## Kills

A kill fires only on the rule written here. Thresholds are not moved after the run.

K1. Exact reduction matches the independent oracle.

- E2M1 decode: 16/16 codes.
- Single products: 256/256 code pairs.
- Length-2 bare reductions: 65536/65536, every code tuple in `{0..15}^4`.
- Finite UE8M0 scales: 255/255 codes `0x00..=0xFE` decode to `2^(code-127)`. Code `0xFF` is refused.
- Seeded 16-element bare reductions: 4096/4096, seed `0xCE71500000000001`.
- Seeded MXFP4 `K = 32` exact sums: 256/256, seed `0xCE71500000000002`.
- Two accumulation orders of each seeded 16-element reduction agree: 4096/4096.
- Two windows of each seeded MXFP4 block sum to the 32-element reduction: 256/256.

K2. A planted change moves the digest.

- One element code flipped on the in-bound fixture changes the accumulation digest.
- One scale byte changed on the in-bound fixture changes the accumulation digest.
- Two MXFP4 windows with the same codes and different scales have different digests.
- Denominator: 3/3 planted cases change the digest. A planted case whose digest stays equal fires the kill.

K3. An out-of-exact-bound accumulation is refused as certifiable.

- The frozen out-of-bound fixture has exact `T = 5066549580796416`.
- `certify` returns `recompute-required` and `certifiable = false`.
- The in-bound fixture returns `native-exact-sufficient` and `certifiable = true`.
- Denominator: 2/2 fixtures take the frozen class.

K4. Controls and envelope.

- `float-rounding-cert` 0.2.0 `issue` then `verify` accepts, and the E4 control discriminates: 1/1.
- `integer-island-cert` 0.1.0 `issue` then `verify` accepts, and the integer claim class is `bit-identical`: 1/1.
- `determinism-cert` 0.2.0 bitwise envelope over two CPU digests of the in-bound exact sum PASSes: 1/1.
- The same envelope with one digest replaced by the planted-element digest FAILs: 1/1.

Negatives that are deliverables, not kills:

- GPU MXFP4 accumulation: `CouldNotLook`.
- MX dot-product order: implementation-defined. Not certified as a hardware result.
- `determinism-cert` 0.2.0 requires `dyadic-exact ^0.1.0`, so the lock also contains `dyadic-exact` 0.1.0 beside 0.2.0.

## Gates

- `cargo test --locked` on stable and on 1.75.0
- `cargo +1.101.0 clippy --all-targets -- -D warnings`
- `cargo fmt --check`
- README examples compile as doctests
- RESULTS prints every rate with its denominator

Blast radius: new crate, 0 consumers. Disclose.
Publish nothing.
