//! Safe Rust port of `address_cleaner/normalizer.py` (pilot, issue-free side branch).
//!
//! The port mirrors the Python module function by function so its output can be
//! compared byte for byte against the Python reference (`rust-pilot/parity`).
//!
//! ```
//! let r = acn_normalize::normalize_for_search("서울틀벽시 샘플구 테스트동 123-4 제101동 제202호").unwrap();
//! assert_eq!(r.query, "서울특별시 샘플구 테스트동 123-4 제101동 제202호");
//! assert_eq!(r.kind, "lot");
//! assert!(r.searchable());
//! ```
#![forbid(unsafe_code)]

pub mod patterns;
pub mod preprocess;
pub mod rx;
pub mod tables;
pub mod units;

use serde::Serialize;

use crate::patterns as p;
use crate::preprocess::{preprocess_raw_address, to_addr_str};
use crate::rx::{Res, normalize_spaces, py_split, sub};
use crate::tables::COMMON_INVALID_MARKERS;

/// `NormalizedAddress`: one cleaned address and how it should be searched.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NormalizedAddress {
    /// Input after `to_addr_str`.
    pub original: String,
    /// Search query (`""` unless `status == "ok"`).
    pub query: String,
    /// `road`, `lot`, `building`, `invalid`, or `empty`.
    pub kind: &'static str,
    /// `ok`, `empty`, `invalid_marker`, `malformed`, or `unrecognized`.
    pub status: &'static str,
    /// Detail part (building/동/호) or the cleaned text for diagnostics.
    pub detail: String,
}

impl NormalizedAddress {
    /// Python `searchable` property.
    pub fn searchable(&self) -> bool {
        self.status == "ok" && !self.query.is_empty()
    }

    fn new(
        original: &str,
        query: String,
        kind: &'static str,
        status: &'static str,
        detail: String,
    ) -> Self {
        Self {
            original: original.to_owned(),
            query,
            kind,
            status,
            detail,
        }
    }
}

/// `strip_api_unsafe_tokens`: remove SQL-looking characters/words the API rejects.
fn strip_api_unsafe_tokens(text: &str) -> Res<String> {
    let text = sub(&p::SQL_FILTER_RE, text, " ")?;
    let text = if text.is_ascii() || text.bytes().any(|b| b.is_ascii_alphabetic()) {
        sub(&p::SQL_WORD_RE, &text, " ")?
    } else {
        text
    };
    Ok(normalize_spaces(&text))
}

/// `strip_floor_detail`: remove floor-only detail, keep building/동/호.
fn strip_floor_detail(text: &str) -> Res<String> {
    Ok(normalize_spaces(&rx::sub_if(
        &p::FLOOR_DETAIL_RE,
        text,
        " ",
        &["층", "반지하"],
    )?))
}

fn clean(raw: &str) -> Res<String> {
    strip_floor_detail(&strip_api_unsafe_tokens(&preprocess_raw_address(raw)?)?)
}

fn cut_detail(text: &str) -> Res<String> {
    let text = normalize_spaces(&sub(&p::PAREN_CONTENT_RE, text, " ")?);
    let text = match p::DETAIL_START_RE.find(&text)? {
        Some(m) => text[..m.start()].to_owned(),
        None => text,
    };
    Ok(normalize_spaces(&text))
}

/// `_building_parts`: (admin prefix, building name, 동/호 tokens) for lot-less input.
fn building_parts(cleaned: &str) -> Res<Option<(String, String, Vec<String>)>> {
    let Some(caps) = p::BUILDING_PREFIX_RE.captures(cleaned)? else {
        return Ok(None);
    };
    let (Some(prefix), Some(whole)) = (caps.name("prefix"), caps.get(0)) else {
        return Ok(None);
    };
    let mut names: Vec<&str> = Vec::new();
    let mut units: Vec<String> = Vec::new();
    for token in py_split(&cleaned[whole.end()..]) {
        if p::BUILDING_UNIT_TOKEN_RE.is_match(token)? {
            units.push(token.to_owned());
        } else if !p::BUILDING_NAME_TOKEN_RE.is_match(token)? || !p::HANGUL_RE.is_match(token)? {
            continue;
        } else if units.is_empty() || names.is_empty() {
            names.push(token);
        }
    }
    if names.is_empty() || units.is_empty() {
        return Ok(None);
    }
    Ok(Some((prefix.as_str().to_owned(), names.join(" "), units)))
}

