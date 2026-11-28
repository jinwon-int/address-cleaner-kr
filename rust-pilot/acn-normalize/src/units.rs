//! Building dong/ho (동·호) notation clean-up: `_canonical_unit_key`,
//! `_dedupe_unit_tokens`, `normalize_unit_dong`.

use std::collections::HashSet;

use crate::patterns::{
    DIGIT_START, DIGITS_FULL, DONG_BEFORE_HO, DUP_DONG, EMPTY_PAREN, HO_DONG_HO, NUMBERED_FULL,
    ORPHAN_UNIT_DONG_RE, PAIR_REPEAT, REPEAT_HO, UNIT_TOKEN_RE,
};
use crate::rx::{Res, normalize_spaces, py_isspace, sub, sub_with};
use crate::tables::{BUILDING_DONG_MARKERS, UNIT_LETTER_NAMES};

/// Python `str.isdigit()` for the characters these tokens can hold (Unicode `\d`).
fn py_str_isdigit(text: &str) -> Res<bool> {
    DIGITS_FULL.is_match(text)
}

/// Comparison key for a standalone 동/호 token; the first spelling is what gets kept.
///
/// ```
/// use acn_normalize::units::canonical_unit_key;
/// assert_eq!(canonical_unit_key("제101동").unwrap(), canonical_unit_key("101동").unwrap());
/// assert_eq!(canonical_unit_key("비동").unwrap(), "B동");
/// assert_ne!(canonical_unit_key("제기동").unwrap(), canonical_unit_key("기동").unwrap());
/// ```
pub fn canonical_unit_key(token: &str) -> Res<String> {
    let compact: String = token.chars().filter(|c| !py_isspace(*c)).collect();
    let mut chars = compact.chars();
    let Some(suffix) = chars.next_back() else {
        return Ok(String::new());
    };
    let mut body = chars.as_str().to_owned();

    if let Some(remainder) = body.strip_prefix('제') {
        let keep_remainder = suffix == '호'
            || (!remainder.is_empty()
                && (DIGIT_START.is_match(remainder)?
                    || ["A", "B", "C", "D"].contains(&remainder.to_uppercase().as_str())
                    || BUILDING_DONG_MARKERS.contains(&remainder)));
        if keep_remainder {
            body = remainder.to_owned();
        }
    }

    for (korean, latin) in UNIT_LETTER_NAMES {
        let rest = body.strip_prefix(korean);
        if body == korean || rest.is_some_and(|r| py_str_isdigit(r).unwrap_or(false)) {
            body = format!("{latin}{}", &body[korean.len()..]);
            break;
        }
    }

    body = body.to_uppercase();
    if let Some(caps) = NUMBERED_FULL.captures(&body)? {
        let letters = caps.get(1).map_or("", |m| m.as_str());
        let digits = caps.get(2).map_or("", |m| m.as_str());
        // Python int() drops leading zeros. Non-ASCII digits are kept verbatim
        // (documented divergence: std has no Unicode digit-value table).
        let number = if digits.is_ascii() {
            let trimmed = digits.trim_start_matches('0');
            if trimmed.is_empty() { "0" } else { trimmed }.to_owned()
        } else {
            digits.to_owned()
        };
        body = format!("{letters}{number}");
    }
    body.push(suffix);
    Ok(body)
}

/// Keep only the first canonically equal standalone 동/호 token.
fn dedupe_unit_tokens(text: &str) -> Res<String> {
    let mut seen: HashSet<String> = HashSet::new();
    let deduped = sub_with(&UNIT_TOKEN_RE, text, |caps| {
        let token = caps.get(0).map_or("", |m| m.as_str());
        let key = canonical_unit_key(token)?;
        if seen.contains(&key) {
            Ok(" ".to_owned())
        } else {
            seen.insert(key);
            Ok(token.to_owned())
        }
    })?;
    let deduped = sub(&EMPTY_PAREN, &deduped, " ")?;
    Ok(normalize_spaces(&deduped))
}

/// `normalize_unit_dong`: drop a bare `동` before a numbered 호 and collapse
/// repeated 동·호 phrases, keeping identified dongs (`101동`, `A동`).
///
/// ```
/// use acn_normalize::units::normalize_unit_dong;
/// assert_eq!(normalize_unit_dong("샘플빌라 동 401호").unwrap(), "샘플빌라 401호");
/// assert_eq!(normalize_unit_dong("404호 404호").unwrap(), "404호");
/// ```
pub fn normalize_unit_dong(text: &str) -> Res<String> {
    if !text.contains('호') {
        // DUP_DONG / DONG_BEFORE_HO / ORPHAN_UNIT_DONG all need a following 호.
        return dedupe_unit_tokens(&normalize_spaces(text));
    }
    let value = sub(&DUP_DONG, text, "${1} ")?;
    let value = sub(&DONG_BEFORE_HO, &value, "동 ")?;
    let value = sub(&ORPHAN_UNIT_DONG_RE, &value, "")?;
    let mut value = normalize_spaces(&value);
    // All three patterns repeat a token ending in 호, so they need at least two 호.
    if value.matches('호').nth(1).is_some() {
        value = sub(&REPEAT_HO, &value, "${1}")?;
        value = sub(&PAIR_REPEAT, &value, "${pair}${mid}")?;
        value = sub(&HO_DONG_HO, &value, "${2} ${1}")?;
    }
    dedupe_unit_tokens(&value)
}
