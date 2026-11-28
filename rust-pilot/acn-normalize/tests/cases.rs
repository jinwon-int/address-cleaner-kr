//! Cases ported from `tests/test_normalizer.py` (expected values copied verbatim),
//! plus property tests. Byte parity on 20,060 inputs lives in `rust-pilot/parity`.

use acn_normalize::preprocess::preprocess_raw_address;
use acn_normalize::{base_for_search, compact_for_epost, normalize_for_search};
use proptest::prelude::*;

fn norm(raw: &str) -> acn_normalize::NormalizedAddress {
    normalize_for_search(raw).expect("no regex runtime error")
}

#[test]
fn lot_address_keeps_building_detail() {
    let r = norm("경기도 파주시 테스트동 12-34 샘플펠리스 제909동 제1층 제101호");
    assert_eq!(
        r.query,
        "경기도 파주시 테스트동 12-34 샘플펠리스 제909동 제101호"
    );
    assert_eq!(r.kind, "lot");
    assert!(r.searchable());
}

#[test]
fn lot_address_removes_orphan_dong_before_unit() {
    for (unit, expected) in [
        ("동402호", "402호"),
        ("동 402호", "402호"),
        ("동 제402호", "제402호"),
    ] {
        let r = norm(&format!("경기도 부천시 소사구 샘플동 98-7 {unit}"));
        assert_eq!(
            r.query,
            format!("경기도 부천시 소사구 샘플동 98-7 {expected}")
        );
    }
}

#[test]
fn lot_address_keeps_identified_and_legal_dong() {
    for unit in ["101동 402호", "A동 402호"] {
        let r = norm(&format!("경기도 부천시 소사구 샘플동 98-7 {unit}"));
        assert_eq!(r.query, format!("경기도 부천시 소사구 샘플동 98-7 {unit}"));
    }
}

#[test]
fn lot_address_removes_extra_lot_marker() {
    let r = norm("경기도 파주시 샘플동 9외 1필지 샘플타운 제102동 제4층 제401호");
    assert_eq!(r.query, "경기도 파주시 샘플동 9 샘플타운 제102동 제401호");
    assert_eq!(r.kind, "lot");
}

#[test]
fn road_address_keeps_detail_after_building_number() {
    let r = norm("서울특별시 강남구 테헤란로 152 강남파이낸스센터 10층");
    assert_eq!(r.query, "서울특별시 강남구 테헤란로 152 강남파이낸스센터");
    assert_eq!(r.kind, "road");
}

#[test]
fn lot_detail_excludes_spaced_mountain_lot_number() {
    let r = norm("서울특별시 강남구 테스트동 산 12-3 어떤빌라 101호");
    assert_eq!(r.kind, "lot");
    assert_eq!(r.detail, "어떤빌라 101호");
}

#[test]
fn compact_for_epost_road_and_lot() {
    assert_eq!(
        compact_for_epost(
            "경기도 파주시 샘플3길 22 샘플펠리스 제909동 제101호",
            "road"
        )
        .unwrap(),
        "샘플3길 22"
    );
    assert_eq!(
        compact_for_epost(
            "경기도 파주시 테스트동 12-34 샘플펠리스 제909동 제101호",
            "lot"
        )
        .unwrap(),
        "테스트동 12-34"
    );
    assert_eq!(compact_for_epost("아무거나 1", "building").unwrap(), "");
}

#[test]
fn preprocess_repairs_missing_spaces() {
    assert_eq!(
        preprocess_raw_address("경기도파주시테스트동12-34").unwrap(),
        "경기도 파주시 테스트동 12-34"
    );
}

#[test]
fn malformed_and_unrecognized_are_not_searchable() {
    let r = norm("주소 미상");
    assert_eq!((r.query.as_str(), r.kind), ("", "invalid"));
    assert!(!r.searchable());
    let r = norm("경기도 파주시 샘플펠리스 제909동 제1층 제101호");
    assert_eq!(
        (r.query.as_str(), r.kind, r.status),
        ("", "invalid", "unrecognized")
    );
}

#[test]
fn empty_nan_and_marker_inputs() {
    assert_eq!(norm("").status, "empty");
    assert_eq!(norm("  NaN ").status, "empty");
    assert_eq!(norm("미상").status, "invalid_marker");
}

#[test]
fn building_kind_and_base() {
    let r = norm("인천광역시 미추홀구 샘플동 샘플아이빌 402호");
    assert_eq!(r.kind, "building");
    assert_eq!(
        base_for_search(&r.query, r.kind).unwrap(),
        "인천광역시 미추홀구 샘플동 샘플아이빌"
    );
}

#[test]
fn eighty_char_split_is_char_based() {
    // > 80 Hangul syllables (3 bytes each): a byte-based cut would panic mid-char.
    let raw = format!("서울특별시 강남구 테스트동 12-3 {} 101호", "가".repeat(120));
    assert!(normalize_for_search(&raw).is_ok());
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    /// Never errors or panics on arbitrary short strings (Hangul-heavy alphabet).
    #[test]
    fn total_on_arbitrary_input(s in "[가-힣0-9 \\-()제동호층,외필지번지의ㅣ%=<>A-Za-z\t]{0,120}") {
        let r = normalize_for_search(&s).unwrap();
        prop_assert!(["road", "lot", "building", "invalid", "empty"].contains(&r.kind));
        prop_assert_eq!(r.searchable(), r.status == "ok" && !r.query.is_empty());
        if r.status == "ok" {
            prop_assert!(!r.query.is_empty());
            prop_assert_eq!(r.query.trim(), r.query.as_str());
            prop_assert!(!r.query.contains("  "));
        } else {
            prop_assert!(r.query.is_empty());
        }
    }

    /// Cleaning output never contains characters the API rejects.
    #[test]
    fn ok_queries_have_no_sql_filter_chars(s in "[가-힣0-9 \\-%=<>\\[\\]]{0,80}") {
        let r = normalize_for_search(&s).unwrap();
        prop_assert!(!r.query.contains(['%', '=', '<', '>', '[', ']']));
    }
}
