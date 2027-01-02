//! 개발할 때만 한 장의 작성자 시트와 Stylo 규칙 트리를 대조한다.

use crate::{CssOrigin, StylesheetRegistry};
use std::collections::HashMap;
use style::context::QuirksMode;
use style::device::Device;
use style::properties::ComputedValues;
use style::rule_tree::CascadeOrigin;
use style::shared_lock::SharedRwLockReadGuard;
use style::stylesheets::{CssRule, CustomMediaEvaluator, Origin, StylesheetInDocument};

pub(super) struct Rules {
    // 이 계산 동안 잠근 시트의 선언 블록을 식별한다. 주소는 결과에 포함하지 않는다.
    blocks: HashMap<usize, u32>,
    inactive: Option<u32>,
    groups: usize,
}

impl Rules {
    pub(super) fn read(
        registry: &StylesheetRegistry,
        device: &Device,
        quirks: QuirksMode,
    ) -> Option<Self> {
        let mut sheets = registry.iter().filter(|s| s.origin() == CssOrigin::Author);
        let sheet = sheets.next()?.stylo_sheet();
        if sheets.next().is_some() {
            return None;
        }
        let guard = sheet.0.shared_lock.read();
        let rules = sheet.contents(&guard).rules.read_with(&guard);
        let mut result = Self {
            blocks: HashMap::new(),
            inactive: None,
            groups: 0,
        };
        result.collect(&rules.0, &guard, device, quirks, 0, true)?;
        (!result.blocks.is_empty()).then_some(result)
    }

    fn collect(
        &mut self,
        rules: &[CssRule],
        guard: &SharedRwLockReadGuard<'_>,
        device: &Device,
        quirks: QuirksMode,
        depth: u8,
        enabled: bool,
    ) -> Option<()> {
        if rules.is_empty() || depth > 4 {
            return None;
        }
        for css in rules {
            match css {
                CssRule::Media(media) => {
                    self.groups += 1;
                    if self.groups > 32 {
                        return None;
                    }
                    self.inactive.get_or_insert(0);
                    let active = enabled
                        && media.media_queries.read_with(guard).evaluate(
                            device,
                            quirks,
                            &mut CustomMediaEvaluator::none(),
                        );
                    let children = media.rules.read_with(guard);
                    self.collect(&children.0, guard, device, quirks, depth + 1, active)?;
                }
                CssRule::Style(rule) => {
                    let bit = 1_u32.checked_shl(self.blocks.len() as u32)?;
                    let rule = rule.read_with(guard);
                    if rule.rules.is_some() {
                        return None;
                    }
                    let id = rule.block.raw_ptr().as_ptr() as usize;
                    if self.blocks.insert(id, bit).is_some() {
                        return None;
                    }
                    if !enabled {
                        *self.inactive.as_mut()? |= bit;
                    }
                }
                _ => return None,
            }
        }
        Some(())
    }

    pub(super) fn matched(&self, computed: &ComputedValues) -> Option<(u8, u32, Option<u32>)> {
        let mut matched = 0;
        for node in computed.rules().self_and_ancestors() {
            // 전환 단계에는 작성자가 적은 선언이 아니라 계산한 값이 들어 있다.
            if node.cascade_level().origin() == CascadeOrigin::Transitions {
                continue;
            }
            if node.cascade_level().origin().origin() == Origin::Author {
                let id = node.style_source()?.get().raw_ptr().as_ptr() as usize;
                matched |= self.blocks.get(&id)?;
            }
        }
        if matched & self.inactive.unwrap_or(0) != 0 {
            return None;
        }
        Some((self.blocks.len() as u8, matched, self.inactive))
    }
}
