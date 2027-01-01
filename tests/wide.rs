//! 0.2.0 kills. The oracle decodes from the bit layout and does not call dyadic-exact.

use certisum::cert::Class;
use certisum::digest::hex32;
use certisum::wide::{certify_wide, decode_wide_elem, reduce_wide, WideFormat, MXINT8_COVERAGE};
use certisum::Error;
use std::fs;
use std::path::PathBuf;

const FORMATS: [WideFormat; 4] = [
    WideFormat::Fp6E2m3,
    WideFormat::Fp6E3m2,
    WideFormat::Fp8E4m3,
    WideFormat::Fp8E5m2,
];

fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn norm(mut mant: i128, mut exp: i32) -> (i128, i32) {
    if mant == 0 {
        return (0, 0);
    }
    while mant % 2 == 0 {
        mant /= 2;
        exp += 1;
    }
    (mant, exp)
}

/// Independent bit-layout decode. `None` means non-finite or out of width.
fn oracle_elem(fmt: WideFormat, code: u8) -> Option<(i128, i32)> {
    match fmt {
        WideFormat::Fp6E2m3 => {
            if code > 63 {
                return None;
            }
            let e = ((code >> 3) & 0x3) as i32;
            let m = (code & 7) as i128;
            let (mant, exp) = if e == 0 { (m, -3) } else { (8 | m, e - 4) };
            let signed = if code & 0x20 != 0 { -mant } else { mant };
            Some(norm(signed, exp))
        }
        WideFormat::Fp6E3m2 => {
            if code > 63 {
                return None;
            }
            let e = ((code >> 2) & 0x7) as i32;
            let m = (code & 3) as i128;
            let (mant, exp) = if e == 0 { (m, -4) } else { (4 | m, e - 5) };
            let signed = if code & 0x20 != 0 { -mant } else { mant };
            Some(norm(signed, exp))
        }
        WideFormat::Fp8E4m3 => {
            let mag = code & 0x7f;
            if mag == 0x7f {
                return None;
            }
            let e = (mag >> 3) as i32;
            let m = (mag & 7) as i128;
            let (mant, exp) = if e == 0 { (m, -9) } else { (8 | m, e - 10) };
            let signed = if code & 0x80 != 0 { -mant } else { mant };
            Some(norm(signed, exp))
        }
        WideFormat::Fp8E5m2 => {
            let mag = code & 0x7f;
            if mag >= 0x7c {
                return None;
            }
            let e = (mag >> 2) as i32;
            let m = (mag & 3) as i128;
            let (mant, exp) = if e == 0 { (m, -16) } else { (4 | m, e - 17) };
            let signed = if code & 0x80 != 0 { -mant } else { mant };
            Some(norm(signed, exp))
        }
    }
}

fn oracle_sum(
    fmt: WideFormat,
    left: &[u8],
    left_scales: &[u8],
    right: &[u8],
    right_scales: &[u8],
) -> (i128, i32) {
    let mut terms: Vec<(i128, i32)> = Vec::new();
    for block in 0..left_scales.len() {
        let sl = left_scales[block] as i32 - 127;
        let sr = right_scales[block] as i32 - 127;
        for i in 0..32 {
            let idx = block * 32 + i;
            let (lm, le) = oracle_elem(fmt, left[idx]).expect("finite left");
            let (rm, re) = oracle_elem(fmt, right[idx]).expect("finite right");
            let prod = lm.checked_mul(rm).expect("oracle product");
            terms.push((prod, le + re + sl + sr));
        }
    }
    let min_exp = terms.iter().map(|t| t.1).min().unwrap_or(0);
    let mut acc = 0i128;
    for (prod, exp) in terms {
        let shift = (exp - min_exp) as u32;
        let scaled = if prod == 0 {
            0
        } else {
            prod.checked_shl(shift).expect("oracle shift")
        };
        acc = acc.checked_add(scaled).expect("oracle add");
    }
    norm(acc, min_exp)
}

