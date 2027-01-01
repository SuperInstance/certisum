//! Pre-registered kills. The oracle in this file does not call dyadic-exact.

use certisum::bound::T_LIMIT;
use certisum::cert::{certify_mxfp4, Class};
use certisum::compose::{envelope_decision, pinned_controls};
use certisum::digest::hex32;
use certisum::reduce::{reduce16_bare, reduce16_mxfp4_window, reduce32_mxfp4_block, reduce_mxfp4};
use certisum::Error;
use dyadic_exact::mx;

/// Half-units of OCP E2M1. Value = half/2. Written here, not imported.
const HALF: [i8; 16] = [0, 1, 2, 3, 4, 6, 8, 12, 0, -1, -2, -3, -4, -6, -8, -12];

fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn oracle_bare_quarter(left: &[u8], right: &[u8]) -> i128 {
    let mut sum = 0i128;
    for (&a, &b) in left.iter().zip(right.iter()) {
        sum += i128::from(HALF[a as usize]) * i128::from(HALF[b as usize]);
    }
    sum
}

fn oracle_matches_bare(left: &[u8], right: &[u8]) -> bool {
    let quarter = oracle_bare_quarter(left, right);
    let got = reduce16_bare(left, right).expect("bare reduction");
    // quarter-units are quarters: exact = quarter * 2^-2.
    let expect = dyadic_exact::Dyadic::new(quarter, -2).expect("oracle dyadic");
    got.exact == expect
}

fn inbound() -> (Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>) {
    (vec![2u8; 32], vec![127u8; 1], vec![2u8; 32], vec![127u8; 1])
}

fn outbound() -> (Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>) {
    (
        vec![7u8; 64],
        vec![127u8, 147u8],
        vec![7u8; 64],
        vec![127u8, 147u8],
    )
}

#[test]
fn k1_e2m1_codes_match_oracle_table() {
    let mut matched = 0u32;
    for code in 0u8..16 {
        let value = dyadic_exact::from_e2m1(code);
        let half = i128::from(HALF[code as usize]);
        let expect = dyadic_exact::Dyadic::new(half, -1).expect("half");
        assert_eq!(value, expect, "code {code}");
        matched += 1;
    }
    assert_eq!(matched, 16);
    println!("e2m1_codes_matched/e2m1_codes = {matched}/16");
}

#[test]
fn k1_single_products_match_oracle() {
    let mut matched = 0u32;
    for a in 0u8..16 {
        for b in 0u8..16 {
            let mut left = [0u8; 16];
            let mut right = [0u8; 16];
            left[0] = a;
            right[0] = b;
            assert!(oracle_matches_bare(&left, &right), "product {a}*{b}");
            matched += 1;
        }
    }
    assert_eq!(matched, 256);
    println!("single_products_matched/single_products = {matched}/256");
}

#[test]
fn k1_length2_reductions_exhaustive() {
    let mut matched = 0u32;
    for a0 in 0u8..16 {
        for a1 in 0u8..16 {
            for b0 in 0u8..16 {
                for b1 in 0u8..16 {
                    let mut left = [0u8; 16];
                    let mut right = [0u8; 16];
                    left[0] = a0;
                    left[1] = a1;
                    right[0] = b0;
                    right[1] = b1;
                    assert!(
                        oracle_matches_bare(&left, &right),
                        "length-2 {a0},{a1} x {b0},{b1}"
                    );
                    matched += 1;
                }
            }
        }
    }
    assert_eq!(matched, 65536);
    println!("length2_matched/length2 = {matched}/65536");
}

#[test]
fn k1_ue8m0_finite_scales() {
    let mut matched = 0u32;
    for code in 0u8..=0xFE {
        let got = mx::decode_ue8m0(code).expect("finite scale");
        let expect = dyadic_exact::Dyadic::pow2(code as i32 - 127);
        assert_eq!(got, expect, "scale {code}");
        matched += 1;
    }
    assert_eq!(mx::decode_ue8m0(0xFF), Err(dyadic_exact::Error::NonFinite));
    assert_eq!(matched, 255);
    println!("ue8m0_finite_matched/ue8m0_finite = {matched}/255");
}

