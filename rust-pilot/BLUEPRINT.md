# Rust 시범 이전 설계 — `address_cleaner/normalizer.py`

이 문서는 Google `migrate-to-rust` 스킬(google/skills `10c799e`, v1.0.0)의 1단계 설계
문서 6절 형식을 따른다. **시범이다. 원본 Python은 바꾸지 않고, 패키지가 Rust를 쓰지도
않는다.** 산출물은 비교 보고서(`REPORT.md`)까지다.

## 1. 원본 조사·집계·잠재 문제

- 범위: `normalizer.py`(542줄), 의존 `typo.py`(오타 치환표 12개), `regions.py`(시/도 20개).
  telemetry `scan-codebase --phase before`: 3파일, 코드 550 LOC, 주석 11.3%, 최대 파일
  473 LOC, 최대 중첩 5, 평균 함수 20 LOC, 메모리 위험 0.
- 성질: 순수 함수다. 입력 문자열 → `NormalizedAddress(original, query, kind, status, detail)`.
  난수·시간·I/O가 없어 seed 별 정답 비교가 그대로 성립한다(허용 오차 0, 바이트 일치).
- 발견(telemetry `log-opportunity`):
  1. 동·호 반복 정리 정규식(`:226-230`)이 입력 길이에 대해 제곱 수준으로 느려진다
     (2,000자 87.5ms, 4,200자 384ms 실측). 실제 주소는 200자 미만이라 현재 영향 없음.
  2. 시/도 반복 감지가 주소마다 정규식 20개를 따로 돈다(`:14-16`, `:282-286`).
  3. lookaround 25곳 이상과 역참조(`\1`, `(?P=pair)`) 때문에 Rust 기본 `regex`
     크레이트로는 같은 동작을 낼 수 없다.
  4. `text[:80]`(`:343`)은 code point 기준이다. Rust에서 바이트로 자르면 한글
     중간에서 끊겨 panic이 난다.

## 2. 목표 구조

크레이트 `acn-normalize`(`#![forbid(unsafe_code)]`, 파일당 400 LOC 이하 목표).

| 원본(Python) | Rust 모듈·심볼 | 변환 |
|---|---|---|
| `regions.py::ALL_SIDO_NAMES` | `src/tables.rs::ALL_SIDO_NAMES` | 상수 배열 |
| `typo.py::BASE_TYPO_REPLACEMENTS`, `apply_typo_replacements` | `src/tables.rs` | 상수 배열 + `str::replace` 루프. `--typo-rules` 추가 규칙은 범위 밖 |
| `normalizer.py` 상단 정규식 상수 | `src/patterns.rs` | `LazyLock<fancy_regex::Regex>` |
| `_canonical_unit_key`, `_dedupe_unit_tokens`, `normalize_unit_dong` | `src/units.rs` | 클로저 치환 → 수동 치환 루프 |
| `preprocess_raw_address` 및 보조 함수 | `src/preprocess.rs` | 같은 순서의 단계 함수 |
| `normalize_for_search`, `base_for_search`, `compact_for_epost`, `_building_parts`, `_looks_malformed` | `src/lib.rs` | `NormalizedAddress` 구조체 + `Kind`/`Status` 문자열 |
| (없음) | `src/main.rs` | JSON 배열 → JSONL CLI (비교·벤치용) |

## 3. 호출 방식 비교

```python
r = normalize_for_search("서울틀벽시 샘플구 테스트동 123-4 제101동 제202호")
r.query, r.kind  # ('서울특별시 샘플구 테스트동 123-4 제101동 제202호', 'lot')
```

```rust
let r = acn_normalize::normalize_for_search("서울틀벽시 샘플구 테스트동 123-4 제101동 제202호");
assert_eq!((r.query.as_str(), r.kind), ("서울특별시 샘플구 테스트동 123-4 제101동 제202호", "lot"));
```

## 4. 시험·비교 전략

- 정답: `parity/gen_corpus.py`가 seed 0~9로 2,006건씩(총 20,060건) 만든다. 출처는
  저장소 테스트 데이터뿐이다(실제 고객 주소 없음). `parity/py_ref.py`가 Python 출력을
  JSONL로 남기고, Rust CLI 출력과 **바이트 단위로** 비교한다(허용 오차 0).
- Rust 테스트: 기존 `tests/test_normalizer.py`의 대표 사례를 단위 테스트로 옮기고,
  `proptest`로 「panic 없음·멱등성 없는 입력에서도 결과 필드 불변식」을 본다.
- 정규식 의미 차이(Unicode `\d`/`\s`/`\b`, `$`의 끝 개행 처리)는 비교에서 드러나면 원인을
  기록한다.

## 5. 성능 측정 계획

| 단계 | 내용 |
|---|---|
| `legacy_baseline` | CPython 3.13.5, 20,060건 1패스 4,470ms, 최대 RSS 41.4MB |
| `safe_rust` | `cargo build --release`(기본 설정) |
| `soa_simd` | **해당 없음** — 문자열 정규식 처리라 SoA/SIMD 구조가 의미 없다 |
| `pgo_lto` | 이 노드에 `llvm-profdata`가 없어 스킬 문서의 대체안 `lto="fat"` + `-Ctarget-cpu=native` |

## 6. 실행 순서·열린 질문

1. 크레이트 골격 → 정규식 상수 → 단계 함수 → CLI.
2. 단위 테스트·clippy(최대 5회 자가 수정).
3. seed 10개 비교(최대 5회).
4. 성능 측정 → `REPORT.md`·infographic.

열린 질문(오너 판단): 결과가 좋아도 Python과 Rust를 함께 유지할지, PyO3로 Python에서
부를지, 실행 파일 하나로 배포할지. 이 시범은 판단 자료만 만든다.