fn sample_code(fmt: WideFormat, draw: u64) -> u8 {
    match fmt {
        WideFormat::Fp6E2m3 | WideFormat::Fp6E3m2 => (draw % 64) as u8,
        WideFormat::Fp8E4m3 => {
            // finite codes only: skip 0x7F and 0xFF
            let mut code = (draw % 254) as u8;
            if code >= 0x7f {
                code += 1;
            }
            code
        }
        WideFormat::Fp8E5m2 => {
            let idx = (draw % 248) as u16;
            let mut seen = 0u16;
            for cand in 0u16..256 {
                let mag = (cand as u8) & 0x7f;
                if mag < 0x7c {
                    if seen == idx {
                        return cand as u8;
                    }
                    seen += 1;
                }
            }
            0
        }
    }
}

fn inbound_code(fmt: WideFormat) -> u8 {
    match fmt {
        WideFormat::Fp8E4m3 => 56,
        WideFormat::Fp8E5m2 => 1,
        WideFormat::Fp6E2m3 => 8,
        WideFormat::Fp6E3m2 => 12,
    }
}

fn inbound_t(fmt: WideFormat) -> u128 {
    match fmt {
        WideFormat::Fp8E4m3 => 8_388_608,
        WideFormat::Fp8E5m2 => 32,
        WideFormat::Fp6E2m3 => 2_048,
        WideFormat::Fp6E3m2 => 8_192,
    }
}

fn outbound_code(fmt: WideFormat) -> u8 {
    match fmt {
        WideFormat::Fp8E4m3 => 126,
        WideFormat::Fp8E5m2 => 123,
        WideFormat::Fp6E2m3 | WideFormat::Fp6E3m2 => 31,
    }
}

fn outbound_t(fmt: WideFormat) -> u128 {
    match fmt {
        WideFormat::Fp8E4m3 => 1_851_167_661_286_584_550_948_864,
        WideFormat::Fp8E5m2 => 496_919_035_289_917_870_616_513_540_521_984,
        WideFormat::Fp6E2m3 => 126_663_739_519_910_400,
        WideFormat::Fp6E3m2 => 7_061_644_215_723_360_256,
    }
}

#[test]
fn k0_mxfp4_path_byte_identical_and_golden() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let frozen = [
        (
            "src/reduce.rs",
            "dfd781fd8490432f9568ced1c49c76fedeae3398fc389bcc1dfb124322b7b3cd",
        ),
        (
            "src/bound.rs",
            "3f287a7e75f5eeb00ad685b5d3c19a4255820e897b0375680db0bc38feb8864a",
        ),
        (
            "src/cert.rs",
            "f5c284dc7a6449f9bc79df9dbcbff8be591f262231731d162802dc1f8fb4e19c",
        ),
        (
            "src/digest.rs",
            "714ed0a528f40c07490a22b445ec6668e7a87fc0cf67be17414ee9f6e419ca06",
        ),
        (
            "src/error.rs",
            "a0e83c14ef6790778b9d9cd58f8bf756e58da133956088862696d54a825fdd1a",
        ),
        (
            "src/compose.rs",
            "43e9a55f9bf639b0bc56534252114499f12afba26166f2a9052ac2bda8a12b6a",
        ),
        (
            "tests/kills.rs",
            "a980d06aea1c44cf4ff1a6c9b5fd30430d436b01de8c088261232114ae82263c",
        ),
    ];
    let mut matched = 0u32;
    for (rel, expect) in frozen {
        let bytes = fs::read(root.join(rel)).expect(rel);
        let digest = dyadic_exact::sha256::sha256(&bytes);
        assert_eq!(hex32(&digest), expect, "{rel}");
        matched += 1;
    }
    assert_eq!(matched, 7);
    let left = [2u8; 32];
    let receipt = certisum::certify_mxfp4(&left, &[127], &left, &[127]).unwrap();
    assert_eq!(receipt.bound.exact_t, 128);
    assert_eq!(
        hex32(&receipt.reduction.digest),
        "9337573d9b1fe772314aa9e698f119c69335d0abcba0ad4b6ea5ff9109f7180b"
    );
    println!("mxfp4_path_hashes/mxfp4_path_files = {matched}/7");
    assert_eq!(MXINT8_COVERAGE, "not-covered");
}

