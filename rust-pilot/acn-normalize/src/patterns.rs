//! Every regular expression of `normalizer.py`, copied verbatim.
//!
//! Patterns keep Python syntax (`(?P<name>..)`, `(?P=name)`, lookaround), which
//! `fancy_regex` accepts. Python `.match()` call sites are anchored with `^`, and
//! `.fullmatch()` sites with `^(?:..)$`; neither changes behaviour because inputs
//! never contain a newline at that point (control chars become spaces first).

use std::sync::LazyLock;

use fancy_regex::Regex;

use crate::rx::compile;
use crate::tables::ALL_SIDO_NAMES;

macro_rules! re {
    ($name:ident, $pat:expr) => {
        #[doc = concat!("`", stringify!($name), "`")]
        pub static $name: LazyLock<Regex> = LazyLock::new(|| compile($pat));
    };
}

/// One repeat detector per province name, in `ALL_SIDO_NAMES` order.
pub static SIDO_REPEAT_RES: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    ALL_SIDO_NAMES
        .iter()
        .map(|name| compile(&format!(r"(?<![가-힣]){name}(?=\s|$)")))
        .collect()
});

re!(PAREN_CONTENT_RE, r"\([^)]*\)");
re!(ZIPCODE_RE, r"^\s*\d{5}\s+");
re!(ET_AL_RE, r"외\s*\d+\s*(필지|건|목록|세대)");
re!(
    FLOOR_DETAIL_RE,
    concat!(
        r"(?<![가-힣0-9])(?:제\s*)?(?:지하\s*)?\d+\s*\([^)]*\)\s*층(?![가-힣0-9])",
        r"|(?<![가-힣0-9])(?:제\s*)?(?:지하\s*)?\d+\s*층(?![가-힣0-9])",
        r"|(?<![가-힣0-9])(?:제\s*)?지하\s*층(?![가-힣0-9])",
        r"|(?<![가-힣0-9])(?:지층|반지하)(?![가-힣0-9])"
    )
);
re!(
    LEGAL_DESC_START_RE,
    r"\d+(?:\.\d+)?\s*㎡|도면\s*(?:표\s*시|범위)"
);
re!(LEGAL_DESC_UNIT_RE, r"(?:제\s*)?\d{1,4}\s*호(?![가-힣0-9])");
re!(
    ANNOTATION_PAREN_RE,
    r"\(\s*(?P<dong>[가-힣0-9]+(?:동|리|읍|면|가))\s*[,\s]?\s*(?P<extra>[^)]*?)\s*\)"
);
re!(
    ANNOTATION_ECHO_FULL,
    r"^(?:\d*가|[가-힣0-9]*(?:동|리|읍|면))$"
);
re!(ROAD_HINT_PAREN_RE, r"\(\s*도로명\s*[::][^)]*\)");
re!(
    DEV_DISTRICT_TOKEN_RE,
    concat!(
        r"(?<![가-힣])(?:[가-힣0-9-]*\d[가-힣0-9-]*(?:지구|구역|블록|블럭|로트|공구)",
        r"|도시개발(?:사업)?(?:구역|지구)|택지개발(?:예정)?지구)(?=\s|$)"
    )
);
re!(
    DEV_DISTRICT_PREFIX_RE,
    r"(?<![가-힣])[가-힣0-9-]*\d[가-힣0-9-]*?(?:블록|블럭|로트|공구)(?=[가-힣])"
);
re!(
    DETAIL_START_RE,
    concat!(
        r"\s+(?:",
        r"(?:제)?\d+동|(?:제)?[A-Za-z가-힣]동|(?:제)?\d+층|지하\s*\d*층?|",
        r"(?:제)?\d+호|[가-힣A-Za-z0-9_-]+(?:아파트|빌라|펠리스|타운|빌|맨션|하우스|오피스텔|주택|연립|다세대|상가)",
        r")\b"
    )
);
re!(
    ROAD_QUERY_RE,
    r"^(?P<prefix>(?:.+?\s)?[가-힣0-9·.\-]+(?:번길|대로|로|길))\s*(?P<num>\d+(?:-\d+)?)\b"
);
re!(
    LOT_QUERY_RE,
    r"^(?P<prefix>.+?\s[가-힣0-9]+(?:동|읍|면|리|가))\s*(?P<num>산?\s*\d+(?:-\d+)?)\b"
);
re!(
    BUILDING_PREFIX_RE,
    concat!(
        r"^(?P<prefix>.+?\s(?!제\s*\d)[가-힣][가-힣0-9]*(?:동|읍|면|리|가)",
        r"(?:\s(?!제\s*\d)[가-힣][가-힣0-9]+(?:동|읍|면|리|가)(?=\s|$))*)(?=\s|$)"
    )
);
re!(
    BUILDING_UNIT_TOKEN_RE,
    r"^(?:제\s*)?(?:\d+동|[A-Za-z가-힣]동|[가-힣A-Za-z]*\d{1,4}호|\d+(?:-\d+)?)$"
);
re!(BUILDING_NAME_TOKEN_RE, r"^[가-힣A-Za-z0-9·.\-()]{2,}$");
re!(HANGUL_RE, r"[가-힣]");
re!(
    ADDRESS_TOKEN_RE,
    r"(?:특별시|광역시|특별자치시|특별자치도|도|시|군|구|읍|면|동|리|가|대로|번길|로|길)"
);
re!(ADDRESS_NUMBER_RE, r"(?:산\s*)?\d+(?:-\d+)?");
re!(SQL_FILTER_RE, r"[%=><\[\]]");
re!(
    SQL_WORD_RE,
    r"(?i)\b(OR|SELECT|INSERT|DELETE|UPDATE|CREATE|DROP|EXEC|UNION|FETCH|DECLARE|TRUNCATE)\b"
);
re!(
    ORPHAN_UNIT_DONG_RE,
    r"(?<![가-힣A-Za-z0-9])동(?=\s*(?:제\s*)?\d{1,4}\s*호\b)"
);
re!(
    UNIT_TOKEN_RE,
    concat!(
        r"(?<![가-힣A-Za-z0-9])(?:제\s*)?[A-Za-z가-힣0-9-]{1,12}\s*동(?![가-힣A-Za-z0-9])",
        r"|(?<![가-힣A-Za-z0-9])(?:제\s*)?[A-Za-z가-힣-]{0,8}\d{1,5}\s*호(?![가-힣A-Za-z0-9])"
    )
);

