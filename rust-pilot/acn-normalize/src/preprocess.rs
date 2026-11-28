//! `preprocess_raw_address` and its helpers: clean a noisy Excel/HUG address string
//! before query extraction. Steps run in exactly the Python order.

use crate::patterns as p;
use crate::rx::{Res, char_boundary, has_any, normalize_spaces, py_strip, sub, sub_if, sub_with};
use crate::tables::apply_typo_replacements;
use crate::units::normalize_unit_dong;

/// `to_addr_str` for string input: strip, and treat `"nan"` (any case) as empty.
pub fn to_addr_str(raw: &str) -> String {
    let text = py_strip(raw);
    if text.to_lowercase() == "nan" {
        String::new()
    } else {
        text.to_owned()
    }
}

/// Cut the area/drawing legal description; keep its first 호 as detail.
fn strip_legal_description(text: &str) -> Res<String> {
    if !has_any(text, &["㎡", "도면"]) {
        return Ok(text.to_owned());
    }
    let Some(start) = p::LEGAL_DESC_START_RE.find(text)? else {
        return Ok(text.to_owned());
    };
    let (head, tail) = text.split_at(start.start());
    let head = match p::LEGAL_DESC_UNIT_RE.find(tail)? {
        Some(unit) => format!("{head} {}", unit.as_str()),
        None => head.to_owned(),
    };
    Ok(normalize_spaces(&head))
}

/// Fold `(법정동[, 건물명])` annotations: drop echoes, keep new building names.
fn fold_annotation_parens(text: &str) -> Res<String> {
    if !text.contains('(') {
        return Ok(normalize_spaces(text));
    }
    let text = sub_if(&p::ROAD_HINT_PAREN_RE, text, " ", &["도로명"])?;
    let folded = sub_with(&p::ANNOTATION_PAREN_RE, &text, |caps| {
        let extra = normalize_spaces(caps.name("extra").map_or("", |m| m.as_str()));
        if extra.is_empty() || p::ANNOTATION_ECHO_FULL.is_match(&extra)? {
            return Ok(" ".to_owned());
        }
        let Some(whole) = caps.get(0) else {
            return Ok(" ".to_owned());
        };
        let rest = format!("{}{}", &text[..whole.start()], &text[whole.end()..]);
        Ok(if rest.contains(extra.as_str()) {
            " ".to_owned()
        } else {
            format!(" {extra} ")
        })
    })?;
    Ok(normalize_spaces(&folded))
}

/// Keep only the last copy when a whole address was written twice.
fn drop_repeated_address(text: String) -> Res<String> {
    for (pattern, name) in p::SIDO_REPEAT_RES.iter().zip(crate::tables::ALL_SIDO_NAMES) {
        // A regex hit is a substring hit, so fewer than 2 substring hits => < 2 matches.
        if text.matches(name).nth(1).is_none() {
            continue;
        }
        let mut last = None;
        let mut count = 0usize;
        for m in pattern.find_iter(&text) {
            last = Some(m?.start());
            count += 1;
        }
        if let (true, Some(start)) = (count >= 2, last) {
            return Ok(text[start..].to_owned());
        }
    }
    Ok(text)
}

/// Commas outside parentheses become spaces.
fn commas_to_spaces(text: &str) -> String {
    let mut depth = 0usize;
    text.chars()
        .map(|ch| {
            match ch {
                '(' => depth += 1,
                ')' => depth = depth.saturating_sub(1),
                _ => {}
            }
            if ch == ',' && depth == 0 { ' ' } else { ch }
        })
        .collect()
}

/// Remove `외 N필지` / standalone `N필지` while parenthesised text is protected.
fn strip_et_al(text: &str) -> Res<String> {
    let mut placeholders: Vec<String> = Vec::new();
    let mut text = sub_with(&p::PAREN_CONTENT_RE, text, |caps| {
        placeholders.push(caps.get(0).map_or("", |m| m.as_str()).to_owned());
        Ok(format!("__P{}__", placeholders.len() - 1))
    })?;
    text = sub_if(&p::ET_AL_RE, &text, "", &["외"])?;
    text = sub_if(&p::STANDALONE_PILJI, &text, "", &["필지"])?;
    for (i, value) in placeholders.iter().enumerate() {
        text = text.replace(&format!("__P{i}__"), value);
    }
    Ok(text)
}

