//! Exact FP4 reductions. Decode and the dot come from `dyadic-exact` 0.2.0.

use dyadic_exact::downcast;
use dyadic_exact::gemm::exact_dot;
use dyadic_exact::mx::{self, MxFormat};
use dyadic_exact::Dyadic;

use crate::digest::{
    digest_reduction, TAG_ACCUMULATION, TAG_REDUCE16_BARE, TAG_REDUCE16_WINDOW, TAG_REDUCE32_BLOCK,
};
use crate::error::Error;

/// Bare FP4 and MXFP4 window length named by the 16-element reduction.
pub const REDUCE16: usize = 16;

/// One exact reduction and its digest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reduction {
    /// Exact sum of the decoded products.
    pub exact: Dyadic,
    /// Correctly rounded binary32 bits of [`Self::exact`].
    pub f32_bits: u32,
    /// True when those bits are not the exact sum.
    pub f32_inexact: bool,
    /// SHA-256 of the canonical record.
    pub digest: [u8; 32],
}

fn check_codes(what: &'static str, codes: &[u8], need: usize) -> Result<(), Error> {
    if codes.len() != need {
        return Err(Error::BadLength {
            what,
            need,
            got: codes.len(),
        });
    }
    for &code in codes {
        if code > 15 {
            return Err(Error::BadCode(code));
        }
    }
    Ok(())
}

fn finish(
    tag: &[u8],
    left_codes: &[u8],
    right_codes: &[u8],
    left_scales: &[u8],
    right_scales: &[u8],
    left: &[Dyadic],
    right: &[Dyadic],
) -> Result<Reduction, Error> {
    let exact = exact_dot(left, right)?;
    let rounded = downcast::to_f32_bits(&exact);
    let digest = digest_reduction(
        tag,
        left_codes,
        right_codes,
        left_scales,
        right_scales,
        &exact,
        rounded.value,
    );
    Ok(Reduction {
        exact,
        f32_bits: rounded.value,
        f32_inexact: rounded.inexact,
        digest,
    })
}

fn decode_bare(codes: &[u8], out: &mut [Dyadic]) -> Result<(), Error> {
    for (slot, &code) in out.iter_mut().zip(codes.iter()) {
        *slot = dyadic_exact::from_e2m1(code);
    }
    Ok(())
}

fn decode_scaled(codes: &[u8], scale: u8, out: &mut [Dyadic]) -> Result<(), Error> {
    if scale == mx::UE8M0_NAN {
        return Err(Error::NonFinite);
    }
    for (slot, &code) in out.iter_mut().zip(codes.iter()) {
        *slot = mx::decode_scaled(MxFormat::Fp4, code, scale)?;
    }
    Ok(())
}

/// Exact sum of 16 bare E2M1 products. No block scale.
pub fn reduce16_bare(left: &[u8], right: &[u8]) -> Result<Reduction, Error> {
    check_codes("left", left, REDUCE16)?;
    check_codes("right", right, REDUCE16)?;
    let mut a = [Dyadic::ZERO; REDUCE16];
    let mut b = [Dyadic::ZERO; REDUCE16];
    decode_bare(left, &mut a)?;
    decode_bare(right, &mut b)?;
    finish(TAG_REDUCE16_BARE, left, right, &[], &[], &a, &b)
}

/// Exact sum of 16 MXFP4 products under one UE8M0 scale per side.
///
/// This is a window, not an OCP MX block. The OCP MXFP4 block size is 32.
pub fn reduce16_mxfp4_window(
    left: &[u8],
    left_scale: u8,
    right: &[u8],
    right_scale: u8,
) -> Result<Reduction, Error> {
    check_codes("left", left, REDUCE16)?;
    check_codes("right", right, REDUCE16)?;
    let mut a = [Dyadic::ZERO; REDUCE16];
    let mut b = [Dyadic::ZERO; REDUCE16];
    decode_scaled(left, left_scale, &mut a)?;
    decode_scaled(right, right_scale, &mut b)?;
    finish(
        TAG_REDUCE16_WINDOW,
        left,
        right,
        &[left_scale],
        &[right_scale],
        &a,
        &b,
    )
}

/// Exact sum of one OCP MXFP4 block: 32 elements and one UE8M0 scale per side.
pub fn reduce32_mxfp4_block(
    left: &[u8],
    left_scale: u8,
    right: &[u8],
    right_scale: u8,
) -> Result<Reduction, Error> {
    check_codes("left", left, mx::MX_BLOCK)?;
    check_codes("right", right, mx::MX_BLOCK)?;
    let mut a = [Dyadic::ZERO; 32];
    let mut b = [Dyadic::ZERO; 32];
    decode_scaled(left, left_scale, &mut a)?;
    decode_scaled(right, right_scale, &mut b)?;
    finish(
        TAG_REDUCE32_BLOCK,
        left,
        right,
        &[left_scale],
        &[right_scale],
        &a,
        &b,
    )
}

/// Decode one logical MXFP4 row. `K` must be a positive multiple of 32.
pub fn decode_mxfp4_row(codes: &[u8], scales: &[u8], out: &mut [Dyadic]) -> Result<(), Error> {
    let k = codes.len();
    if k == 0 || k % mx::MX_BLOCK != 0 {
        return Err(Error::BadK);
    }
    if scales.len() != k / mx::MX_BLOCK {
        return Err(Error::BadLength {
            what: "scales",
            need: k / mx::MX_BLOCK,
            got: scales.len(),
        });
    }
    if out.len() < k {
        return Err(Error::BadLength {
            what: "decode scratch",
            need: k,
            got: out.len(),
        });
    }
    check_codes("codes", codes, k)?;
    let mut block = 0;
    while block < scales.len() {
        let scale = scales[block];
        let base = block * mx::MX_BLOCK;
        decode_scaled(
            &codes[base..base + mx::MX_BLOCK],
            scale,
            &mut out[base..base + mx::MX_BLOCK],
        )?;
        block += 1;
    }
    Ok(())
}

/// Exact MXFP4 accumulation of length `K`, a positive multiple of 32.
pub fn reduce_mxfp4(
    left: &[u8],
    left_scales: &[u8],
    right: &[u8],
    right_scales: &[u8],
) -> Result<Reduction, Error> {
    if left.len() != right.len() {
        return Err(Error::BadLength {
            what: "right codes",
            need: left.len(),
            got: right.len(),
        });
    }
    let mut a = vec![Dyadic::ZERO; left.len()];
    let mut b = vec![Dyadic::ZERO; right.len()];
    decode_mxfp4_row(left, left_scales, &mut a)?;
    decode_mxfp4_row(right, right_scales, &mut b)?;
    finish(
        TAG_ACCUMULATION,
        left,
        right,
        left_scales,
        right_scales,
        &a,
        &b,
    )
}
