use super::snapshot::ComputedElementStyle;

const BORDER: &[&str] = &[
    "none", "hidden", "solid", "dotted", "dashed", "double", "groove", "ridge", "inset", "outset",
];
impl ComputedElementStyle {
    /// 제출한 계산 스타일에서 글꼴의 우선순위와 이름을 CSSOM 표기로 읽는다.
    pub fn cssom_font_family(&self) -> Option<String> {
        crate::standard_font::cssom_family(self.properties.get("font-family")?)
    }

    pub(super) fn display_keyword(value: &str) -> Option<&'static str> {
        [
            "none",
            "contents",
            "block",
            "inline",
            "inline-block",
            "flex",
            "inline-flex",
            "grid",
            "inline-grid",
            "list-item",
            "flow-root",
        ]
        .into_iter()
        .find(|&keyword| keyword == value)
    }

    /// CSSOM과 개발 도구에서 읽는 키워드입니다. 속성과 값의 순서가 조사 자료의 번호입니다.
    pub const CSSOM_KEYWORDS: &'static [(&'static str, &'static [&'static str])] = &[
        (
            "cursor",
            &[
                "auto",
                "default",
                "pointer",
                "text",
                "none",
                "wait",
                "help",
                "crosshair",
                "move",
                "progress",
                "not-allowed",
                "grab",
                "grabbing",
            ],
        ),
        ("isolation", &["auto", "isolate"]),
        ("direction", &["ltr", "rtl"]),
        (
            "writing-mode",
            &["horizontal-tb", "vertical-rl", "vertical-lr"],
        ),
        (
            "text-align",
            &["start", "end", "center", "left", "right", "justify"],
        ),
        (
            "text-transform",
            &[
                "none",
                "uppercase",
                "lowercase",
                "capitalize",
                "full-width",
                "full-size-kana",
            ],
        ),
        ("text-overflow", &["clip", "ellipsis"]),
        (
            "word-break",
            &["normal", "keep-all", "break-all", "break-word"],
        ),
        (
            "line-break",
            &["auto", "loose", "normal", "strict", "anywhere"],
        ),
        ("overflow-wrap", &["normal", "anywhere", "break-word"]),
        (
            "white-space-collapse",
            &[
                "collapse",
                "preserve",
                "preserve-breaks",
                "preserve-spaces",
                "break-spaces",
            ],
        ),
        ("text-wrap-mode", &["wrap", "nowrap"]),
        (
            "text-decoration-style",
            &["solid", "dashed", "dotted", "double", "wavy"],
        ),
        ("font-style", &["normal", "italic", "oblique"]),
        (
            "flex-direction",
            &["row", "row-reverse", "column", "column-reverse"],
        ),
        ("flex-wrap", &["nowrap", "wrap", "wrap-reverse"]),
        (
            "object-fit",
            &["fill", "contain", "cover", "none", "scale-down"],
        ),
        ("border-top-style", BORDER),
        ("border-right-style", BORDER),
        ("border-bottom-style", BORDER),
        ("border-left-style", BORDER),
    ];

    /// 브라우저와 공유할 수 있는 단일 키워드만 반환합니다.
    pub fn cssom_pointer_events(&self) -> Option<&str> {
        self.properties
            .get("pointer-events")
            .map(String::as_str)
            .filter(|v| matches!(*v, "auto" | "none"))
    }

    /// 이름이나 임의 CSS 문자열을 전달하지 않고 계산된 굵기만 반환합니다.
    pub fn cssom_font_weight(&self) -> Option<f32> {
        self.properties
            .get("font-weight")
            .and_then(|v| v.parse::<f32>().ok())
            .filter(|weight| (1.0..=1000.0).contains(weight))
    }
}

#[test]
fn inspector_indices_agree_with_the_cli() {
    let table: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../packages/cli/src/inspect-keywords.json"
    ))
    .unwrap();
    assert_eq!(
        table,
        serde_json::json!(ComputedElementStyle::CSSOM_KEYWORDS)
    );
}
