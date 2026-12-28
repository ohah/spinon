use serde_json::Value;
use std::collections::BTreeMap;

// 접근성 레이블을 디버그 전송에 복사하지 않는다. 명시한 네 가지 상태만 내보낸다.
fn flags(item: &Value) -> u64 {
    let named = item["label"].as_str().is_some_and(|s| !s.trim().is_empty());
    let title = item["screenTitle"].as_bool().unwrap_or(false);
    let back = item["backSequence"].is_u64();
    let enabled = !item["disabled"].as_bool().unwrap_or(false);
    u64::from(named) | (u64::from(title) << 1) | (u64::from(back) << 2) | (u64::from(enabled) << 3)
}

// 호스트에 넘길 순서대로 목록 행까지 펼친다. 셸과 문서 앱 바깥의 항목은 제외한다.
pub(super) fn collect(nodes: &[Value], controls: &[Value]) -> Vec<[u64; 2]> {
    let tags: BTreeMap<_, _> = nodes
        .iter()
        .filter_map(|row| Some((row[0].as_u64()?, row[2].as_str()?)))
        .collect();
    let mut out = Vec::new();
    for control in controls {
        let Some(id) = control["id"].as_u64() else {
            continue;
        };
        let Some(&tag) = tags.get(&id) else { continue };
        if Some(tag) != control["kind"].as_str() {
            continue;
        }
        out.push([id, flags(control)]);
        if tag == "ul"
            && let Some(rows) = control["items"].as_array()
        {
            for row in rows {
                if let Some(key) = row["id"].as_u64()
                    && tags.get(&key) == Some(&"li")
                {
                    out.push([key, flags(row)]);
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn labels_input_values_links_and_numeric_attributes_stay_out_of_the_packet() {
        let nodes = [
            json!([1, 0, "main"]),
            json!([3, 1, "button"]),
            json!([4, 1, "p"]),
            json!([6, 1, "input"]),
            json!([7, 1, "ul"]),
            json!([8, 7, "li"]),
            json!([9, 1, "a"]),
            json!([10, 1, "button"]),
        ];
        let controls = [
            json!({"id":2,"kind":"button","label":"바깥"}),
            json!({"id":3,"kind":"button","label":"  ","disabled":true}),
            json!({"id":4,"kind":"p","label":"제목","screenTitle":true}),
            json!({"id":6,"kind":"input","value":"비밀","placeholder":"안내"}),
            json!({"id":7,"kind":"ul","items":[{"id":8,"label":"첫 행"}]}),
            json!({"id":9,"kind":"a","label":"링크","href":"#주소"}),
            json!({"id":10,"kind":"button","label":"버튼","backSequence":400}),
        ];
        assert_eq!(
            collect(&nodes, &controls),
            [[3, 0], [4, 11], [6, 8], [7, 8], [8, 9], [9, 9], [10, 13]]
        );
    }
}
