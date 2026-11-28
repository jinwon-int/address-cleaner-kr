#!/usr/bin/env python3
"""Python reference runner: corpus JSON array -> JSONL of normalizer outputs.

Output fields per line: original, query, kind, status, detail, base, epost.
The Rust binary `acn-normalize` must print byte-identical lines.

Usage: py_ref.py corpus.json [--repeat N] > out.jsonl
"""

import argparse
import json
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from address_cleaner.normalizer import (
    base_for_search,
    compact_for_epost,
    normalize_for_search,
)  # noqa: E402


def record(raw: str) -> dict:
    r = normalize_for_search(raw)
    return {
        "original": r.original,
        "query": r.query,
        "kind": r.kind,
        "status": r.status,
        "detail": r.detail,
        "base": base_for_search(r.query, r.kind) if r.query else "",
        "epost": compact_for_epost(r.query, r.kind) if r.query else "",
    }


def main() -> None:
    p = argparse.ArgumentParser()
    p.add_argument("corpus")
    p.add_argument(
        "--repeat",
        type=int,
        default=1,
        help="timing only: run the corpus N times, print once",
    )
    args = p.parse_args()
    items = json.loads(Path(args.corpus).read_text(encoding="utf-8"))
    t0 = time.perf_counter()
    for _ in range(args.repeat - 1):
        for raw in items:
            record(raw)
    out = sys.stdout
    for raw in items:
        out.write(
            json.dumps(record(raw), ensure_ascii=False, separators=(",", ":")) + "\n"
        )
    print(f"elapsed_ms={(time.perf_counter() - t0) * 1000:.1f}", file=sys.stderr)


if __name__ == "__main__":
    main()
