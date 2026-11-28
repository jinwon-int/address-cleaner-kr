# Rust 시범 이전 비교 보고서 — `normalizer.py` → `acn-normalize`

2026-11-28 KST, yukson. Google `migrate-to-rust` 스킬(google/skills `10c799e`, v1.0.0)
절차를 따랐다. 스킬은 하네스에 설치하지 않았고, 동봉 `scripts/telemetry.py`는 미리 읽어
표준 라이브러리만 쓰고 외부 전송·명령 실행이 없음을 확인한 뒤 격리 경로에서 실행했다.

**범위: `address_cleaner/normalizer.py`(+ `typo.py` 기본 치환표, `regions.py` 시/도
이름)만. 원본 Python 코드와 패키지는 바꾸지 않았다.** 설계는 [BLUEPRINT.md](BLUEPRINT.md),
측정 원장은 `migration_telemetry.json`, 그림 보고서는 `migration_infographic.html`.

## 결론

- **출력 동일:** 20,060건(seed 10개 × 2,006건) 전부 바이트 단위로 같다. 허용 오차 0.
- **속도:** CPython 3.13 대비 **2.68배**(1패스 4,470ms → 1,668ms). 메모리 **41.4MB → 11.6MB**.
- **단, 이득의 상당 부분은 언어가 아니라 알고리즘이다.** 단순 이식은 오히려 **18% 느렸다**.
  빨라진 것은 「그 글자가 없으면 패턴이 맞을 수 없다」는 선필터 덕분이다.
  같은 선필터 4종만 Python에 넣어도 **1.43배** 빨라진다. 그 상태와 비교하면 Rust는 약 **1.87배**다.
- **실사용 영향은 작다.** 주소 1건 정제는 Python에서도 약 0.22ms다. 실제 시간은 juso.go.kr·
  우체국 API 대기가 차지한다(API 대기 시간은 이번에 재지 않았다).

## 성능 (20,060건 1패스, 3회 × 3패스 중간값, AMD EPYC-Genoa, 육손)

| 단계 | 내용 | 시간 | 배수 | 최대 RSS |
|---|---|---:|---:|---:|
| legacy_baseline | CPython 3.13.5 `re` | 4,470ms | 1.00× | 41.4MB |
| safe_rust | fancy-regex, 패턴 원문 그대로 | 5,272ms | **0.85×** | 11.6MB |
| (soa_simd 자리) | 리터럴 선필터 — SoA/SIMD는 정규식 문자열 처리에 해당 없음 | 1,802ms | 2.48× | 11.6MB |
| pgo_lto | fat LTO + `codegen-units=1` + `-Ctarget-cpu=native` (`llvm-profdata` 없음 → PGO 없이 대체안) | 1,668ms | **2.68×** | 11.6MB |
| 참고 | CPython + 같은 선필터 4종(시/도 반복·호 반복·층·개발지구) | 3,116ms | 1.43× | — |

- 단순 이식이 느린 이유: lookaround가 있는 패턴은 fancy-regex가 자체 역추적 VM으로 돌리고,
  리터럴 선필터가 없다. 패턴별 실측에서 시/도 반복 감지 20개(22%)와 호 반복 패턴 3개가 가장 컸다.
- 실행 파일 크기: `release` 3.6MB, `release-lto` 2.6MB(정적 링크, Python 불필요).

## 검증

| 항목 | 결과 |
|---|---|
| A/B 비교 | seed 0~9, 10/10 바이트 일치. 출력 전체 sha256 앞자리 `5fcf87712cac7b36` 동일. 단순·선필터·LTO 빌드 모두 |
| 테스트 | 통합 14(기존 Python 테스트 사례 이식 + proptest 2종 × 2,000건) · doc 6, 전부 통과 |
| clippy | 경고 0 (`cargo clippy --all-targets`) |
| 안전성 | `#![forbid(unsafe_code)]`, unsafe 0 |
| 브랜치 커버리지 | **측정 안 함** — 이 노드에 cargo-llvm-cov·tarpaulin 없음 |
| 자가 수정 | 3회. 실패는 제 doc 예제 기대값(다른 모듈 fixture 값을 잘못 가져옴)과 clippy 1건 |

## 원본에서 발견한 것 (telemetry `log-opportunity`)

1. 동·호 반복 정리 정규식(`normalizer.py:226-230`)이 입력 길이의 제곱 수준으로 느려진다.
   2,000자 87.5ms, 4,200자 384ms(실측). 실제 주소는 200자 미만이라 지금은 영향 없음.
2. 시/도 반복 감지가 주소마다 정규식 20개를 따로 돈다(`:14-16`, `:282-286`).
   **Python에서도 선필터 한 줄로 줄일 수 있다**(위 참고 행).
3. lookaround 25곳 이상과 역참조 때문에 Rust 기본 `regex`로는 같은 동작을 낼 수 없다.
4. `text[:80]`(`:343`)은 code point 기준이다. Rust에서 바이트로 자르면 한글 중간에서 panic이 난다.
   이식본은 글자 기준으로 자르고 테스트(`eighty_char_split_is_char_based`)로 고정했다.

## 알려진 차이·한계

- `--typo-rules` 추가 오타 규칙은 범위 밖(기본 12개만).
- Python `int()`는 ASCII가 아닌 숫자(예: 아랍 숫자)의 앞자리 0을 지우지만, 이식본은 그대로 둔다.
  비교 입력에는 없는 경우다.
- 정규식 엔진 차이(Unicode `\b`·`\s` 경계 세부)는 비교 입력에서 드러나지 않았다.
  드러나지 않았다는 것이 없다는 뜻은 아니다.

## 판단 자료 (결정은 오너)

| 선택지 | 장점 | 단점 |
|---|---|---|
| 아무것도 하지 않음 | 유지비 0 | — |
| **Python에 선필터만 반영** | 1.43배+, 코드 한 벌 유지 | 작은 PR 1개 |
| Rust 실행 파일로 배포 | Python 없이 회사 PC에서 실행 가능, 2.68배 | Python·Rust 두 벌 동기화, 엑셀·API 부분은 여전히 Python |
| PyO3로 Python에서 호출 | 패키지 구조 유지 | 빌드·배포 복잡도 증가, 이득 작음 |

## 재현

```bash
python3 -m venv rust-pilot/work/.venv && rust-pilot/work/.venv/bin/pip install -e ".[dev]"
rust-pilot/parity/run_parity.sh rust-pilot/work/.venv/bin/python   # 10/10 기대
```