#[test]
fn k1_decode_matches_independent_oracle() {
    let mut e2m3 = 0u32;
    let mut e3m2 = 0u32;
    for code in 0u8..64 {
        for fmt in [WideFormat::Fp6E2m3, WideFormat::Fp6E3m2] {
            let got = decode_wide_elem(fmt, code).unwrap();
            let expect = oracle_elem(fmt, code).unwrap();
            assert_eq!((got.mantissa(), got.exponent()), expect, "{fmt:?} {code}");
            if fmt == WideFormat::Fp6E2m3 {
                e2m3 += 1;
            } else {
                e3m2 += 1;
            }
        }
    }
    let mut e4 = 0u32;
    let mut e4_refused = 0u32;
    for code in 0u8..=255 {
        match oracle_elem(WideFormat::Fp8E4m3, code) {
            Some(expect) => {
                let got = decode_wide_elem(WideFormat::Fp8E4m3, code).unwrap();
                assert_eq!((got.mantissa(), got.exponent()), expect, "e4m3 {code}");
                e4 += 1;
            }
            None => {
                assert_eq!(
                    decode_wide_elem(WideFormat::Fp8E4m3, code),
                    Err(Error::NonFinite)
                );
                e4_refused += 1;
            }
        }
    }
    let mut e5 = 0u32;
    let mut e5_refused = 0u32;
    for code in 0u8..=255 {
        match oracle_elem(WideFormat::Fp8E5m2, code) {
            Some(expect) => {
                let got = decode_wide_elem(WideFormat::Fp8E5m2, code).unwrap();
                assert_eq!((got.mantissa(), got.exponent()), expect, "e5m2 {code}");
                e5 += 1;
            }
            None => {
                assert_eq!(
                    decode_wide_elem(WideFormat::Fp8E5m2, code),
                    Err(Error::NonFinite)
                );
                e5_refused += 1;
            }
        }
    }
    assert_eq!(
        decode_wide_elem(WideFormat::Fp6E2m3, 64),
        Err(Error::BadCode(64))
    );
    assert_eq!(
        decode_wide_elem(WideFormat::Fp6E3m2, 64),
        Err(Error::BadCode(64))
    );
    let e4m3_56 = decode_wide_elem(WideFormat::Fp8E4m3, 56).unwrap();
    let e5m2_56 = decode_wide_elem(WideFormat::Fp8E5m2, 56).unwrap();
    assert_ne!(
        (e4m3_56.mantissa(), e4m3_56.exponent()),
        (e5m2_56.mantissa(), e5m2_56.exponent())
    );
    assert_eq!((e2m3, e3m2, e4, e5), (64, 64, 254, 248));
    assert_eq!((e4_refused, e5_refused), (2, 8));
    println!("e2m3_decode/e2m3_codes = {e2m3}/64");
    println!("e3m2_decode/e3m2_codes = {e3m2}/64");
    println!("e4m3_finite_decode/e4m3_finite = {e4}/254");
    println!("e5m2_finite_decode/e5m2_finite = {e5}/248");
    println!("e4m3_nonfinite_refused/e4m3_nonfinite = {e4_refused}/2");
    println!("e5m2_nonfinite_refused/e5m2_nonfinite = {e5_refused}/8");
}

fn run_seeded(fmt: WideFormat, k: usize, seed: u64, count: u32) -> u32 {
    let mut state = seed;
    let mut matched = 0u32;
    let blocks = k / 32;
    for _ in 0..count {
        let mut left = vec![0u8; k];
        let mut right = vec![0u8; k];
        let mut ls = vec![0u8; blocks];
        let mut rs = vec![0u8; blocks];
        for slot in left.iter_mut() {
            *slot = sample_code(fmt, splitmix64(&mut state));
        }
        for slot in right.iter_mut() {
            *slot = sample_code(fmt, splitmix64(&mut state));
        }
        for slot in ls.iter_mut() {
            *slot = 120 + (splitmix64(&mut state) % 16) as u8;
        }
        for slot in rs.iter_mut() {
            *slot = 120 + (splitmix64(&mut state) % 16) as u8;
        }
        let got = reduce_wide(fmt, &left, &ls, &right, &rs).unwrap();
        let expect = oracle_sum(fmt, &left, &ls, &right, &rs);
        assert_eq!(
            (got.exact.mantissa(), got.exact.exponent()),
            expect,
            "{fmt:?} k={k}"
        );
        matched += 1;
    }
    matched
}