#[test]
fn k1_seeded_bare16_and_order() {
    let mut state = 0xCE71_5000_0000_0001;
    let mut matched = 0u32;
    let mut order_matched = 0u32;
    for _ in 0..4096 {
        let mut left = [0u8; 16];
        let mut right = [0u8; 16];
        for i in 0..16 {
            left[i] = (splitmix64(&mut state) & 0x0f) as u8;
            right[i] = (splitmix64(&mut state) & 0x0f) as u8;
        }
        assert!(oracle_matches_bare(&left, &right));
        matched += 1;
        let forward = reduce16_bare(&left, &right).unwrap();
        let mut left_rev = left;
        let mut right_rev = right;
        left_rev.reverse();
        right_rev.reverse();
        let reverse = reduce16_bare(&left_rev, &right_rev).unwrap();
        assert_eq!(forward.exact, reverse.exact);
        order_matched += 1;
    }
    assert_eq!(matched, 4096);
    assert_eq!(order_matched, 4096);
    println!("seeded_bare16_matched/seeded_bare16 = {matched}/4096");
    println!("order_agreements/seeded_bare16 = {order_matched}/4096");
}

fn oracle_mxfp4_sum(
    left: &[u8],
    left_scales: &[u8],
    right: &[u8],
    right_scales: &[u8],
) -> dyadic_exact::Dyadic {
    // Independent accumulation in a common exponent. half-units, then scale.
    // product value = (half_l/2)*2^(sl-127) * (half_r/2)*2^(sr-127)
    //              = half_l * half_r * 2^(sl+sr-256)
    let mut terms: Vec<(i128, i32)> = Vec::new();
    for block in 0..left_scales.len() {
        let sl = left_scales[block] as i32;
        let sr = right_scales[block] as i32;
        let exp = sl + sr - 256;
        for i in 0..32 {
            let idx = block * 32 + i;
            let prod = i128::from(HALF[left[idx] as usize]) * i128::from(HALF[right[idx] as usize]);
            terms.push((prod, exp));
        }
    }
    let min_exp = terms.iter().map(|t| t.1).min().unwrap_or(0);
    let mut acc = 0i128;
    for (prod, exp) in terms {
        let shift = (exp - min_exp) as u32;
        let scaled = prod.checked_shl(shift).expect("oracle shift");
        acc = acc.checked_add(scaled).expect("oracle add");
    }
    dyadic_exact::Dyadic::new(acc, min_exp).expect("oracle sum")
}

#[test]
fn k1_seeded_mxfp4_k32_and_windows() {
    let mut state = 0xCE71_5000_0000_0002;
    let mut matched = 0u32;
    let mut windows = 0u32;
    for _ in 0..256 {
        let mut left = [0u8; 32];
        let mut right = [0u8; 32];
        for i in 0..32 {
            left[i] = (splitmix64(&mut state) & 0x0f) as u8;
            right[i] = (splitmix64(&mut state) & 0x0f) as u8;
        }
        let ls = (splitmix64(&mut state) % 255) as u8;
        let rs = (splitmix64(&mut state) % 255) as u8;
        let got = reduce_mxfp4(&left, &[ls], &right, &[rs]).unwrap();
        let expect = oracle_mxfp4_sum(&left, &[ls], &right, &[rs]);
        assert_eq!(got.exact, expect);
        matched += 1;

        let w0 = reduce16_mxfp4_window(&left[..16], ls, &right[..16], rs).unwrap();
        let w1 = reduce16_mxfp4_window(&left[16..], ls, &right[16..], rs).unwrap();
        let block = reduce32_mxfp4_block(&left, ls, &right, rs).unwrap();
        let merged = w0.exact.add(&w1.exact).unwrap();
        assert_eq!(merged, block.exact);
        windows += 1;
    }
    assert_eq!(matched, 256);
    assert_eq!(windows, 256);
    println!("seeded_mxfp4_k32_matched/seeded_mxfp4_k32 = {matched}/256");
    println!("window_pairs_equal_block/seeded_mxfp4_k32 = {windows}/256");
}