fn looks_malformed(text: &str) -> Res<bool> {
    Ok(text.chars().count() < 5
        || !p::HANGUL_RE.is_match(text)?
        || !p::ADDRESS_TOKEN_RE.is_match(text)?
        || !p::ADDRESS_NUMBER_RE.is_match(text)?)
}

/// `normalize_for_search`.
///
/// # Errors
/// Only a regex backtrack-limit overrun (far beyond real addresses) returns `Err`.
pub fn normalize_for_search(raw: &str) -> Res<NormalizedAddress> {
    let original = to_addr_str(raw);
    let cleaned = clean(&original)?;
    if cleaned.is_empty() {
        return Ok(NormalizedAddress::new(
            &original,
            String::new(),
            "empty",
            "empty",
            String::new(),
        ));
    }
    if COMMON_INVALID_MARKERS.contains(&cleaned.as_str()) {
        return Ok(NormalizedAddress::new(
            &original,
            String::new(),
            "invalid",
            "invalid_marker",
            String::new(),
        ));
    }
    if looks_malformed(&cleaned)? {
        return Ok(NormalizedAddress::new(
            &original,
            String::new(),
            "invalid",
            "malformed",
            cleaned,
        ));
    }
    for (re, kind) in [(&*p::ROAD_QUERY_RE, "road"), (&*p::LOT_QUERY_RE, "lot")] {
        if let Some(m) = re.find(&cleaned)? {
            let detail = py_strip_owned(&cleaned[m.end()..]);
            return Ok(NormalizedAddress::new(
                &original,
                cleaned.clone(),
                kind,
                "ok",
                detail,
            ));
        }
    }
    if let Some((prefix, name, units)) = building_parts(&cleaned)? {
        let mut parts = vec![prefix, name];
        parts.extend(units.iter().cloned());
        let query = normalize_spaces(&parts.join(" "));
        return Ok(NormalizedAddress::new(
            &original,
            query,
            "building",
            "ok",
            units.join(" "),
        ));
    }
    let fallback = normalize_spaces(&cut_detail(&cleaned)?);
    Ok(NormalizedAddress::new(
        &original,
        String::new(),
        "invalid",
        "unrecognized",
        fallback,
    ))
}

fn py_strip_owned(text: &str) -> String {
    rx::py_strip(text).to_owned()
}

/// `base_for_search`: address skeleton without building/동/호 detail.
pub fn base_for_search(query: &str, kind: &str) -> Res<String> {
    if kind == "building" {
        return Ok(
            building_parts(query)?.map_or(String::new(), |(prefix, name, _)| {
                normalize_spaces(&format!("{prefix} {name}"))
            }),
        );
    }
    let re = if kind == "road" {
        &*p::ROAD_QUERY_RE
    } else {
        &*p::LOT_QUERY_RE
    };
    Ok(re
        .find(query)?
        .map_or(String::new(), |m| normalize_spaces(m.as_str())))
}

/// `compact_for_epost`: short Korea Post query form.
pub fn compact_for_epost(query: &str, kind: &str) -> Res<String> {
    let cleaned = clean(query)?;
    if cleaned.is_empty() {
        return Ok(String::new());
    }
    let re = match kind {
        "road" => &*p::ROAD_QUERY_RE,
        "lot" => &*p::LOT_QUERY_RE,
        _ => return Ok(String::new()),
    };
    let Some(caps) = re.captures(&cleaned)? else {
        return Ok(String::new());
    };
    let prefix = normalize_spaces(caps.name("prefix").map_or("", |m| m.as_str()));
    let area = prefix.rsplit(' ').next().unwrap_or("");
    let num = caps.name("num").map_or("", |m| m.as_str());
    let num = if kind == "lot" {
        num.chars().filter(|c| !rx::py_isspace(*c)).collect()
    } else {
        num.to_owned()
    };
    Ok(normalize_spaces(&format!("{area} {num}")))
}