// --- inline patterns from function bodies -------------------------------------
re!(NUMBERED_FULL, r"^([A-Z가-힣-]*)(\d+)$");
re!(DIGIT_START, r"^\d");
re!(DIGITS_FULL, r"^\d+$");
re!(EMPTY_PAREN, r"\(\s*\)");
re!(
    DUP_DONG,
    r"([가-힣A-Za-z0-9]동)\s*동(?=\s*(?:제\s*)?\d{1,4}\s*호\b)"
);
re!(DONG_BEFORE_HO, r"동(?=\d{1,4}\s*호\b)");
re!(REPEAT_HO, r"(\S*\d{1,4}호)(?:\s+\1)+(?=\s|$)");
re!(
    PAIR_REPEAT,
    r"(?P<pair>\S+\s\S*\d{1,4}호)(?P<mid>(?:\s\S+)*?)\s(?P=pair)(?=\s|$)"
);
re!(
    HO_DONG_HO,
    r"(\S*\d{1,4}호)\s+((?:제\s*)?\S*동)\s+\1(?=\s|$)"
);
re!(STANDALONE_PILJI, r"(?<=\s)\d+필지(?=\s|$)");
re!(HO_HO, r"(\d+호)호");
re!(BEONJI_HO, r"(\d+)번지\s*(\d+\s*호)");
re!(BEONJI, r"(\d+)번지");
re!(UI_DASH, r"(\d+)의(\d+)");
re!(DEUNG_TYPO, r"(제\s*\d+)등(?![가-힣])");
re!(
    LETTER_BEFORE_FLOOR,
    r"(?<![가-힣0-9])(비|에이|씨|디)(?=제\s*\d+\s*층)"
);
re!(
    OFFICETEL_FILLER,
    r"(?<![가-힣])(?:제\s*)?오피스텔(?=\s*\d{1,4}\s*호)"
);
re!(
    LETTER_DASH_HO,
    r"(?<![가-힣])제?(비|에이|씨|디)-(?=\d{1,4}\s*호)"
);
re!(DOUBLE_DASH_HO, r"--\s*(\d{1,4})(?=\s|$)");
re!(ORPHAN_DASH_DONG, r"(?<=\d)\s*-동(?=\s|$)");
re!(FLOOR_DONG_RESIDUE, r"(?<![가-힣0-9])\d+\s*층동(?=\s|$)");
re!(JAMO_RESIDUE, r"(?<=[0-9])[ㅏ-ㅣ]+");
re!(
    METRO_SPACE,
    r"(특별시|광역시|특별자치시|특별자치도)(?![청립])(?=[가-힣])"
);
re!(
    SHORT_SIDO_SPACE,
    r"^(인천|서울|경기|부산|대구|광주|대전|울산|세종|경북|경남|충북|충남|전북|전남|강원|제주)(?!특별|광역|도)(?=[가-힣])"
);
re!(DO_SPACE, r"^([가-힣]+도)(?![청립])(?=[가-힣])");
re!(
    SI_GU_SPACE,
    r"([가-힣]{2,}시)([가-힣]{2,}구)(?=[가-힣\s]|$)"
);
re!(
    SIGUNGU_DONG_SPACE,
    r"([가-힣]+(?:시|군|구))([가-힣]{2,}(?:읍|면|동)|[가-힣]{2,}(?:리|로|길)(?![가-힣]))"
);
re!(
    DONG_BUILDING_SPACE,
    r"([가-힣]+(?:시|군|구)\s)([가-힣]{2,}동)(?=[가-힣]{3,})"
);
re!(
    DONG_NUMBER_SPACE,
    r"([가-힣]{2,}(?:읍|면|동|리))(?!\d+가(?![가-힣]))(\d)"
);
re!(ORDINAL_DONG_SPACE, r"([가-힣]{2,}동\d+가)(?=\d)");
re!(BEONGIL_SPACE, r"(번길)(\d)");
re!(
    NUMBER_HANGUL_SPACE,
    concat!(
        r"(\d+(?:-\d+)?)",
        r"(?!(?:가|나|다|라|마|바|사|아|자|차|카|타|파|하)길)",
        r"(?!단지|차|동|호|관|블록|블럭|공구|구역|지구|번길|로트|신도시|세대)",
        r"([가-힣]{2,})"
    )
);
