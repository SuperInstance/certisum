//! # certisum
//!
//! CPU-reference certificate for an exact FP4 reduction.
//!
//! The named reference is `certisum-cpu-exact/1`. OCP MX v1.1 leaves the
//! MX dot-product accumulation implementation-defined. This crate certifies
//! the exact reduction against that named reference. It does not claim that
//! GPUs agree.
//!
//! Two reductions stay separate:
//!
//! - [`reduce::reduce16_bare`] sums 16 bare E2M1 products.
//! - [`reduce::reduce16_mxfp4_window`] sums a 16-element MXFP4 window.
//!   A window is not an OCP MX block.
//! - [`reduce::reduce32_mxfp4_block`] sums one OCP MXFP4 block of 32.
//! - [`cert::certify_mxfp4`] certifies a longer MXFP4 accumulation only when
//!   exact `T < 2^24` and the exponent guards hold.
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

pub use cert::{certify_mxfp4, render_receipt, Class, Receipt, REFERENCE};
pub use error::Error;
pub use reduce::{
    reduce16_bare, reduce16_mxfp4_window, reduce32_mxfp4_block, reduce_mxfp4, Reduction, REDUCE16,
};

/// Frozen pre-registration digest.
pub const PREREG_SHA256: &str = "19b2352226059b761a88d98ae60424ee79aa507e2d6453b465e092e79f6b1e63";

/// GPU MXFP4 accumulation was not run.
pub const GPU_LEG: &str = "CouldNotLook";

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
