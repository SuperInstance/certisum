//! # certisum
//!
//! CPU-reference certificate for an exact MX block reduction.
//!
//! The named reference is `certisum-cpu-exact/1`. OCP MX v1.1 leaves the
//! MX dot-product accumulation implementation-defined. This crate certifies
//! the exact reduction against that named reference. It does not claim that
//! GPUs agree.
//!
//! The 0.1.0 MXFP4 path stays byte-identical:
//!
//! - [`reduce::reduce16_bare`] sums 16 bare E2M1 products.
//! - [`reduce::reduce16_mxfp4_window`] sums a 16-element MXFP4 window.
//!   A window is not an OCP MX block.
//! - [`reduce::reduce32_mxfp4_block`] sums one OCP MXFP4 block of 32.
//! - [`cert::certify_mxfp4`] certifies a longer MXFP4 accumulation only when
//!   exact `T < 2^24` and the exponent guards hold.
//!
//! Version 0.2.0 adds MXFP6 E2M3/E3M2 and MXFP8 E4M3/E5M2 through
//! [`wide::certify_wide`]. Those decoders come from `dyadic-exact` 0.2.0.
//! MXINT8 is `not-covered`: the published decoder is absent.
//!
//! Decode, the exact dot, the binary32 downcast, and SHA-256 come from
//! `dyadic-exact` 0.2.0. The GPU leg is `CouldNotLook`.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod bound;
pub mod cert;
pub mod compose;
pub mod digest;
pub mod error;
pub mod reduce;
pub mod wide;

pub use cert::{certify_mxfp4, render_receipt, Class, Receipt, REFERENCE};
pub use error::Error;
pub use reduce::{
    reduce16_bare, reduce16_mxfp4_window, reduce32_mxfp4_block, reduce_mxfp4, Reduction, REDUCE16,
};

/// Frozen 0.1.0 pre-registration digest.
pub const PREREG_SHA256: &str = "19b2352226059b761a88d98ae60424ee79aa507e2d6453b465e092e79f6b1e63";

/// Frozen 0.2.0 pre-registration digest.
pub const PREREG_020_SHA256: &str =
    "2fa2b0989b7350d33d05a898edfb67961fcfc332db804df9fa0854daef8cc4f2";

/// GPU MX accumulation was not run.
pub const GPU_LEG: &str = "CouldNotLook";

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
