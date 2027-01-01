//! Composition of the published certificate organs.
//!
//! The float-rounding and integer-island records are pinned controls. They
//! are not MXFP4 GPU measurements.

use determinism_cert::cert;
use determinism_cert::json::{parse_json, Json};
use float_rounding_cert::{issue as float_issue, verify as float_verify};
use integer_island_cert::{issue as island_issue, verify as island_verify};

use crate::digest::hex32;

/// Outcome of the pinned controls and one CPU digest envelope.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComposeReport {
    /// `float-rounding-cert` 0.2.0 accepted its pinned record.
    pub float_accepted: bool,
    /// The E4 float control discriminated.
    pub float_control_discriminates: bool,
    /// `integer-island-cert` 0.1.0 accepted its pinned record.
    pub island_accepted: bool,
    /// Integer claim class, when the island record verified.
    pub island_claim: Option<String>,
    /// `determinism-cert` decision for the supplied digests.
    pub envelope_decision: Option<String>,
}

fn envelope_body(left_hex: &str, right_hex: &str) -> Result<Json, String> {
    let text = format!(
        r#"{{
          "claim": {{"class": "bitwise", "bound": null}},
          "fixture_kind": "synthetic",
          "artefact": {{"name": "certisum-cpu-exact", "dtype": "u8", "count": 32, "by_construction": true}},
          "devices": [
            {{"id": "cpu-reference", "platform": "certisum-cpu-exact/1", "output_sha256": "{left_hex}"}},
            {{"id": "cpu-recompute", "platform": "certisum-cpu-exact/1", "output_sha256": "{right_hex}"}}
          ],
          "provenance": {{"gpu": "CouldNotLook", "note": "CPU digests only. No GPU MXFP4 kernel was launched."}}
        }}"#
    );
    parse_json(&text).map_err(|e| format!("determinism-cert body: {e}"))
}

/// Issue and verify a bitwise envelope over two CPU digests.
pub fn envelope_decision(left: &[u8; 32], right: &[u8; 32]) -> Result<String, String> {
    let body = envelope_body(&hex32(left), &hex32(right))?;
    let (envelope, _) = cert::issue(&body)?;
    let report = cert::verify(&envelope);
    report
        .decision
        .ok_or_else(|| format!("determinism-cert verify failed: {:?}", report.errors))
}

/// Run the pinned controls and a matching-digest envelope.
pub fn pinned_controls(digest: &[u8; 32]) -> Result<ComposeReport, String> {
    let float_doc = float_issue()?;
    let float_report = float_verify(&float_doc);
    let island_doc = island_issue()?;
    let island_report = island_verify(&island_doc);
    let decision = envelope_decision(digest, digest)?;
    let overclaim = float_rounding_cert::spec::refuses_overclaim(
        "certisum names certisum-cpu-exact/1 and records the GPU leg as CouldNotLook",
    );
    if overclaim.is_some() {
        return Err("receipt wording was refused as an overclaim".into());
    }
    Ok(ComposeReport {
        float_accepted: float_report.accepted(),
        float_control_discriminates: float_report.control_discriminates(),
        island_accepted: island_report.accepted(),
        island_claim: island_report
            .claim_class()
            .map(|class| class.as_str().to_string()),
        envelope_decision: Some(decision),
    })
}
