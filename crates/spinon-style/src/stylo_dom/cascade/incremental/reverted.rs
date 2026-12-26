//! `revert`와 `revert-layer`가 건너뛴 선언을 가려냅니다.

use style::applicable_declarations::{CascadePriority, RevertKind};
use style::properties::{CSSWideKeyword, LonghandId, PropertyDeclaration};
use style::rule_tree::StrongRuleNode;

/// 우선순위가 높은 규칙부터 읽으면서 되돌린 자리를 모읍니다.
#[derive(Default)]
pub(super) struct Reverted(Vec<(LonghandId, CascadePriority, RevertKind)>);

impl Reverted {
    /// 앞에서 되돌려 효과가 없는 선언이거나, 스스로 되돌리는 선언인지 여부입니다.
    pub(super) fn drops(
        &mut self,
        id: LonghandId,
        declaration: &PropertyDeclaration,
        rule: &StrongRuleNode,
    ) -> bool {
        let priority = rule.cascade_priority();
        let is_dropped = self.0.iter().any(|(reverted, from, kind)| {
            *reverted == id && !from.allows_when_reverted(&priority, *kind)
        });
        if is_dropped {
            return true;
        }
        let keyword = declaration.get_css_wide_keyword();
        let Some(kind) = keyword.and_then(CSSWideKeyword::revert_kind) else {
            return false;
        };
        self.0.push((id, priority, kind));
        true
    }
}
