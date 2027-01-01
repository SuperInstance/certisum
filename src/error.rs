//! Loud failures. Nothing on this path wraps or rounds away an error.

use dyadic_exact::gemm::GemmError;
use dyadic_exact::Error as ExactError;

/// Why a reduction or a certificate was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// A slice length does not match the named reduction.
    BadLength {
        /// Which input failed.
        what: &'static str,
        /// Required length.
        need: usize,
        /// Observed length.
        got: usize,
    },
    /// `K` is not a positive multiple of the OCP MX block size 32.
    BadK,
    /// An element code is outside `0..=15`.
    BadCode(u8),
    /// A UE8M0 scale is the NaN code `0xFF`.
    NonFinite,
    /// An integer product or sum left the checked range.
    Overflow,
    /// The exact `T` exceeded the recorded row bound.
    UnsoundBound,
    /// Propagated `dyadic-exact` failure.
    Exact(ExactError),
    /// Propagated `dyadic-exact` GEMM failure.
    Gemm(GemmError),
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Error::BadLength { what, need, got } => {
                write!(f, "{what}: need {need}, got {got}")
            }
            Error::BadK => f.write_str("K must be a positive multiple of 32"),
            Error::BadCode(code) => write!(f, "FP4 code {code} is outside 0..=15"),
            Error::NonFinite => f.write_str("UE8M0 scale 0xFF is NaN"),
            Error::Overflow => f.write_str("exact integer overflow"),
            Error::UnsoundBound => f.write_str("exact T exceeded T-bar"),
            Error::Exact(e) => write!(f, "dyadic-exact: {e}"),
            Error::Gemm(e) => write!(f, "dyadic-exact gemm: {e}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<ExactError> for Error {
    fn from(e: ExactError) -> Self {
        Error::Exact(e)
    }
}

impl From<GemmError> for Error {
    fn from(e: GemmError) -> Self {
        Error::Gemm(e)
    }
}
