//! MXFP6 and MXFP8 exact reductions. Decode comes from `dyadic-exact` 0.2.0.
//!
//! The 0.1.0 MXFP4 path is not used here and is not changed.
//! MXINT8 is not covered: `dyadic-exact` 0.2.0 has no MXINT8 decoder.

use dyadic_exact::downcast;
use dyadic_exact::gemm::exact_dot;
use dyadic_exact::mx::{self, MxFormat};
use dyadic_exact::Dyadic;

use crate::bound::{ceil_sqrt, Bound, Stats, T_LIMIT};
use crate::cert::{Class, Receipt, REFERENCE};
use crate::digest::digest_reduction;
use crate::error::Error;
use crate::reduce::Reduction;

/// Formats added in 0.2.0. MXFP4 stays on the 0.1.0 path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WideFormat {
    /// MXFP6, element E2M3.
    Fp6E2m3,
    /// MXFP6, element E3M2.
    Fp6E3m2,
    /// MXFP8, element E4M3.
    Fp8E4m3,
    /// MXFP8, element E5M2.
    Fp8E5m2,
}

impl WideFormat {
    /// Published `dyadic-exact` format tag.
    pub fn mx(self) -> MxFormat {
        match self {
            WideFormat::Fp6E2m3 => MxFormat::Fp6E2m3,
            WideFormat::Fp6E3m2 => MxFormat::Fp6E3m2,
            WideFormat::Fp8E4m3 => MxFormat::Fp8E4m3,
            WideFormat::Fp8E5m2 => MxFormat::Fp8E5m2,
        }
    }

    /// Receipt name.
    pub fn as_str(self) -> &'static str {
        match self {
            WideFormat::Fp6E2m3 => "MXFP6-E2M3",
            WideFormat::Fp6E3m2 => "MXFP6-E3M2",
            WideFormat::Fp8E4m3 => "MXFP8-E4M3",
            WideFormat::Fp8E5m2 => "MXFP8-E5M2",
        }
    }

    /// Element grid exponent. `lambda` is the scale times this grid.
    pub fn grid_exp(self) -> i32 {
        match self {
            WideFormat::Fp6E2m3 => -3,
            WideFormat::Fp6E3m2 => -4,
            WideFormat::Fp8E4m3 => -9,
            WideFormat::Fp8E5m2 => -16,
        }
    }

    fn code_limit(self) -> u8 {
        match self {
            WideFormat::Fp6E2m3 | WideFormat::Fp6E3m2 => 63,
            WideFormat::Fp8E4m3 | WideFormat::Fp8E5m2 => 255,
        }
    }

    fn tag_block(self) -> &'static [u8] {
        match self {
            WideFormat::Fp6E2m3 => b"certisum/2/mxfp6-e2m3-block",
            WideFormat::Fp6E3m2 => b"certisum/2/mxfp6-e3m2-block",
            WideFormat::Fp8E4m3 => b"certisum/2/mxfp8-e4m3-block",
            WideFormat::Fp8E5m2 => b"certisum/2/mxfp8-e5m2-block",
        }
    }

    fn tag_accum(self) -> &'static [u8] {
        match self {
            WideFormat::Fp6E2m3 => b"certisum/2/mxfp6-e2m3-accumulation",
            WideFormat::Fp6E3m2 => b"certisum/2/mxfp6-e3m2-accumulation",
            WideFormat::Fp8E4m3 => b"certisum/2/mxfp8-e4m3-accumulation",
            WideFormat::Fp8E5m2 => b"certisum/2/mxfp8-e5m2-accumulation",
        }
    }
}

/// MXINT8 coverage. The published decoder is absent, so this stays uncovered.
pub const MXINT8_COVERAGE: &str = "not-covered";

/// Decode one unscaled element through `dyadic-exact` 0.2.0.
pub fn decode_wide_elem(fmt: WideFormat, code: u8) -> Result<Dyadic, Error> {
    if code > fmt.code_limit() {
        return Err(Error::BadCode(code));
    }
    match mx::decode_elem(fmt.mx(), code) {
        Ok(value) => Ok(value),
        Err(dyadic_exact::Error::NonFinite) => Err(Error::NonFinite),
        Err(other) => Err(Error::Exact(other)),
    }
}

fn decode_row(
    fmt: WideFormat,
    codes: &[u8],
    scales: &[u8],
    out: &mut [Dyadic],
) -> Result<(), Error> {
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
    for (block, &scale) in scales.iter().enumerate() {
        if scale == mx::UE8M0_NAN {
            return Err(Error::NonFinite);
        }
        let base = block * mx::MX_BLOCK;
        for i in 0..mx::MX_BLOCK {
            let elem = decode_wide_elem(fmt, codes[base + i])?;
            let scale_value = mx::decode_ue8m0(scale)?;
            out[base + i] = elem.mul(&scale_value)?;
        }
    }
    Ok(())
}

