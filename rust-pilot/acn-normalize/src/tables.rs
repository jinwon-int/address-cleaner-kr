//! Constant tables ported from `regions.py` and `typo.py`.

/// `regions.ALL_SIDO_NAMES`: 17 current provinces, then 3 legacy names. Order matters:
/// the repeat detector uses the first name that appears twice.
pub const ALL_SIDO_NAMES: [&str; 20] = [
    "서울특별시",
    "부산광역시",
    "대구광역시",
    "인천광역시",
    "광주광역시",
    "대전광역시",
    "울산광역시",
    "세종특별자치시",
    "경기도",
    "강원특별자치도",
    "충청북도",
    "충청남도",
    "전북특별자치도",
    "전라남도",
    "경상북도",
    "경상남도",
    "제주특별자치도",
    "강원도",
    "전라북도",
    "제주도",
];

/// `typo.BASE_TYPO_REPLACEMENTS`, applied in order with plain substring replacement.
/// Extra rules loaded from `--typo-rules` JSON are out of scope for this pilot.
pub const BASE_TYPO_REPLACEMENTS: [(&str, &str); 12] = [
    ("서울틀벽시", "서울특별시"),
    ("서울특벽시", "서울특별시"),
    ("서욽특별시", "서울특별시"),
    ("서울시", "서울특별시"),
    ("인천광여깃", "인천광역시"),
    ("인천시", "인천광역시"),
    ("인천 광역시", "인천광역시"),
    ("인천광역시 시 ", "인천광역시 "),
    ("경기도 도 ", "경기도 "),
    ("논현도", "논현동"),
    ("프루지오", "푸르지오"),
    ("게양대로", "계양대로"),
];

/// `typo.apply_typo_replacements` with only the base table.
///
/// ```
/// assert_eq!(acn_normalize::tables::apply_typo_replacements("서울틀벽시 프루지오"), "서울특별시 푸르지오");
/// ```
pub fn apply_typo_replacements(text: &str) -> String {
    let mut out = text.to_owned();
    for (from, to) in BASE_TYPO_REPLACEMENTS {
        if out.contains(from) {
            out = out.replace(from, to);
        }
    }
    out
}

/// `normalizer.UNIT_LETTER_NAMES` in dict order.
pub const UNIT_LETTER_NAMES: [(&str, &str); 4] =
    [("에이", "A"), ("비", "B"), ("씨", "C"), ("디", "D")];

/// `normalizer.BUILDING_DONG_MARKERS`.
pub const BUILDING_DONG_MARKERS: [&str; 18] = [
    "가", "나", "다", "라", "마", "바", "사", "아", "자", "차", "카", "타", "파", "하", "에이",
    "비", "씨", "디",
];

/// `normalizer.COMMON_INVALID_MARKERS`.
pub const COMMON_INVALID_MARKERS: [&str; 8] = [
    "주소없음",
    "미상",
    "없음",
    "미정",
    "확인중",
    "해당없음",
    "불명",
    "없다",
];
