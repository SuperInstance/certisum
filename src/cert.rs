//! Certificate of one MXFP4 accumulation against the named CPU reference.

use crate::bound::{bound_mxfp4, Bound};
use crate::digest::hex32;
use crate::error::Error;
use crate::reduce::{reduce_mxfp4, Reduction};

/// Named reference. The MX specification does not fix accumulation order.
pub const REFERENCE: &str = "certisum-cpu-exact/1";

/// Whether the exact bound licenses a native-exact claim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// Exact `T < 2^24` and the exponent guards hold.
    NativeExactSufficient,
    /// The sufficient condition failed. The exact sum is still available.
    RecomputeRequired,
}

impl Class {
    /// Wire name.
    pub fn as_str(self) -> &'static str {
        match self {
            Class::NativeExactSufficient => "native-exact-sufficient",
            Class::RecomputeRequired => "recompute-required",
        }
    }
}

/// One accumulation receipt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    /// Named reference.
    pub reference: &'static str,
    /// Element format.
    pub format: &'static str,
    /// Scale type.
    pub scale_type: &'static str,
    /// OCP MX block size.
    pub block_size: usize,
    /// Reduction length.
    pub k: usize,
    /// Exact reduction.
    pub reduction: Reduction,
    /// Bound.
    pub bound: Bound,
    /// Class.
    pub class: Class,
    /// True only for [`Class::NativeExactSufficient`].
    pub certifiable: bool,
}

/// Certify one MXFP4 accumulation against [`REFERENCE`].
///
/// A refusal is `recompute-required`. It is not a claim that a native result
/// is wrong. This function does not observe a GPU.
pub fn certify_mxfp4(
    left: &[u8],
    left_scales: &[u8],
    right: &[u8],
    right_scales: &[u8],
) -> Result<Receipt, Error> {
    let reduction = reduce_mxfp4(left, left_scales, right, right_scales)?;
    let bound = bound_mxfp4(left, left_scales, right, right_scales)?;
    let certifiable = bound.certifiable;
    let class = if certifiable {
        Class::NativeExactSufficient
    } else {
        Class::RecomputeRequired
    };
    Ok(Receipt {
        reference: REFERENCE,
        format: "MXFP4-E2M1",
        scale_type: "UE8M0",
        block_size: 32,
        k: left.len(),
        reduction,
        bound,
        class,
        certifiable,
    })
}

/// Plain receipt text. It names the reference and does not claim GPU agreement.
pub fn render_receipt(receipt: &Receipt) -> String {
    format!(
        "reference={}\nformat={}\nscale_type={}\nblock_size={}\nk={}\nclass={}\ncertifiable={}\nexact_t={}\nt_bar={}\nlambda_exp={}\nguards_hold={}\nf32_bits={:08x}\nf32_inexact={}\ndigest={}\ngpu=CouldNotLook\n",
        receipt.reference,
        receipt.format,
        receipt.scale_type,
        receipt.block_size,
        receipt.k,
        receipt.class.as_str(),
        receipt.certifiable,
        receipt.bound.exact_t,
        receipt.bound.t_bar,
        receipt.bound.lambda_exp,
        receipt.bound.guards_hold,
        receipt.reduction.f32_bits,
        receipt.reduction.f32_inexact,
        hex32(&receipt.reduction.digest),
    )
}
