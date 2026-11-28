//! `acn-normalize CORPUS.json [--repeat N]` — JSON array of strings in, JSONL out.
//!
//! Line format matches `rust-pilot/parity/py_ref.py` byte for byte:
//! `{"original":..,"query":..,"kind":..,"status":..,"detail":..,"base":..,"epost":..}`.
#![forbid(unsafe_code)]

use std::io::{BufWriter, Write};
use std::process::ExitCode;
use std::time::Instant;

use acn_normalize::{base_for_search, compact_for_epost, normalize_for_search};
use serde::Serialize;

#[derive(Serialize)]
struct Line<'a> {
    original: &'a str,
    query: &'a str,
    kind: &'a str,
    status: &'a str,
    detail: &'a str,
    base: &'a str,
    epost: &'a str,
}

fn record(raw: &str) -> Result<String, String> {
    let err = |e: fancy_regex::Error| format!("regex runtime error on {raw:?}: {e}");
    let r = normalize_for_search(raw).map_err(err)?;
    let (base, epost) = if r.query.is_empty() {
        (String::new(), String::new())
    } else {
        (
            base_for_search(&r.query, r.kind).map_err(err)?,
            compact_for_epost(&r.query, r.kind).map_err(err)?,
        )
    };
    let line = Line {
        original: &r.original,
        query: &r.query,
        kind: r.kind,
        status: r.status,
        detail: &r.detail,
        base: &base,
        epost: &epost,
    };
    serde_json::to_string(&line).map_err(|e| e.to_string())
}

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let path = args
        .next()
        .ok_or("usage: acn-normalize CORPUS.json [--repeat N]")?;
    let repeat: usize = match (args.next().as_deref(), args.next()) {
        (Some("--repeat"), Some(n)) => n.parse().map_err(|_| "bad --repeat")?,
        (None, _) => 1,
        _ => return Err("usage: acn-normalize CORPUS.json [--repeat N]".into()),
    };
    let data = std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
    let items: Vec<String> = serde_json::from_str(&data).map_err(|e| format!("{path}: {e}"))?;
    let t0 = Instant::now();
    for _ in 1..repeat {
        for raw in &items {
            record(raw)?;
        }
    }
    let stdout = std::io::stdout();
    let mut out = BufWriter::new(stdout.lock());
    for raw in &items {
        writeln!(out, "{}", record(raw)?).map_err(|e| e.to_string())?;
    }
    out.flush().map_err(|e| e.to_string())?;
    eprintln!("elapsed_ms={:.1}", t0.elapsed().as_secs_f64() * 1000.0);
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("acn-normalize: {e}");
            ExitCode::FAILURE
        }
    }
}
