//! Thin helpers that give `fancy_regex` the Python `re` call shapes the port needs.
//!
//! Python's `re` is a backtracking engine with lookaround and backreferences; the
//! default Rust `regex` crate has neither, so every pattern here is a
//! [`fancy_regex::Regex`]. Runtime errors (backtrack limit) are returned, never
//! panicked, so a pathological input cannot abort a batch.

use fancy_regex::{Captures, Regex, RegexBuilder};

/// Result alias for regex runtime errors.
pub type Res<T> = Result<T, fancy_regex::Error>;

/// Backtracking step budget. Python has no limit; this is set far above anything a
/// real address needs (the slowest measured legacy case, 4,200 chars, stays below it)
/// so outputs match, while still bounding a hostile input.
pub const BACKTRACK_LIMIT: usize = 200_000_000;

/// Compile a pattern that is a compile-time constant of this crate.
///
/// # Panics
/// Panics only if a built-in pattern is invalid, which the unit tests rule out.
pub fn compile(pattern: &str) -> Regex {
    RegexBuilder::new(pattern)
        .backtrack_limit(BACKTRACK_LIMIT)
        .build()
        .unwrap_or_else(|e| panic!("invalid built-in pattern {pattern:?}: {e}"))
}

/// `re.sub(pattern, repl, text)` with a `$`-style template (`${1}`, `${name}`).
pub fn sub(re: &Regex, text: &str, template: &str) -> Res<String> {
    Ok(re.try_replacen(text, 0, template)?.into_owned())
}

/// `re.sub(pattern, function, text)` where the function itself may fail.
pub fn sub_with<F>(re: &Regex, text: &str, mut f: F) -> Res<String>
where
    F: FnMut(&Captures<'_, str>) -> Res<String>,
{
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for caps in re.captures_iter(text) {
        let caps = caps?;
        let Some(whole) = caps.get(0) else { continue };
        out.push_str(&text[last..whole.start()]);
        out.push_str(&f(&caps)?);
        last = whole.end();
    }
    out.push_str(&text[last..]);
    Ok(out)
}

/// Python `str.isspace()` for one char: Unicode `White_Space` plus `\x1c`..`\x1f`,
/// which Python also treats as whitespace but Rust's `char::is_whitespace` does not.
pub fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

/// Python `str.strip()` (no argument).
pub fn py_strip(text: &str) -> &str {
    text.trim_matches(py_isspace)
}

/// `re.sub(r"\s+", " ", text).strip()` — also equal to `" ".join(text.split())`.
///
/// ```
/// assert_eq!(acn_normalize::rx::normalize_spaces("  a \t b\u{3000}c "), "a b c");
/// ```
pub fn normalize_spaces(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for word in text.split(py_isspace).filter(|w| !w.is_empty()) {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
    }
    out
}

/// Python `str.split()` (no argument).
pub fn py_split(text: &str) -> impl Iterator<Item = &str> {
    text.split(py_isspace).filter(|w| !w.is_empty())
}

/// Byte index of the `n`-th char (Python `text[:n]` boundary), or `text.len()`.
pub fn char_boundary(text: &str, n: usize) -> usize {
    text.char_indices().nth(n).map_or(text.len(), |(i, _)| i)
}

/// Literal prefilter: `true` if `text` contains any of `needles`.
///
/// Every guard in this crate names substrings that a match *must* contain, so
/// skipping the regex when none is present cannot change the output.
pub fn has_any(text: &str, needles: &[&str]) -> bool {
    needles.iter().any(|n| text.contains(n))
}

/// [`sub`] guarded by [`has_any`].
pub fn sub_if(re: &Regex, text: &str, template: &str, needles: &[&str]) -> Res<String> {
    if has_any(text, needles) {
        sub(re, text, template)
    } else {
        Ok(text.to_owned())
    }
}
