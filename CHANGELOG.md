# Changelog

## 0.2.1

Prose-hygiene patch: reframe the gate-time blast-radius note in RESULTS.md as
history and record that certisum 0.1.0 and 0.2.0 are now live on crates.io.
Behavior-preserving: src/ and tests/ byte-identical to 0.2.0; no dependency,
license, or lock-format change.

## 0.2.0

Additive MXFP6 E2M3/E3M2 and MXFP8 E4M3/E5M2 block coverage through the
`dyadic-exact` 0.2.0 decoders. The 0.1.0 MXFP4 path and goldens stay
byte-identical. MXINT8 stays `not-covered`. GPU leg `CouldNotLook`.

## 0.1.0

CPU-reference certificate for an exact FP4 reduction and an MXFP4
accumulation against `certisum-cpu-exact/1`. GPU leg `CouldNotLook`.
