/// 목록 항목의 표시를 정하는 계산값입니다.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComputedListItem {
    pub marker: ComputedListMarker,
    /// `list-style-position:inside`인지 나타냅니다.
    pub is_inside: bool,
    /// `list-style-image`가 있는지 나타냅니다.
    pub has_image: bool,
}

/// `list-style-type`의 계산값입니다.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ComputedListMarker {
    None,
    /// `disc`나 `decimal` 같은 이름
    Named(String),
    /// 번호 대신 보여 줄 글
    Text(String),
    /// `symbols()`로 직접 정한 기호
    Symbols,
}