fn finish(
    tag: &[u8],
    left: &[u8],
    right: &[u8],
    left_scales: &[u8],
    right_scales: &[u8],
    a: &[Dyadic],
    b: &[Dyadic],
) -> Result<Reduction, Error> {
    let exact = exact_dot(a, b)?;
    let rounded = downcast::to_f32_bits(&exact);
    let digest = digest_reduction(
        tag,
        left,
        right,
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

/// Exact sum of one 32-element MXFP6 or MXFP8 block.
pub fn reduce32_wide(
    fmt: WideFormat,
    left: &[u8],
    left_scale: u8,
    right: &[u8],
    right_scale: u8,
) -> Result<Reduction, Error> {
    if left.len() != mx::MX_BLOCK {
        return Err(Error::BadLength {
            what: "left",
            need: mx::MX_BLOCK,
            got: left.len(),
        });
    }
    if right.len() != mx::MX_BLOCK {
        return Err(Error::BadLength {
            what: "right",
            need: mx::MX_BLOCK,
            got: right.len(),
        });
    }
    let mut a = [Dyadic::ZERO; 32];
    let mut b = [Dyadic::ZERO; 32];
    decode_row(fmt, left, &[left_scale], &mut a)?;
    decode_row(fmt, right, &[right_scale], &mut b)?;
    finish(
        fmt.tag_block(),
        left,
        right,
        &[left_scale],
        &[right_scale],
        &a,
        &b,
    )
}

/// Exact MXFP6 or MXFP8 accumulation. `K` is a positive multiple of 32.
pub fn reduce_wide(
    fmt: WideFormat,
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
    decode_row(fmt, left, left_scales, &mut a)?;
    decode_row(fmt, right, right_scales, &mut b)?;
    finish(
        fmt.tag_accum(),
        left,
        right,
        left_scales,
        right_scales,
        &a,
        &b,
    )
}

fn dyadic_over_pow2(value: Dyadic, exp: i32) -> Result<i128, Error> {
    if value.is_zero() {
        return Ok(0);
    }
    let shift = value.exponent() - exp;
    if shift < 0 {
        return Err(Error::Overflow);
    }
    let mag = value.mantissa().unsigned_abs();
    if shift >= 128 || mag > (u128::MAX >> shift) {
        return Err(Error::Overflow);
    }
    let scaled = mag << shift;
    if scaled > i128::MAX as u128 {
        return Err(Error::Overflow);
    }
    let signed = scaled as i128;
    Ok(if value.sign() < 0 { -signed } else { signed })
}

fn block_nonzero(fmt: WideFormat, codes: &[u8]) -> Result<bool, Error> {
    for &code in codes {
        if !decode_wide_elem(fmt, code)?.is_zero() {
            return Ok(true);
        }
    }
    Ok(false)
}

fn min_nonzero_scale(fmt: WideFormat, codes: &[u8], scales: &[u8]) -> Result<Option<u8>, Error> {
    let mut min_code: Option<u8> = None;
    for (block, &scale) in scales.iter().enumerate() {
        if scale == mx::UE8M0_NAN {
            return Err(Error::NonFinite);
        }
        let base = block * mx::MX_BLOCK;
        if block_nonzero(fmt, &codes[base..base + mx::MX_BLOCK])? {
            min_code = Some(match min_code {
                Some(m) if m <= scale => m,
                _ => scale,
            });
        }
    }
    Ok(min_code)
}

fn integers(
    fmt: WideFormat,
    codes: &[u8],
    scales: &[u8],
    min_code: u8,
) -> Result<Vec<i128>, Error> {
    let mut decoded = vec![Dyadic::ZERO; codes.len()];
    decode_row(fmt, codes, scales, &mut decoded)?;
    let lambda_exp = min_code as i32 - 127 + fmt.grid_exp();
    let mut out = Vec::with_capacity(decoded.len());
    for value in decoded {
        out.push(dyadic_over_pow2(value, lambda_exp)?);
    }
    Ok(out)
}

fn stats(row: &[i128]) -> Result<Stats, Error> {
    let mut l = 0u128;
    let mut m = 0u128;
    let mut q = 0u128;
    for &v in row {
        let a = v.unsigned_abs();
        l = l.checked_add(a).ok_or(Error::Overflow)?;
        if a > m {
            m = a;
        }
        let sq = a.checked_mul(a).ok_or(Error::Overflow)?;
        q = q.checked_add(sq).ok_or(Error::Overflow)?;
    }
    Ok(Stats { l, m, q })
}

/// Full product of two `u128` values, as `(hi, lo)`.
fn mul_u128(a: u128, b: u128) -> (u128, u128) {
    let a0 = u128::from(a as u64);
    let a1 = u128::from((a >> 64) as u64);
    let b0 = u128::from(b as u64);
    let b1 = u128::from((b >> 64) as u64);
    let p00 = a0 * b0;
    let p01 = a0 * b1;
    let p10 = a1 * b0;
    let p11 = a1 * b1;

    let mut lo = p00;
    let mut hi = p11;
    let (lo1, carry1) = lo.overflowing_add(p01 << 64);
    lo = lo1;
    hi += (p01 >> 64) + u128::from(carry1);
    let (lo2, carry2) = lo.overflowing_add(p10 << 64);
    lo = lo2;
    hi += (p10 >> 64) + u128::from(carry2);
    (hi, lo)
}

/// Smallest integer `s` with `s*s >= n`, for a product that may exceed `u128`.
fn ceil_sqrt_wide(hi: u128, lo: u128) -> u128 {
    if hi == 0 {
        return ceil_sqrt(lo);
    }
    let mut low = 1u128;
    let mut high = u128::MAX;
    while low < high {
        let mid = low + (high - low) / 2;
        let (square_hi, square_lo) = mul_u128(mid, mid);
        let square_ge = square_hi > hi || (square_hi == hi && square_lo >= lo);
        if square_ge {
            high = mid;
        } else {
            low = mid + 1;
        }
    }
    low
}

fn row_bound(a: &Stats, b: &Stats) -> Result<u128, Error> {
    let c1 = a.l.checked_mul(b.m).ok_or(Error::Overflow)?;
    let c2 = a.m.checked_mul(b.l).ok_or(Error::Overflow)?;
    // `q * q` exceeds `u128` on the frozen E4M3 and E5M2 out-of-bound fixtures.
    let (prod_hi, prod_lo) = mul_u128(a.q, b.q);
    Ok(c1.min(c2).min(ceil_sqrt_wide(prod_hi, prod_lo)))
}

fn exact_t(a: &[i128], b: &[i128]) -> Result<u128, Error> {
    let mut t = 0u128;
    for (&x, &y) in a.iter().zip(b.iter()) {
        let p = x
            .unsigned_abs()
            .checked_mul(y.unsigned_abs())
            .ok_or(Error::Overflow)?;
        t = t.checked_add(p).ok_or(Error::Overflow)?;
    }
    Ok(t)
}

/// Exact bound of one MXFP6 or MXFP8 accumulation in the format grid unit.
pub fn bound_wide(
    fmt: WideFormat,
    left: &[u8],
    left_scales: &[u8],
    right: &[u8],
    right_scales: &[u8],
) -> Result<Bound, Error> {
    if left.len() != right.len() {
        return Err(Error::BadLength {
            what: "right codes",
            need: left.len(),
            got: right.len(),
        });
    }
    if left.is_empty() || left.len() % mx::MX_BLOCK != 0 {
        return Err(Error::BadK);
    }
    if left_scales.len() != left.len() / mx::MX_BLOCK {
        return Err(Error::BadLength {
            what: "left scales",
            need: left.len() / mx::MX_BLOCK,
            got: left_scales.len(),
        });
    }
    if right_scales.len() != right.len() / mx::MX_BLOCK {
        return Err(Error::BadLength {
            what: "right scales",
            need: right.len() / mx::MX_BLOCK,
            got: right_scales.len(),
        });
    }
    let left_min = min_nonzero_scale(fmt, left, left_scales)?;
    let right_min = min_nonzero_scale(fmt, right, right_scales)?;
    let (lambda_x_exp, lambda_y_exp, left_ints, right_ints) = match (left_min, right_min) {
        (None, _) | (_, None) => {
            let zeros = vec![0i128; left.len()];
            (0, 0, zeros.clone(), zeros)
        }
        (Some(lm), Some(rm)) => (
            lm as i32 - 127 + fmt.grid_exp(),
            rm as i32 - 127 + fmt.grid_exp(),
            integers(fmt, left, left_scales, lm)?,
            integers(fmt, right, right_scales, rm)?,
        ),
    };
    let lambda_exp = lambda_x_exp
        .checked_add(lambda_y_exp)
        .ok_or(Error::Overflow)?;
    let exact = exact_t(&left_ints, &right_ints)?;
    let t_bar = row_bound(&stats(&left_ints)?, &stats(&right_ints)?)?;
    if exact > t_bar {
        return Err(Error::UnsoundBound);
    }
    let both_zero = left_min.is_none() || right_min.is_none();
    let guards = both_zero || (-126..=103).contains(&lambda_exp);
    Ok(Bound {
        lambda_x_exp,
        lambda_y_exp,
        lambda_exp,
        exact_t: exact,
        t_bar,
        guards_hold: guards,
        certifiable: exact < T_LIMIT && guards,
    })
}

/// Certify one MXFP6 or MXFP8 accumulation against [`REFERENCE`].
pub fn certify_wide(
    fmt: WideFormat,
    left: &[u8],
    left_scales: &[u8],
    right: &[u8],
    right_scales: &[u8],
) -> Result<Receipt, Error> {
    let reduction = reduce_wide(fmt, left, left_scales, right, right_scales)?;
    let bound = bound_wide(fmt, left, left_scales, right, right_scales)?;
    let certifiable = bound.certifiable;
    let class = if certifiable {
        Class::NativeExactSufficient
    } else {
        Class::RecomputeRequired
    };
    Ok(Receipt {
        reference: REFERENCE,
        format: fmt.as_str(),
        scale_type: "UE8M0",
        block_size: 32,
        k: left.len(),
        reduction,
        bound,
        class,
        certifiable,
    })
}
