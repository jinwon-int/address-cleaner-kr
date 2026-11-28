"""선필터(prefilter) 경계 회귀 테스트.

normalizer의 선필터는 「매치가 반드시 품는 글자가 없으면 정규식을 건너뛴다」는
최적화라 결과가 바뀌면 안 된다. 기대값은 선필터 도입 전 코드(main d13c68f)의
실제 출력이다. 선필터가 켜지는 쪽과 건너뛰는 쪽을 모두 지나가게 고른 사례다.
"""

import re

import pytest

from address_cleaner.normalizer import (
    _sub_if,
    normalize_for_search,
    preprocess_raw_address,
)

CASES = [
    # '도면'은 있지만 법적 기술 패턴(도면표시/도면범위)은 아님 → 그대로
    ("서울특별시 강남구 테스트동 12-3 도면", "서울특별시 강남구 테스트동 12-3 도면"),
    # 면적·도면 기술은 잘라내고 안의 호수만 살림
    (
        "서울특별시 강남구 테스트동 12-3 194.49㎡ 중 도면표시 ㄱ,ㄴ 제12호",
        "서울특별시 강남구 테스트동 12-3 제12호",
    ),
    # '호' 2회 이상 → 떨어진 동·호 구절 반복 정리
    (
        "서울특별시 강남구 테스트동 12-3 샘플빌라 101호 샘플빌라 101호",
        "서울특별시 강남구 테스트동 12-3 샘플빌라 101호",
    ),
    # 시/도명이 부분문자열로 2회지만 '서울특별시청'은 토큰 경계가 아님 → 자르지 않음
    (
        "서울특별시청 서울특별시 강남구 테스트동 12-3",
        "서울특별시청 서울특별시 강남구 테스트동 12-3",
    ),
    # 원주소 통째 반복 → 뒤쪽 한 벌
    (
        "서울특별시 강남구 테스트동 12-3 서울특별시 강남구 테스트동 12-3",
        "서울특별시 강남구 테스트동 12-3",
    ),
    # 개발지구 블록·로트 제거
    ("경기도 파주시 샘플동 2블록 3로트 12-3", "경기도 파주시 샘플동 12-3"),
    # '호'·'층'·괄호가 없는 주소 → 선필터로 대부분 건너뜀
    ("경기도 파주시 샘플동 12-3 샘플타운", "경기도 파주시 샘플동 12-3 샘플타운"),
    # '의' 지번, 식별동-호 붙임 표기
    (
        "인천광역시 미추홀구 샘플동 12의3 샘플빌라 비-301호",
        "인천광역시 미추홀구 샘플동 12-3 샘플빌라 비동 301호",
    ),
]


@pytest.mark.parametrize(("raw", "expected"), CASES)
def test_prefilter_keeps_pre_change_output(raw, expected):
    assert preprocess_raw_address(raw) == expected
    assert normalize_for_search(raw).query == expected


def test_sub_if_skips_only_when_no_needle():
    pattern = re.compile(r"(\d+)번지")
    assert _sub_if(("번지",), pattern, r"\1", "샘플동 12번지") == "샘플동 12"
    assert _sub_if(("번지",), pattern, r"\1", "샘플동 12") == "샘플동 12"
    # 선필터가 통과해도 정규식이 안 맞으면 원문 그대로
    assert _sub_if(("번지",), pattern, r"\1", "번지 없음") == "번지 없음"