#[test]
fn k1_seeded_reductions_match_oracle() {
    let mut k32 = 0u32;
    let mut k64 = 0u32;
    for fmt in FORMATS {
        let a = run_seeded(fmt, 32, 0xCE71_5000_0000_0011, 128);
        let b = run_seeded(fmt, 64, 0xCE71_5000_0000_0012, 64);
        assert_eq!(a, 128);
        assert_eq!(b, 64);
        k32 += a;
        k64 += b;
        println!("{}_seeded_k32/seeded_k32 = {a}/128", fmt.as_str());
        println!("{}_seeded_k64/seeded_k64 = {b}/64", fmt.as_str());
    }
    assert_eq!(k32, 512);
    assert_eq!(k64, 256);
    println!("seeded_k32_matched/seeded_k32 = {k32}/512");
    println!("seeded_k64_matched/seeded_k64 = {k64}/256");
}

#[test]
fn k1_heterogeneous_fixture_matches_oracle() {
    let mut matched = 0u32;
    for fmt in FORMATS {
        let code = inbound_code(fmt);
        let left = vec![code; 64];
        let right = vec![code; 64];
        let scales = [120u8, 130u8];
        let got = reduce_wide(fmt, &left, &scales, &right, &scales).unwrap();
        let expect = oracle_sum(fmt, &left, &scales, &right, &scales);
        assert_eq!((got.exact.mantissa(), got.exact.exponent()), expect);
        matched += 1;
    }
    assert_eq!(matched, 4);
    println!("heterogeneous_matched/heterogeneous_formats = {matched}/4");
}

#[test]
fn k2_planted_scale_changes_digest() {
    let mut changed = 0u32;
    let mut nan_refused = 0u32;
    for fmt in FORMATS {
        let code = inbound_code(fmt);
        let left = vec![code; 32];
        let right = vec![code; 32];
        let base = certify_wide(fmt, &left, &[127], &right, &[127]).unwrap();
        let planted = certify_wide(fmt, &left, &[128], &right, &[127]).unwrap();
        assert_ne!(base.reduction.digest, planted.reduction.digest);
        changed += 1;
        assert_eq!(
            certify_wide(fmt, &left, &[0xFF], &right, &[127]),
            Err(Error::NonFinite)
        );
        nan_refused += 1;
    }
    assert_eq!(changed, 4);
    assert_eq!(nan_refused, 4);
    println!("planted_scale_digest_changes/formats = {changed}/4");
    println!("nan_scale_refused/formats = {nan_refused}/4");
}

#[test]
fn k3_bound_classes() {
    let mut inside = 0u32;
    let mut outside = 0u32;
    for fmt in FORMATS {
        let code = inbound_code(fmt);
        let left = vec![code; 32];
        let receipt = certify_wide(fmt, &left, &[127], &left, &[127]).unwrap();
        assert_eq!(receipt.bound.exact_t, inbound_t(fmt), "{}", fmt.as_str());
        assert_eq!(receipt.class, Class::NativeExactSufficient);
        assert!(receipt.certifiable);
        inside += 1;

        let wide = outbound_code(fmt);
        let left = vec![wide; 64];
        let receipt = certify_wide(fmt, &left, &[127, 147], &left, &[127, 147]).unwrap();
        assert_eq!(receipt.bound.exact_t, outbound_t(fmt), "{}", fmt.as_str());
        assert_eq!(receipt.class, Class::RecomputeRequired);
        assert!(!receipt.certifiable);
        outside += 1;
    }
    let ones = vec![60u8; 32];
    let refused = certify_wide(WideFormat::Fp8E5m2, &ones, &[127], &ones, &[127]).unwrap();
    assert_eq!(refused.bound.exact_t, 137_438_953_472);
    assert_eq!(refused.class, Class::RecomputeRequired);
    assert!(!refused.certifiable);
    // The real sum of 32 products of 1*1 is exactly 32. The refusal is the grid bound.
    assert_eq!(refused.reduction.exact, dyadic_exact::Dyadic::from_int(32));
    assert_eq!(inside, 4);
    assert_eq!(outside, 4);
    println!("inbound_classes/formats = {inside}/4");
    println!("outbound_refused/formats = {outside}/4");
    println!("e5m2_all_ones_refused/e5m2_all_ones = 1/1");
}
