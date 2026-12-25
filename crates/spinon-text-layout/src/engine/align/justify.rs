//! 양쪽 맞춤에서 글자 사이를 넓힐 곳을 찾습니다.

use super::{Cluster, first_char};
use crate::normalize::NormalizedText;

/// 넓어지는 글자의 시작 위치와 방향입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Side {
    After(usize),
    Before(usize),
}

/// 줄에 보이는 글자에서 넓힐 곳을 찾습니다. 공백 뒤와 한자·가나의 양옆을 넓히고, 이어진 두 글자 사이는 한 번만
/// 넓힙니다.
///
/// 줄이 시작하고 끝나는 곳은 넓히지 않습니다. 다만 Chrome은 오른쪽에서 왼쪽으로 쓰는 문단에서 넓힐 곳의 수를 줄의
/// 끝에서부터 세고, 넓히는 것은 줄의 처음부터 합니다. 그래서 한자나 공백으로 끝난 줄은 마지막 글자의 뒤도 넓어집니다.
pub(super) fn stretched_places(
    visible: &[&Cluster],
    normalized: &NormalizedText,
    rtl: bool,
) -> Vec<(f32, Side)> {
    // 글이 없는 요소는 없는 것으로 본다.
    let letters = visible
        .iter()
        .filter(|cluster| !normalized.empties.contains(&cluster.text.start));
    let mut letters: Vec<_> = letters
        .filter_map(|cluster| Some((*cluster, first_char(&normalized.text, cluster.text.start)?)))
        .collect();
    letters.sort_by_key(|(cluster, _)| cluster.text.start);
    let mut places = Vec::new();
    let mut follows_place = true;
    for (cluster, value) in &letters {
        let start = cluster.text.start;
        if is_cjk(*value) && !follows_place {
            places.push((cluster.x, Side::Before(start)));
        }
        follows_place = is_space(*value) || is_cjk(*value);
        if follows_place {
            places.push((cluster.x + cluster.width, Side::After(start)));
        }
    }
    if rtl {
        places.truncate(count_places(letters.iter().rev().map(|(_, value)| *value)));
    } else if follows_place {
        places.pop();
    }
    places
}

/// 글자를 차례로 볼 때 넓힐 곳의 수입니다. 처음과 끝은 세지 않습니다.
fn count_places(letters: impl Iterator<Item = char>) -> usize {
    let mut count = 0_usize;
    let mut follows_place = true;
    for value in letters {
        count += usize::from(is_cjk(value) && !follows_place);
        follows_place = is_space(value) || is_cjk(value);
        count += usize::from(follows_place);
    }
    count.saturating_sub(usize::from(follows_place))
}

fn is_space(value: char) -> bool {
    matches!(value, ' ' | '\t' | '\u{a0}')
}

/// 띄어쓰기 없이 이어 쓰는 한자와 가나, 전각 문장 부호입니다. 한글은 띄어쓰기에서만 넓힙니다.
fn is_cjk(value: char) -> bool {
    matches!(value,
        '\u{2e80}'..='\u{2fdf}'
        | '\u{2ff0}'..='\u{3029}'
        | '\u{3031}'..='\u{3098}'
        | '\u{309b}'..='\u{312f}'
        | '\u{3190}'..='\u{31ef}'
        | '\u{3200}'..='\u{9fff}'
        | '\u{f900}'..='\u{faff}'
        | '\u{fe30}'..='\u{fe6f}'
        | '\u{ff00}'..='\u{ff0c}'
        | '\u{ff0e}'..='\u{ff1a}'
        | '\u{ff1d}'
        | '\u{ff1f}'..='\u{ff9d}'
        | '\u{20000}'..='\u{3ffff}')
}

#[cfg(test)]
mod tests {
    use super::count_places;

    #[test]
    fn places_are_counted_between_letters() {
        for (text, count) in [
            ("a b", 1),
            ("a b ", 1),
            (" a b", 2),
            ("漢字", 1),
            ("a漢字b", 3),
            ("a 漢字", 2),
            ("漢字 a", 3),
            ("ab", 0),
            ("", 0),
        ] {
            assert_eq!(count_places(text.chars()), count, "{text:?}");
        }
    }
}
