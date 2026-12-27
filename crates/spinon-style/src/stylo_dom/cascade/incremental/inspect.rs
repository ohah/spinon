//! 개발할 때만 한 장의 평평한 작성자 시트와 Stylo 규칙 트리를 대조한다.

use crate::{CssOrigin, StylesheetRegistry};
use std::collections::HashMap;
use style::properties::ComputedValues;
use style::stylesheets::{CssRule, Origin, StylesheetInDocument};

pub(super) struct Rules {
    // 이 계산 동안 잠근 시트의 선언 블록을 식별한다. 주소는 결과에 포함하지 않는다.
    blocks: HashMap<usize, u32>,
}

impl Rules {
    pub(super) fn read(registry: &StylesheetRegistry) -> Option<Self> {
        let mut sheets = registry.iter().filter(|s| s.origin() == CssOrigin::Author);
        let sheet = sheets.next()?.stylo_sheet();
        if sheets.next().is_some() {
            return None;
        }
        let guard = sheet.0.shared_lock.read();
        let rules = sheet.contents(&guard).rules.read_with(&guard);
        if !(1..=32).contains(&rules.0.len()) {
            return None;
        }
        let mut blocks = HashMap::new();
        for (index, css) in rules.0.iter().enumerate() {
            let CssRule::Style(rule) = css else {
                return None;
            };
            let id = rule.read_with(&guard).block.raw_ptr().as_ptr() as usize;
            if blocks.insert(id, 1_u32 << index).is_some() {
                return None;
            }
        }
        Some(Self { blocks })
    }

    pub(super) fn matched(&self, computed: &ComputedValues) -> Option<(u8, u32)> {
        let mut matched = 0;
        for node in computed.rules().self_and_ancestors() {
            if node.cascade_level().origin().origin() == Origin::Author {
                let id = node.style_source()?.get().raw_ptr().as_ptr() as usize;
                matched |= self.blocks.get(&id)?;
            }
        }
        Some((self.blocks.len() as u8, matched))
    }
}