#[test]
fn k2_planted_changes_move_digest() {
    let (l, ls, r, rs) = inbound();
    let base = certify_mxfp4(&l, &ls, &r, &rs).unwrap();

    let mut flipped = l.clone();
    flipped[0] ^= 0x01;
    let planted_elem = certify_mxfp4(&flipped, &ls, &r, &rs).unwrap();
    assert_ne!(base.reduction.digest, planted_elem.reduction.digest);

    let mut scaled = ls.clone();
    scaled[0] = 128;
    let planted_scale = certify_mxfp4(&l, &scaled, &r, &rs).unwrap();
    assert_ne!(base.reduction.digest, planted_scale.reduction.digest);

    let codes = [2u8; 16];
    let win_a = reduce16_mxfp4_window(&codes, 127, &codes, 127).unwrap();
    let win_b = reduce16_mxfp4_window(&codes, 128, &codes, 127).unwrap();
    assert_ne!(win_a.digest, win_b.digest);

    println!("planted_digest_changes/planted_cases = 3/3");
    println!("inbound_digest = {}", hex32(&base.reduction.digest));
    println!(
        "planted_element_digest = {}",
        hex32(&planted_elem.reduction.digest)
    );
}

#[test]
fn k3_out_of_bound_refused() {
    let (l, ls, r, rs) = inbound();
    let inside = certify_mxfp4(&l, &ls, &r, &rs).unwrap();
    assert_eq!(inside.bound.exact_t, 128);
    assert!(inside.bound.exact_t < T_LIMIT);
    assert_eq!(inside.class, Class::NativeExactSufficient);
    assert!(inside.certifiable);

    let (l, ls, r, rs) = outbound();
    let outside = certify_mxfp4(&l, &ls, &r, &rs).unwrap();
    assert_eq!(outside.bound.exact_t, 5_066_549_580_796_416);
    assert!(outside.bound.exact_t >= T_LIMIT);
    assert_eq!(outside.class, Class::RecomputeRequired);
    assert!(!outside.certifiable);
    println!("fixture_classes/fixtures = 2/2");
    println!(
        "outbound_exact_t/t_limit = {}/{}",
        outside.bound.exact_t, T_LIMIT
    );
}

#[test]
fn k3_nan_scale_refused() {
    let codes = [2u8; 16];
    assert_eq!(
        reduce16_mxfp4_window(&codes, 0xFF, &codes, 127),
        Err(Error::NonFinite)
    );
}

#[test]
fn k4_pinned_controls_and_envelope() {
    let (l, ls, r, rs) = inbound();
    let base = certify_mxfp4(&l, &ls, &r, &rs).unwrap();
    let report = pinned_controls(&base.reduction.digest).expect("controls");
    assert!(report.float_accepted);
    assert!(report.float_control_discriminates);
    assert!(report.island_accepted);
    assert_eq!(report.island_claim.as_deref(), Some("bit-identical"));
    assert_eq!(report.envelope_decision.as_deref(), Some("PASS"));

    let mut flipped = l.clone();
    flipped[0] ^= 0x01;
    let planted = certify_mxfp4(&flipped, &ls, &r, &rs).unwrap();
    let fail = envelope_decision(&base.reduction.digest, &planted.reduction.digest).unwrap();
    assert_eq!(fail, "FAIL");
    println!("float_control_accepted/float_control = 1/1");
    println!("island_control_accepted/island_control = 1/1");
    println!("envelope_pass/envelope_match = 1/1");
    println!("envelope_fail/envelope_planted = 1/1");
}

#[test]
fn refuses_code_above_15() {
    let mut left = [0u8; 16];
    left[0] = 16;
    let right = [0u8; 16];
    assert_eq!(reduce16_bare(&left, &right), Err(Error::BadCode(16)));
}
