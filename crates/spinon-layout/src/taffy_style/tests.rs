use taffy::style::{
    AlignItems, AlignItemsKeyword, AlignSelf, AlignmentSafety as TaffyAlignmentSafety,
};

use crate::{ItemAlignmentPosition, LayoutAlignItems, LayoutAlignSelf};

use super::{to_taffy_align_items, to_taffy_align_self};

#[test]
fn align_items_preserves_normal_and_stretch_keywords() {
    assert_eq!(
        to_taffy_align_items(LayoutAlignItems::Normal),
        AlignItems::NORMAL
    );
    assert_eq!(
        to_taffy_align_items(LayoutAlignItems::Stretch),
        AlignItems::STRETCH
    );
}

#[test]
fn first_and_last_baselines_stay_distinct_for_flex_and_grid() {
    assert_eq!(
        to_taffy_align_items(LayoutAlignItems::FirstBaseline),
        AlignItems::BASELINE
    );
    assert_eq!(
        to_taffy_align_items(LayoutAlignItems::LastBaseline),
        AlignItems::LAST_BASELINE
    );
    assert_eq!(
        to_taffy_align_self(LayoutAlignSelf::LastBaseline),
        Some(AlignItems::LAST_BASELINE)
    );
}

#[test]
fn self_alignment_defers_auto_to_the_container_and_keeps_explicit_values() {
    assert_eq!(to_taffy_align_self(LayoutAlignSelf::Auto), None);
    assert_eq!(
        to_taffy_align_self(LayoutAlignSelf::Center),
        Some(AlignSelf::CENTER)
    );
    assert_eq!(
        to_taffy_align_self(LayoutAlignSelf::Position {
            position: ItemAlignmentPosition::End,
            safety: None,
        }),
        Some(AlignSelf {
            keyword: AlignItemsKeyword::End,
            safety: TaffyAlignmentSafety::Unsafe,
        })
    );
}
