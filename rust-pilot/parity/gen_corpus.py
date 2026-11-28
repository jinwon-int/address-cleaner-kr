#!/usr/bin/env python3
"""Build a deterministic, anonymized address corpus for the Rust parity pilot.

Seeds come only from repository test data (tests/fixtures + string literals passed
to normalize_for_search in tests). No real customer address is used. Each seed
value drives a `random.Random(seed)` that applies 0-4 noise mutations modelled on
the cleaning rules in address_cleaner/normalizer.py.

Usage: gen_corpus.py --seed 1 --size 2000 --out corpus-1.json
"""

import argparse
import ast
import json
import random
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TESTS = ROOT / "tests"


def seed_addresses() -> list[str]:
    seeds: list[str] = []
    fixture = json.loads(
        (TESTS / "fixtures" / "anonymized_addresses.json").read_text(encoding="utf-8")
    )
    seeds += [item["raw"] for item in fixture]
    for path in sorted(TESTS.glob("test_*.py")):
        tree = ast.parse(path.read_text(encoding="utf-8"))
        for node in ast.walk(tree):
            if isinstance(node, ast.Constant) and isinstance(node.value, str):
                value = node.value.strip()
                # keep address-looking literals only (Hangul + a digit, sane length)
                if (
                    4 <= len(value) <= 120
                    and any("가" <= c <= "힣" for c in value)
                    and any(c.isdigit() for c in value)
                ):
                    seeds.append(node.value)
    # stable de-dup
    return list(dict.fromkeys(seeds))


UNITS = [
    "101동 202호",
    "제101동 제202호",
    "비동 402호",
    "제비동동402호",
    "동 401호",
    "에이동 3호",
    "907호 동907호",
    "604호 1동 604호",
]
BUILDINGS = [
    "샘플빌라",
    "테스트아파트",
    "샘플펠리스",
    "예시오피스텔",
    "샘플아이빌",
    "테스트타운",
]
FLOORS = [" 제3층", " 지하1층", " 제1(상층하층)층", " 반지하", " 4층동"]
NOISE = [
    " 외 2필지",
    " 외 3세대",
    " 3필지",
    " 194.49㎡ 중 도면표시 ㄱ,ㄴ 제12호",
    " (도로명: 샘플로 1)",
    " OR 1=1",
    " [비고]",
]


def mutate(rng: random.Random, text: str) -> str:
    ops = rng.randint(0, 4)
    for _ in range(ops):
        op = rng.randrange(16)
        if op == 0:
            text = f"{rng.randint(10000, 99999)} {text}"
        elif op == 1:
            text = f"{text} {text}"  # whole address repeated
        elif op == 2:
            text += rng.choice(FLOORS)
        elif op == 3:
            text += rng.choice(NOISE)
        elif op == 4:
            text += " " + rng.choice(UNITS)
        elif op == 5:
            text += f" ({rng.choice(['테스트동', '샘플동', '예시동2가'])}, {rng.choice(BUILDINGS)})"
        elif op == 6:
            text = text.replace(" ", "", 1)  # glued admin tokens
        elif op == 7:
            text = text.replace("-", "의", 1)
        elif op == 8:
            text = text.replace(" ", "  ", rng.randint(1, 3))
        elif op == 9:
            text = text.replace(" ", ", ", 1)
        elif op == 10:
            text = text.replace("호", "호호", 1)
        elif op == 11:
            text = text.replace("특별시", "틀벽시", 1).replace("광역시", "광여깃", 1)
        elif op == 12:
            text = "\t" + text
        elif op == 13:
            text += f" {rng.choice(BUILDINGS)}{rng.randint(1, 999)}호"
        elif op == 14:
            words = text.split()
            if len(words) > 2:
                i = rng.randrange(1, len(words))
                words.insert(
                    i, rng.choice(["2블록", "3로트", "도시개발구역", "택지개발지구"])
                )
                text = " ".join(words)
        else:
            text = text.replace("번", "번지", 1)
    return text


def build(seed: int, size: int) -> list[str]:
    rng = random.Random(seed)
    base = seed_addresses()
    out = list(base) if seed == 0 else []
    while len(out) < size:
        out.append(mutate(rng, rng.choice(base)))
    # a few degenerate inputs
    out += ["", "   ", "주소없음", "미상", "abc", "1234"]
    return out[: size + 6]


def main() -> None:
    p = argparse.ArgumentParser()
    p.add_argument("--seed", type=int, required=True)
    p.add_argument("--size", type=int, default=2000)
    p.add_argument("--out", required=True)
    args = p.parse_args()
    Path(args.out).write_text(
        json.dumps(build(args.seed, args.size), ensure_ascii=False), encoding="utf-8"
    )


if __name__ == "__main__":
    main()
