//! Print the frozen fixture classes and the composed-control outcomes.

use certisum::cert::{certify_mxfp4, render_receipt};
use certisum::compose::pinned_controls;
use certisum::wide::{certify_wide, WideFormat, MXINT8_COVERAGE};
use certisum::GPU_LEG;

fn main() {
    let left = [2u8; 32];
    let right = [2u8; 32];
    let inside = certify_mxfp4(&left, &[127], &right, &[127]).expect("in-bound");
    let outside =
        certify_mxfp4(&[7u8; 64], &[127, 147], &[7u8; 64], &[127, 147]).expect("out-of-bound");
    let controls = pinned_controls(&inside.reduction.digest).expect("controls");

    println!("gpu_leg={GPU_LEG}");
    println!("mxint8_coverage={MXINT8_COVERAGE}");
    println!("fixture_classes/fixtures=2/2");
    println!(
        "inbound class={} exact_t={} certifiable={}",
        inside.class.as_str(),
        inside.bound.exact_t,
        inside.certifiable
    );
    println!(
        "outbound class={} exact_t={} certifiable={}",
        outside.class.as_str(),
        outside.bound.exact_t,
        outside.certifiable
    );

    let e4 = [56u8; 32];
    let wide = certify_wide(WideFormat::Fp8E4m3, &e4, &[127], &e4, &[127]).expect("e4m3");
    println!(
        "mxfp8_e4m3 class={} exact_t={} certifiable={}",
        wide.class.as_str(),
        wide.bound.exact_t,
        wide.certifiable
    );

    println!(
        "float_accepted={} control_discriminates={}",
        controls.float_accepted, controls.float_control_discriminates
    );
    println!(
        "island_accepted={} claim={}",
        controls.island_accepted,
        controls.island_claim.as_deref().unwrap_or("none")
    );
    println!(
        "envelope_decision={}",
        controls.envelope_decision.as_deref().unwrap_or("none")
    );
    print!("{}", render_receipt(&inside));
}
