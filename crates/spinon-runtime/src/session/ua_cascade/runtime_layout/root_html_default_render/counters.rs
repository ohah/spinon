use std::collections::BTreeMap;

use spinon_core::{HostDocumentSnapshot, HostElement, HostNodeHandle, HostNodeKind, NodeId};

/// 목록 항목마다 매긴 번호입니다.
///
/// 문서 순서로 놓인 항목은 가장 가까운 `ol`, `ul`, `menu`, `dir`의 번호를 하나씩 올립니다. 화면에
/// 없는 항목과 `display`를 바꿔 목록 항목이 아닌 요소는 세지 않습니다.
pub(super) fn ordinals(
    snapshot: &HostDocumentSnapshot,
    root: HostNodeHandle,
    is_item: impl Fn(NodeId) -> bool,
    is_hidden: impl Fn(NodeId) -> bool,
) -> BTreeMap<NodeId, i32> {
    let mut lists: BTreeMap<NodeId, List> = BTreeMap::new();
    let mut items = Vec::new();
    let mut pending = vec![(root, root.id())];
    while let Some((handle, mut list)) = pending.pop() {
        let Some(HostNodeKind::Element(element)) = snapshot.node(handle).map(|node| node.kind())
        else {
            continue;
        };
        let id = handle.id();
        if is_hidden(id) {
            continue;
        }
        if is_item(id) {
            let value = attribute(element, "value").filter(|_| element.local_name() == "li");
            items.push((id, list, value));
            lists.entry(list).or_default().count += 1;
        }
        if matches!(element.local_name(), "ol" | "ul" | "menu" | "dir") {
            list = id;
            let is_ordered = element.local_name() == "ol";
            let has = |name| {
                element
                    .attributes()
                    .iter()
                    .any(|(key, _)| key.local_name() == name)
            };
            lists.insert(
                id,
                List {
                    start: attribute(element, "start").filter(|_| is_ordered),
                    is_reversed: is_ordered && has("reversed"),
                    count: 0,
                },
            );
        }
        let children: Vec<_> = snapshot.children(handle).into_iter().flatten().collect();
        pending.extend(children.into_iter().rev().map(|child| (child, list)));
    }
    let mut next: BTreeMap<NodeId, i32> = BTreeMap::new();
    items
        .into_iter()
        .map(|(item, list, value)| {
            let List {
                start,
                is_reversed,
                count,
            } = lists[&list];
            let first = start.unwrap_or(if is_reversed { count } else { 1 });
            let value = value.unwrap_or_else(|| next.get(&list).copied().unwrap_or(first));
            let step = if is_reversed { -1 } else { 1 };
            next.insert(list, value.saturating_add(step));
            (item, value)
        })
        .collect()
}

#[derive(Clone, Copy, Default)]
struct List {
    start: Option<i32>,
    is_reversed: bool,
    /// 번호를 매기는 항목의 수
    count: i32,
}

/// HTML의 정수 속성입니다. 앞의 공백과 숫자 뒤의 글자는 무시합니다.
fn attribute(element: &HostElement, name: &str) -> Option<i32> {
    let (_, value) = element
        .attributes()
        .iter()
        .find(|(key, _)| key.namespace().is_none() && key.local_name() == name)?;
    let value = value.to_string_lossy();
    let value = value.trim_start_matches([' ', '\t', '\n', '\u{c}', '\r']);
    let digits = value.strip_prefix(['-', '+']).unwrap_or(value);
    let length = digits
        .find(|character: char| !character.is_ascii_digit())
        .unwrap_or(digits.len());
    let number: i32 = digits[..length].parse().ok()?;
    Some(if value.starts_with('-') {
        -number
    } else {
        number
    })
}

/// 번호를 매기는 `list-style-type`의 글입니다. 지원하지 않는 이름이면 `None`입니다.
///
/// 글자나 로마 숫자로 쓸 수 없는 번호는 CSS가 정한 대로 십진수로 씁니다.
pub(super) fn number_text(name: &str, value: i32) -> Option<String> {
    let letters = |alphabet: &str| {
        let symbols: Vec<char> = alphabet.chars().collect();
        letters(&symbols, value)
    };
    let text = match name {
        "decimal" => None,
        "decimal-leading-zero" => (0..10).contains(&value).then(|| format!("0{value}")),
        "lower-alpha" | "lower-latin" => letters("abcdefghijklmnopqrstuvwxyz"),
        "upper-alpha" | "upper-latin" => letters("ABCDEFGHIJKLMNOPQRSTUVWXYZ"),
        "lower-greek" => letters("αβγδεζηθικλμνξοπρστυφχψω"),
        "lower-roman" => roman(value).map(|text| text.to_ascii_lowercase()),
        "upper-roman" => roman(value),
        _ => return None,
    };
    Some(format!("{}. ", text.unwrap_or_else(|| value.to_string())))
}

/// `a`부터 `z`까지 쓰고 `aa`로 넘어가는 번호입니다.
fn letters(symbols: &[char], value: i32) -> Option<String> {
    let mut rest = usize::try_from(value).ok().filter(|value| *value > 0)?;
    let mut text = Vec::new();
    while rest > 0 {
        rest -= 1;
        text.push(symbols[rest % symbols.len()]);
        rest /= symbols.len();
    }
    Some(text.into_iter().rev().collect())
}

fn roman(value: i32) -> Option<String> {
    const NUMERALS: [(i32, &str); 13] = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    if !(1..=3999).contains(&value) {
        return None;
    }
    let mut rest = value;
    let mut text = String::new();
    for (size, numeral) in NUMERALS {
        while rest >= size {
            text.push_str(numeral);
            rest -= size;
        }
    }
    Some(text)
}
