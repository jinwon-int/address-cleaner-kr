#!/usr/bin/env bash
# Rebuild corpora, Python golden outputs and the Rust binary, then compare byte for byte.
# Usage: rust-pilot/parity/run_parity.sh [PYTHON]   (PYTHON must have the package deps, e.g. a venv)
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"; PILOT="$(dirname "$HERE")"; WORK="$PILOT/work"
PY="${1:-python3}"
mkdir -p "$WORK"
(cd "$PILOT/acn-normalize" && cargo build --release -q)
BIN="$PILOT/acn-normalize/target/release/acn-normalize"
ok=0
for s in 0 1 2 3 4 5 6 7 8 9; do
  "$PY" "$HERE/gen_corpus.py" --seed "$s" --size 2000 --out "$WORK/corpus-$s.json"
  "$PY" "$HERE/py_ref.py" "$WORK/corpus-$s.json" >"$WORK/py-$s.jsonl" 2>/dev/null
  "$BIN" "$WORK/corpus-$s.json" >"$WORK/rs-$s.jsonl" 2>/dev/null
  if cmp -s "$WORK/py-$s.jsonl" "$WORK/rs-$s.jsonl"; then ok=$((ok + 1)); else echo "seed $s: DIFF"; fi
done
echo "parity: $ok/10 seeds byte-identical ($(cat "$WORK"/py-*.jsonl | wc -l) lines)"
[ "$ok" -eq 10 ]
