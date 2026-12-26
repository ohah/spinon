//! 손가락이나 마우스 포인터가 요소 위에 있을 때 쓰는 값입니다.

use std::collections::{BTreeMap, BTreeSet};

use spinon_core::NodeId;

use super::RuntimeRenderSnapshot;

/// CSS `cursor`의 이름입니다. 차례는 C 헤더의 `SpinonCursor`와 같습니다.
const NAMES: [&str; 36] = [
    "auto",
    "default",
    "none",
    "context-menu",
    "help",
    "pointer",
    "progress",
    "wait",
    "cell",
    "crosshair",
    "text",
    "vertical-text",
    "alias",
    "copy",
    "move",
    "no-drop",
    "not-allowed",
    "grab",
    "grabbing",
    "all-scroll",
    "col-resize",
    "row-resize",
    "n-resize",
    "e-resize",
    "s-resize",
    "w-resize",
    "ne-resize",
    "nw-resize",
    "se-resize",
    "sw-resize",
    "ew-resize",
    "ns-resize",
    "nesw-resize",
    "nwse-resize",
    "zoom-in",
    "zoom-out",
];

/// 마우스 포인터의 모양입니다.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RuntimeCursor(u8);

impl RuntimeCursor {
    /// CSS에 쓰는 이름으로 만듭니다.
    pub fn from_name(name: &str) -> Option<Self> {
        let index = NAMES.iter().position(|known| *known == name)?;
        u8::try_from(index).ok().map(Self)
    }

    pub fn name(self) -> &'static str {
        NAMES[usize::from(self.0)]
    }

    /// C 헤더의 `SpinonCursor`에 적은 번호입니다.
    pub const fn index(self) -> u32 {
        self.0 as u32
    }

    /// 이름을 번호의 차례대로 돌려줍니다.
    pub const fn names() -> &'static [&'static str] {
        &NAMES
    }
}

/// 요소마다 정한 포인터의 모양과, 입력을 받지 않는 요소입니다.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RuntimePointer {
    /// `auto`인 요소는 적지 않는다.
    pub cursors: BTreeMap<NodeId, RuntimeCursor>,
    /// `pointer-events:none`인 요소. 이 자리에서는 아래에 있는 요소가 입력을 받는다.
    pub ignored: BTreeSet<NodeId>,
}

impl RuntimeRenderSnapshot {
    /// 화면의 점(CSS px)에 마우스 포인터가 있을 때의 모양입니다.
    pub fn cursor_at(&self, x: f32, y: f32) -> RuntimeCursor {
        let hit = self.hit_test_element(x, y);
        let cursors = self.page().map(|page| &page.pointer().cursors);
        let cursor = hit.and_then(|node| cursors?.get(&node).copied());
        cursor.unwrap_or_default()
    }
}
