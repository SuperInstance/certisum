//! Exact `T` and the CertiSum row bound, in the MXFP4 half-scale unit.

use dyadic_exact::mx::{self, MxFormat};
use dyadic_exact::Dyadic;

use crate::error::Error;
use crate::reduce::decode_mxfp4_row;

/// `2^24`. Native FP32 exactness needs every partial absolute sum below this.
pub const T_LIMIT: u128 = 1 << 24;

/// Row statistics used by the CertiSum row bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stats {
    /// `sum |a_k|`.
    pub l: u128,
    /// `max |a_k|`.
    pub m: u128,
    /// `sum a_k^2`.
    pub q: u128,
}

/// Bound record for one MXFP4 accumulation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bound {
    /// Exponent of `lambda_x`.
    pub lambda_x_exp: i32,
    /// Exponent of `lambda_y`.
    pub lambda_y_exp: i32,
    /// Exponent of `lambda = lambda_x * lambda_y`.
    pub lambda_exp: i32,
    /// Exact `T = sum |a_k b_k|`.
    pub exact_t: u128,
    /// Row bound `T-bar`.
    pub t_bar: u128,
    /// True when the exponent guards hold, or when both rows are zero.
    pub guards_hold: bool,
    /// True when exact `T < 2^24` and the guards hold.
    pub certifiable: bool,
}

/// Smallest integer `s` with `s*s >= n`.
pub fn ceil_sqrt(n: u128) -> u128 {
    if n <= 1 {
        return n;
    }
    let mut lo = 1u128;
    let mut hi = 1u128 << 64;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if mid > u128::MAX / mid || mid * mid >= n {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    lo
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

fn row_bound(a: &Stats, b: &Stats) -> Result<u128, Error> {
    let c1 = a.l.checked_mul(b.m).ok_or(Error::Overflow)?;
    let c2 = a.m.checked_mul(b.l).ok_or(Error::Overflow)?;
    let prod = a.q.checked_mul(b.q).ok_or(Error::Overflow)?;
    Ok(c1.min(c2).min(ceil_sqrt(prod)))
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

fn block_nonzero(codes: &[u8]) -> bool {
    codes.iter().any(|&code| code & 7 != 0)
}

/// Smallest scale among blocks that contain a nonzero element.
fn min_nonzero_scale(codes: &[u8], scales: &[u8]) -> Result<Option<u8>, Error> {
    let mut min_code: Option<u8> = None;
    for (block, &scale) in scales.iter().enumerate() {
        if scale == mx::UE8M0_NAN {
            return Err(Error::NonFinite);
        }
        let base = block * mx::MX_BLOCK;
        if block_nonzero(&codes[base..base + mx::MX_BLOCK]) {
            min_code = Some(match min_code {
                Some(m) if m <= scale => m,
                _ => scale,
            });
        }
    }
    Ok(min_code)
}

fn integers(codes: &[u8], scales: &[u8], min_code: u8) -> Result<Vec<i128>, Error> {
    let mut decoded = vec![Dyadic::ZERO; codes.len()];
    decode_mxfp4_row(codes, scales, &mut decoded)?;
    // lambda = half the smallest scale = 2^(min_code - 128).
    let lambda_exp = min_code as i32 - 128;
    let mut out = Vec::with_capacity(decoded.len());
    for value in decoded {
        out.push(dyadic_over_pow2(value, lambda_exp)?);
    }
    Ok(out)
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

fn guards_hold(lambda_exp: i32) -> bool {
    (-126..=103).contains(&lambda_exp)
}

/// Exact bound of one MXFP4 accumulation.
pub fn bound_mxfp4(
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
    let left_min = min_nonzero_scale(left, left_scales)?;
    let right_min = min_nonzero_scale(right, right_scales)?;
    let (lambda_x_exp, lambda_y_exp, left_ints, right_ints) = match (left_min, right_min) {
        (None, _) | (_, None) => {
            let zeros = vec![0i128; left.len()];
            (0, 0, zeros.clone(), zeros)
        }
        (Some(lm), Some(rm)) => (
            lm as i32 - 128,
            rm as i32 - 128,
            integers(left, left_scales, lm)?,
            integers(right, right_scales, rm)?,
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
    let guards = both_zero || guards_hold(lambda_exp);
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

/// Decode one scaled element. Used by callers that want the published decoder.
pub fn decode_element(code: u8, scale: u8) -> Result<Dyadic, Error> {
    if code > 15 {
        return Err(Error::BadCode(code));
    }
    if scale == mx::UE8M0_NAN {
        return Err(Error::NonFinite);
    }
    Ok(mx::decode_scaled(MxFormat::Fp4, code, scale)?)
}
