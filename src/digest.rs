//! Canonical digest of one exact reduction.

use dyadic_exact::sha256;
use dyadic_exact::Dyadic;

/// Domain tag for a 16-element bare FP4 reduction.
pub const TAG_REDUCE16_BARE: &[u8] = b"certisum/1/reduce16-bare";
/// Domain tag for a 16-element MXFP4 window. A window is not an OCP MX block.
pub const TAG_REDUCE16_WINDOW: &[u8] = b"certisum/1/reduce16-mxfp4-window";
/// Domain tag for one OCP MXFP4 block of 32 elements.
pub const TAG_REDUCE32_BLOCK: &[u8] = b"certisum/1/reduce32-mxfp4-block";
/// Domain tag for an MXFP4 accumulation whose length is a multiple of 32.
pub const TAG_ACCUMULATION: &[u8] = b"certisum/1/mxfp4-accumulation";

/// SHA-256 over the domain tag, codes, scales, exact sum, and binary32 bits.
pub fn digest_reduction(
    tag: &[u8],
    left_codes: &[u8],
    right_codes: &[u8],
    left_scales: &[u8],
    right_scales: &[u8],
    exact: &Dyadic,
    f32_bits: u32,
) -> [u8; 32] {
    let mut canon = [0u8; dyadic_exact::dyadic::CANONICAL_BYTES];
    exact.to_canonical_bytes(&mut canon);
    let mut buf = Vec::with_capacity(
        tag.len()
            + left_codes.len()
            + right_codes.len()
            + left_scales.len()
            + right_scales.len()
            + canon.len()
            + 4,
    );
    buf.extend_from_slice(tag);
    buf.extend_from_slice(left_codes);
    buf.extend_from_slice(right_codes);
    buf.extend_from_slice(left_scales);
    buf.extend_from_slice(right_scales);
    buf.extend_from_slice(&canon);
    buf.extend_from_slice(&f32_bits.to_le_bytes());
    sha256::sha256(&buf)
}

/// Lowercase hex of a digest.
pub fn hex32(digest: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for b in digest {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}