/// Repairs for broken 동/층/호 spellings seen in real failures.
fn repair_units(text: &str) -> Res<String> {
    let steps: [(&fancy_regex::Regex, &str, &[&str]); 15] = [
        (&p::HO_HO, "${1}", &["호호"]),
        (&p::BEONJI_HO, "${1} ${2}", &["번지"]),
        (&p::BEONJI, "${1}", &["번지"]),
        (&p::UI_DASH, "${1}-${2}", &["의"]),
        (&p::DEUNG_TYPO, "${1}동", &["등"]),
        (&p::LETTER_BEFORE_FLOOR, "${1}동 ", &["층"]),
        (&p::OFFICETEL_FILLER, " ", &["오피스텔"]),
        (&p::LETTER_DASH_HO, "${1}동 ", &["-"]),
        (&p::DOUBLE_DASH_HO, " ${1}호", &["--"]),
        (&p::ORPHAN_DASH_DONG, " ", &["-동"]),
        (&p::FLOOR_DONG_RESIDUE, " ", &["층동"]),
        (
            &p::JAMO_RESIDUE,
            "",
            &[
                "ㅏ", "ㅐ", "ㅑ", "ㅒ", "ㅓ", "ㅔ", "ㅕ", "ㅖ", "ㅗ", "ㅘ", "ㅙ", "ㅚ", "ㅛ", "ㅜ",
                "ㅝ", "ㅞ", "ㅟ", "ㅠ", "ㅡ", "ㅢ", "ㅣ",
            ],
        ),
        (&p::METRO_SPACE, "${1} ", &["특별시", "광역시", "특별자치"]),
        (
            &p::SHORT_SIDO_SPACE,
            "${1} ",
            &[
                "인천", "서울", "경기", "부산", "대구", "광주", "대전", "울산", "세종", "경북",
                "경남", "충북", "충남", "전북", "전남", "강원", "제주",
            ],
        ),
        (&p::DO_SPACE, "${1} ", &["도"]),
    ];
    let mut text = text.to_owned();
    for (re, template, needles) in steps {
        text = sub_if(re, &text, template, needles)?;
    }
    Ok(text)
}

/// Missing-space repairs, applied to the first 80 chars only (legacy behaviour).
fn repair_spacing_head(text: &str) -> Res<String> {
    let cut = char_boundary(text, 80);
    let (head, tail) = text.split_at(cut);
    let steps: [(&fancy_regex::Regex, &str); 6] = [
        (&p::SI_GU_SPACE, "${1} ${2}"),
        (&p::SIGUNGU_DONG_SPACE, "${1} ${2}"),
        (&p::DONG_BUILDING_SPACE, "${1}${2} "),
        (&p::DONG_NUMBER_SPACE, "${1} ${2}"),
        (&p::ORDINAL_DONG_SPACE, "${1} "),
        (&p::BEONGIL_SPACE, "${1} ${2}"),
    ];
    let mut head = head.to_owned();
    for (re, template) in steps {
        head = sub(re, &head, template)?;
    }
    Ok(head + tail)
}

/// `preprocess_raw_address`.
///
/// ```
/// use acn_normalize::preprocess::preprocess_raw_address;
/// assert_eq!(
///     preprocess_raw_address("12345 서울틀벽시 샘플구 테스트동 123-4 외 2필지").unwrap(),
///     "서울특별시 샘플구 테스트동 123-4"
/// );
/// ```
pub fn preprocess_raw_address(raw: &str) -> Res<String> {
    let text = to_addr_str(raw);
    if text.is_empty() {
        return Ok(String::new());
    }
    let text: String = text
        .replace('\t', " ")
        .chars()
        .map(|c| if (c as u32) < 0x20 { ' ' } else { c })
        .collect();
    let text = sub(&p::ZIPCODE_RE, &text, "")?;
    let text = apply_typo_replacements(py_strip(&text));
    let text = drop_repeated_address(text)?;
    let text = commas_to_spaces(&text);
    let text = strip_legal_description(&text)?;
    let text = fold_annotation_parens(&text)?;
    let text = strip_et_al(&text)?;
    let text = repair_units(&text)?;
    let text = repair_spacing_head(&text)?;
    let text = sub_if(
        &p::DEV_DISTRICT_PREFIX_RE,
        &text,
        "",
        &["블록", "블럭", "로트", "공구"],
    )?;
    let text = sub_if(
        &p::DEV_DISTRICT_TOKEN_RE,
        &text,
        "",
        &["지구", "구역", "블록", "블럭", "로트", "공구"],
    )?;
    let text = sub(&p::NUMBER_HANGUL_SPACE, &text, "${1} ${2}")?;
    normalize_unit_dong(&text)
}
