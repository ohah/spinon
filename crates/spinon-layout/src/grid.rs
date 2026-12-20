use std::collections::{BTreeMap, BTreeSet};
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
use std::sync::Mutex;

use spinon_core::NodeId;

#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct C11PhaseReplayCaptureKey(crate::LayoutInputRevision);

// The full HostDocument revision contains a process-wide unique generation, so an unrelated
// RuntimeSession cannot match a fixture scope merely because its local revision counters agree.
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
static C11_PHASE_REPLAY_CAPTURE_KEYS: Mutex<Vec<C11PhaseReplayCaptureKey>> = Mutex::new(Vec::new());

/// 지정한 fixture의 전체 layout input revision에서만 Root HTML Grid phase replay 계측을 켭니다.
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
pub fn with_c11_phase_replay_capture<T>(
    revision: crate::LayoutInputRevision,
    run: impl FnOnce() -> T,
) -> T {
    struct RemoveCaptureKey(C11PhaseReplayCaptureKey);

    impl Drop for RemoveCaptureKey {
        fn drop(&mut self) {
            let mut keys = C11_PHASE_REPLAY_CAPTURE_KEYS
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some(index) = keys.iter().rposition(|key| *key == self.0) {
                keys.remove(index);
            }
        }
    }

    let key = C11PhaseReplayCaptureKey(revision);
    C11_PHASE_REPLAY_CAPTURE_KEYS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .push(key);
    let _remove = RemoveCaptureKey(key);
    run()
}

#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
pub(crate) fn c11_phase_replay_capture_enabled(revision: crate::LayoutInputRevision) -> bool {
    C11_PHASE_REPLAY_CAPTURE_KEYS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .iter()
        .any(|key| key.0 == revision)
}

#[path = "grid/c1133_negative_named_line_pair.rs"]
mod c1133_negative_named_line_pair;
#[path = "grid/c1133_negative_named_line_pair_both_axes.rs"]
mod c1133_negative_named_line_pair_both_axes;
#[path = "grid/c1133_positive_named_line_pair.rs"]
mod c1133_positive_named_line_pair;
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
#[path = "grid/c114_absolute_auto_repeat_probes.rs"]
mod c114_absolute_auto_repeat_probes;
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
#[path = "grid/c114_grid_auto_repeat_intrinsic_wpt.rs"]
mod c114_grid_auto_repeat_intrinsic_wpt;
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
mod cyclic_percentage_auto_repeat_rows;
mod flex_items;
#[path = "grid/root_html_auto_repeat.rs"]
mod root_html_auto_repeat;
#[path = "grid/root_html_auto_row_stretch.rs"]
pub(super) mod root_html_auto_row_stretch;
#[path = "grid/root_html_column.rs"]
pub(crate) mod root_html_column;
#[path = "grid/root_html_direct_text_aspect_ratio.rs"]
mod root_html_direct_text_aspect_ratio;
#[path = "grid/root_html_fit_content_auto_rows.rs"]
mod root_html_fit_content_auto_rows;
#[path = "grid/root_html_fit_content_calc.rs"]
pub(crate) mod root_html_fit_content_calc;
#[path = "grid/root_html_minmax_calc_minimum.rs"]
pub(crate) mod root_html_minmax_calc_minimum;
pub(super) fn normalize_repeated_text_layout_frames(
    input: &LayoutInput,
    output: &mut crate::LayoutOutput,
) -> Result<(), LayoutError> {
    root_html_fit_content_auto_rows::normalize_repeated_text_layout_frames(input, output)
}
mod root_html_gap;
#[path = "grid/root_html_row.rs"]
pub(crate) mod root_html_row;

use crate::grid_placement::normalize_grid_layout;
use crate::{
    GridPlacementInput, LayoutBoxSizing, LayoutCssMath, LayoutCssMathProperty, LayoutCssMathValue,
    LayoutDimension, LayoutDisplay, LayoutError, LayoutInput, LayoutLengthPercentage,
    LayoutPosition, LayoutStyle, percentage_basis::DefiniteAxes,
};
pub(super) use root_html_gap::resolve_root_html_gap_px;
use root_html_gap::{
    track_extent as root_html_track_extent, validate_extent as validate_root_html_extent,
    validate_track_extent as validate_root_html_track_extent,
};

pub(crate) fn root_html_fit_content_min_max_content_auto_track_list_is_supported(
    tracks: &[GridTrackSize],
) -> bool {
    root_html_fit_content_auto_rows::supports_min_max_content_auto_track_list(tracks)
}

pub(crate) fn root_html_fit_content_intrinsic_auto_track_list_is_supported(
    tracks: &[GridTrackSize],
) -> bool {
    root_html_fit_content_auto_rows::supports_intrinsic_auto_track_list(tracks)
}

pub(crate) fn root_html_fit_content_text_span_topology_is_supported(
    input: &LayoutInput,
    items: &[NodeId],
) -> bool {
    root_html_fit_content_auto_rows::supports_span_topology(input, items)
}

pub(crate) fn root_html_direct_text_aspect_ratio_auto_min_height(
    input: &LayoutInput,
    item: NodeId,
    eligible_targets: &BTreeSet<NodeId>,
) -> Option<f32> {
    root_html_direct_text_aspect_ratio::auto_min_height_for_text_item(input, item, eligible_targets)
}

pub(crate) fn root_html_direct_text_aspect_ratio_auto_min_width_paragraph<'a>(
    input: &'a LayoutInput,
    item: NodeId,
    eligible_targets: &BTreeSet<NodeId>,
) -> Option<&'a crate::ParagraphInput> {
    root_html_direct_text_aspect_ratio::auto_min_width_paragraph_for_text_item(
        input,
        item,
        eligible_targets,
    )
}

pub(crate) fn root_html_direct_text_aspect_ratio_text_item_targets(
    input: &LayoutInput,
) -> BTreeSet<NodeId> {
    root_html_direct_text_aspect_ratio::text_item_targets(input)
}

/// Taffy Grid 코드가 축마다 내부적으로 허용하는 최대 track 수입니다.
/// Taffy가 넘친 template를 잘라 처리하므로 그 전에 명시적으로 거부합니다.
pub const GRID_MAX_TRACKS: usize = 10_000;
const MAX_GRID_LINE_METADATA_BYTES: usize = 1024 * 1024;
const MAX_EXPANDED_GRID_LINE_METADATA_BYTES: usize = 16 * 1024 * 1024;

/// Grid track의 length-percentage 값입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GridTrackLengthPercentage {
    LengthPx(f32),
    Percentage(f32),
    Calc(crate::LayoutCalcId),
}

/// `minmax()`의 최소 함수입니다. Flexible sizing function은 CSS 문법상 포함하지 않습니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GridTrackMinSizingFunction {
    LengthPx(f32),
    Percentage(f32),
    Calc(crate::LayoutCalcId),
    Auto,
    MinContent,
    MaxContent,
}

/// `minmax()`의 최대 함수입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GridTrackMaxSizingFunction {
    LengthPx(f32),
    Percentage(f32),
    Calc(crate::LayoutCalcId),
    Fraction(f32),
    Auto,
    MinContent,
    MaxContent,
}

/// 제한 Grid profile에서 사용하는 명시 track 크기입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GridTrackSize {
    LengthPx(f32),
    Percentage(f32),
    Fraction(f32),
    Calc(crate::LayoutCalcId),
    Auto,
    MinContent,
    MaxContent,
    MinMax {
        min: GridTrackMinSizingFunction,
        max: GridTrackMaxSizingFunction,
    },
    FitContent(GridTrackLengthPercentage),
}

/// CSS Grid auto-repeat의 `auto-fill`/`auto-fit` 방식입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GridAutoRepeatMode {
    AutoFill,
    AutoFit,
}

/// Explicit track 목록에서 auto-repeat fragment의 위치와 repetition 방식을 보존합니다.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GridAutoRepeat {
    pub mode: GridAutoRepeatMode,
    /// `columns` 또는 `rows`에서 반복 fragment가 시작하는 inclusive track index입니다.
    pub start: usize,
    /// `columns` 또는 `rows`에서 반복 fragment가 끝나는 exclusive track index입니다.
    pub end: usize,
    /// 반복 fragment의 track 경계 이름 그룹입니다. 비어 있지 않으면 반복 track 수보다 하나 큽니다.
    pub line_names: Vec<Vec<String>>,
}

/// Auto-repeat과 함께 Taffy로 전달하는 `grid-template-areas` 입력입니다.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct GridTemplateAreasInput {
    /// 모든 셀을 포함하는 authored template 행 수입니다.
    pub rows: u16,
    /// 모든 셀을 포함하는 authored template 열 수입니다.
    pub columns: u16,
    /// 이름이 있는 area의 0-based half-open rectangle 목록입니다.
    pub areas: Vec<GridTemplateAreaInput>,
}

/// Taffy Grid named resolver에 전달하는 하나의 area rectangle입니다.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GridTemplateAreaInput {
    pub name: String,
    pub row_start: u16,
    pub row_end: u16,
    pub column_start: u16,
    pub column_end: u16,
}

/// C11.4 Taffy 후보 trace에 기록되는 축입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LayoutGridTrackSizingAxis {
    Columns,
    Rows,
}

/// Grid item 하나에 대해 질의한 intrinsic 크기의 종류입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LayoutGridTrackSizingContributionKind {
    Minimum,
    MinContent,
    MaxContent,
}

/// Grid item의 minimum contribution을 계산할 때 선택한 규칙입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LayoutGridTrackSizingMinimumContributionSource {
    PreferredSize {
        clamped_by_min_or_max: bool,
        fixed_track_sum: Option<f64>,
        fixed_gutter_sum: Option<f64>,
        fixed_track_limit: Option<f64>,
    },
    SizingKeywordUsesMinContent,
    SpecifiedMinimum,
    OverflowAutomaticMinimum,
    AutomaticMinimum {
        spans_auto_min_track: bool,
        spans_multiple_tracks: bool,
        spans_flexible_max_track: bool,
        content_based: bool,
        is_compressible_replaced: bool,
        fixed_track_sum: Option<f64>,
        fixed_gutter_sum: Option<f64>,
        fixed_track_limit: Option<f64>,
    },
}

/// 한 축의 sizing pass에서 관찰한 item intrinsic-size contribution입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutGridTrackSizingContributionTrace {
    pub item: NodeId,
    pub kind: LayoutGridTrackSizingContributionKind,
    pub span: u16,
    pub crosses_flexible_track: bool,
    pub value: f32,
    pub minimum_source: Option<LayoutGridTrackSizingMinimumContributionSource>,
}

/// 후보 track-sizing algorithm 실행 중 기록한 단계입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LayoutGridTrackSizingStageKind {
    Initialize,
    IntrinsicItemBatch {
        span: u16,
        crosses_flexible_track: bool,
    },
    IntrinsicSizingComplete,
    MaximizeTracks,
    ExpandFlexibleTracks,
    StretchAutoTracks {
        applied: bool,
    },
    FixedTrackEarlyReturn,
}

/// 기록된 단계에서 internal track 또는 gutter 하나의 base size와 growth limit입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutGridTrackSizingTrackState {
    pub internal_index: u16,
    pub is_gutter: bool,
    pub is_collapsed: bool,
    pub base_size: f32,
    /// `None`은 후보 algorithm이 growth limit을 무한대로 보고했다는 뜻입니다.
    pub growth_limit: Option<f32>,
    pub infinitely_growable: bool,
}

#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LayoutGridTrackSizingFixturePhase {
    IntrinsicMaxContent,
    FinalDefinite,
}

/// Grid 한 축에서 한 단계의 snapshot입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutGridTrackSizingStageTrace {
    pub stage: LayoutGridTrackSizingStageKind,
    pub tracks: Vec<LayoutGridTrackSizingTrackState>,
}

/// 한 축에서 track-sizing algorithm을 실행한 기록입니다. sequence로 재실행을 구분합니다.
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutGridTrackSizingPassTrace {
    pub sequence: u16,
    pub axis: LayoutGridTrackSizingAxis,
    pub stages: Vec<LayoutGridTrackSizingStageTrace>,
    pub contributions: Vec<LayoutGridTrackSizingContributionTrace>,
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    pub fixture_phase: Option<LayoutGridTrackSizingFixturePhase>,
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    pub fixture_auto_repeat_count: Option<u16>,
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    pub auto_repeat_count: Option<u16>,
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    pub fixture_percentage_basis: Option<f32>,
}

/// opt-in `RuntimeBlockFlexGridTrackSizingV1` 후보가 기록한 진단 단계입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutGridTrackSizingTrace {
    pub node: NodeId,
    pub passes: Vec<LayoutGridTrackSizingPassTrace>,
    pub used_columns: LayoutGridTrackSizingResolvedAxis,
    pub used_rows: LayoutGridTrackSizingResolvedAxis,
    /// Fixture 전용 Root HTML Blink LayoutUnit 잔여 배분 기록입니다.
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    pub row_normalization_trace: Option<LayoutGridTrackSizingRowNormalizationTrace>,
}

/// Fixture-only breakdown of the residual allocation used to normalize repeated Root HTML rows.
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutGridTrackSizingRowNormalizationTrace {
    pub residual_rounding: String,
    /// Raw row total before auto-track stretch, rounded to LayoutUnits.
    pub target_total_units: i64,
    pub path: String,
    pub replay_units: Option<Vec<i64>>,
    pub fallback_units: Option<Vec<i64>>,
    pub residual_allocation: Option<LayoutGridTrackSizingResidualAllocationTrace>,
    pub residual_restoration: Option<LayoutGridTrackSizingResidualRestorationTrace>,
    /// Normalized row sizes before optional auto-track stretch.
    pub pre_stretch_units: Vec<i64>,
    /// Final row sizes after optional auto-track stretch; this sum may differ from the target.
    pub final_units: Vec<i64>,
    pub phase_replay: Vec<LayoutGridTrackSizingPhaseReplayTrace>,
}

/// Fixture-only inputs and decisions from Spinon's final LayoutUnit residual allocator.
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutGridTrackSizingResidualAllocationTrace {
    pub raw_total_bits: u64,
    pub floor_total_units: i64,
    /// Pre-stretch row total used by the residual allocator.
    pub target_total_units: i64,
    pub leftover_units: i64,
    pub rows: Vec<LayoutGridTrackSizingResidualAllocationRowTrace>,
    pub candidate_order: Vec<usize>,
    pub selected_rows: Vec<usize>,
    pub resulting_units: Vec<i64>,
}

/// Fixture-only per-row values used by Spinon's residual eligibility and sort decisions.
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutGridTrackSizingResidualAllocationRowTrace {
    pub row: usize,
    pub raw_size_bits: u32,
    pub floor_units: i64,
    pub fractional: bool,
    pub base_size_bits: Option<u32>,
    pub growth_limit_bits: Option<u32>,
    pub fit_content_limit_bits: Option<u32>,
    /// 진단에만 보존하는 원시 `f32` 성장 잠재량입니다.
    /// 정렬 키는 한도와 base를 각각 양자화한 `growth_potential_units`입니다.
    pub growth_potential_bits: Option<u32>,
    /// 잔여 후보 정렬에 사용하는 양자화된 LayoutUnit 키입니다.
    pub growth_potential_units: Option<i64>,
    pub auto_track: bool,
    pub eligible: bool,
    pub eligibility_reason: String,
}

/// Fixture-only record of the counterfactual fallback units restored over a replay.
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutGridTrackSizingResidualRestorationTrace {
    pub missing_units_before: i64,
    pub steps: Vec<LayoutGridTrackSizingResidualRestorationStepTrace>,
    pub result_units: Vec<i64>,
}

/// Fixture-only row decision made while restoring replay residuals from fallback output.
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutGridTrackSizingResidualRestorationStepTrace {
    pub row: usize,
    pub replay_units_before: i64,
    pub fallback_units: i64,
    pub available_units: i64,
    pub restored_units: i64,
    pub missing_units_after: i64,
}

/// Fixture 전용 span 묶음의 5개 intrinsic contribution phase 재실행 기록입니다.
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutGridTrackSizingPhaseReplayTrace {
    pub attempt_succeeded: bool,
    pub attempt_failure: Option<LayoutGridTrackSizingAttemptFailureTrace>,
    pub sync_growth_limits: bool,
    pub phase_succeeded: bool,
    pub failure_reason: Option<String>,
    pub failure_item: Option<NodeId>,
    pub span: u16,
    pub phase: String,
    pub tracks_before: Vec<LayoutGridTrackSizingPhaseTrackTrace>,
    pub contributions: Vec<LayoutGridTrackSizingPhaseContributionTrace>,
    pub tracks_after: Vec<LayoutGridTrackSizingPhaseTrackTrace>,
}

/// Fixture 전용 simulator attempt의 종료 경계와 비교한 1/64px 행 벡터입니다.
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutGridTrackSizingAttemptFailureTrace {
    pub boundary: String,
    pub span: Option<u16>,
    pub reason: String,
    pub replay_track_base_units: Vec<i64>,
    pub taffy_track_base_units: Option<Vec<i64>>,
}

/// Fixture 전용 phase 재실행에서 track 하나의 정확한 LayoutUnit 상태입니다.
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutGridTrackSizingPhaseTrackTrace {
    pub index: usize,
    pub base_units: i64,
    pub growth_limit_units: Option<i64>,
    pub infinitely_growable: bool,
    pub intrinsic_minimum: bool,
    pub min_content_minimum: bool,
    pub max_content_minimum: bool,
    pub intrinsic_maximum: bool,
    pub max_content_alike_maximum: bool,
    pub fit_content_limit_units: Option<i64>,
}

/// 한 phase에서 item별 후보 순서, 배분량, 잔여 공간입니다.
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutGridTrackSizingPhaseContributionTrace {
    pub item: NodeId,
    pub value_units: Option<i64>,
    pub covered_rows: Vec<usize>,
    pub affected_rows: Vec<usize>,
    pub skip_reason: Option<String>,
    pub spanned_units: i64,
    pub remaining_before_shares: i64,
    pub initial_candidate_order: Vec<(usize, Option<i64>)>,
    pub initial_share_potentials: Vec<(usize, Option<i64>)>,
    pub initial_share_steps: Vec<LayoutGridTrackSizingShareStepTrace>,
    pub initial_shares: Vec<i64>,
    pub remaining_after_initial_shares: i64,
    pub beyond_candidate_order: Vec<(usize, Option<i64>)>,
    pub beyond_share_potentials: Vec<(usize, Option<i64>)>,
    pub beyond_share_steps: Vec<LayoutGridTrackSizingShareStepTrace>,
    pub beyond_shares: Vec<i64>,
    pub remaining_after_beyond_shares: i64,
}

/// Fixture 전용 greedy share loop의 한 track별 판정과 잔여량 snapshot입니다.
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutGridTrackSizingShareStepTrace {
    pub order_position: usize,
    pub track_index: usize,
    pub potential_units: Option<i64>,
    pub eligible: bool,
    pub eligible_count_before: usize,
    pub share_ratio_sum_before: usize,
    pub remaining_before_units: i64,
    pub share_units: i64,
    pub remaining_after_units: i64,
    pub disposition: String,
}

/// Layout 완료 후의 resolved track list와 explicit/implicit track 경계입니다.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LayoutGridTrackSizingResolvedAxis {
    pub used_track_list: String,
    pub explicit_track_count: u16,
    pub negative_implicit_track_count: u16,
    pub positive_implicit_track_count: u16,
    pub collapsed_track_indices: Vec<usize>,
}

/// CSS Grid auto-placement 방향입니다. C11.1은 기본 row만 계산합니다.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum GridAutoFlow {
    #[default]
    Row,
    Column,
    RowDense,
    ColumnDense,
}

/// Grid container가 사용하는 item placement 계약입니다.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum GridPlacementMode {
    /// C11.1의 all-auto 또는 기존 explicit-only 분류를 사용합니다.
    #[default]
    Existing,
    /// C11.2.1의 모든 visible item이 definite placement여야 합니다.
    ExplicitOnly,
    /// C11.2.2의 row sparse auto-placement와 양의 implicit row를 계산합니다.
    SparseRow,
    /// 제한 Root HTML 경로의 bounded explicit minmax track, implicit rows와 기본 row auto-placement입니다.
    RootHtmlImplicitRowsV1,
    /// 제한 Root HTML 경로의 explicit-cell sparse column auto-placement입니다.
    RootHtmlColumnFlowV1,
    /// 제한 Root HTML Grid item alignment 경로에서 fixed tracks와 auto-sized empty items를 다룹니다.
    RootHtmlGridItemSelfAlignmentV1,
    /// 기본 Root HTML direct-text aspect-ratio의 고정 두 항목·두 열·단일 auto row 장면입니다.
    RootHtmlDirectTextAspectRatioV1,
    /// 제한 Root HTML 경로의 fixed-px dense row/column auto-placement입니다.
    RootHtmlDenseAutoPlacementV1,
    /// 제한 Root HTML 경로에서 한 축만 고정된 item의 sparse row auto-placement입니다.
    RootHtmlOneAxisAutoPlacementV1,
    /// 제한 Root HTML 경로에서 fully definite item과 같은 축 one-axis item을 함께 배치합니다.
    RootHtmlMixedExplicitOneAxisAutoPlacementV1,
    /// 제한 Root HTML 경로에서 row-locked와 column-locked item을 sparse row flow로 함께 배치합니다.
    RootHtmlMixedCrossAxisAutoPlacementV1,
    /// 제한 Root HTML 경로에서 row-locked와 column-locked item을 sparse column flow로 함께 배치합니다.
    RootHtmlMixedCrossAxisColumnAutoPlacementV1,
    /// 제한 Root HTML 경로에서 finite non-negative px/percentage `fit-content()` explicit track을 sizing합니다.
    RootHtmlFitContentV1,
    /// 제한 Root HTML 경로에서 finite non-negative px/percentage `fit-content()` track-size list implicit rows를 sizing합니다.
    RootHtmlFitContentAutoRowsV1,
    /// 기본 Root HTML 경로에서 제한된 explicit intrinsic tracks와 row-sparse placement를 sizing합니다.
    RootHtmlIntrinsicTrackSizingV1,
    /// 기본 Root HTML 경로의 고정 shape implicit auto rows에서 stretch와 content alignment를 계산합니다.
    RootHtmlAutoRowStretchV1,
    /// 기본 Root HTML 경로에서 한 축의 제한 auto-repeat과 기본 auto-placement만 sizing합니다.
    RootHtmlAutoRepeatV1,
    /// C11.2.3의 row/column sparse·dense 자동 배치와 양의 implicit track을 계산합니다.
    DenseAutoPlacement,
    /// C11.3 template profile은 dense 배치를 유지하고 definite item의 auto 크기를 허용합니다.
    TemplateGrid,
    /// C11.3.3 opt-in 경로의 explicit placement와 positive trailing implicit tracks입니다. Area 경로는 typed sizing을 허용합니다.
    TemplateGridImplicitTracks,
    /// C11.3.3의 고정 크기 item에서 positive trailing named start + auto end의 auto implicit track sizing을 허용합니다.
    TemplateGridPositiveNamedLineAutoImplicitTracks,
    /// C11.3.3의 단일 고정 크기 item에서 양 끝 positive trailing implicit named line pair의 auto sizing을 허용합니다.
    TemplateGridPositiveNamedLinePairAutoImplicitTracks,
    /// C11.3.3의 단일 고정 크기 item에서 양 끝 negative leading implicit named line pair의 auto sizing을 허용합니다.
    TemplateGridNegativeNamedLinePairAutoImplicitTracks,
    /// C11.3.3의 단일 고정 크기 item에서 양 축의 negative leading implicit named line pair를 함께 sizing합니다.
    TemplateGridNegativeNamedLinePairAutoImplicitTracksBothAxes,
    /// C11.3.3 named-line opt-in의 signed leading/trailing fixed implicit tracks입니다.
    TemplateGridSignedImplicitTracks,
    /// C11.4 intrinsic track sizing 후보 profile입니다.
    TrackSizing,
}

impl GridPlacementMode {
    pub(crate) const fn is_root_html_intrinsic_track_sizing(self) -> bool {
        matches!(
            self,
            Self::RootHtmlIntrinsicTrackSizingV1 | Self::RootHtmlAutoRowStretchV1
        )
    }
}

/// 제한 profile에서 허용하는 implicit track sizing 입력입니다.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum GridAutoTrackSize {
    /// 기본 `auto` track입니다. C11.3.3 area-backed/명시 허용 named-line trailing tracks와 C11.4 TrackSizing에서 sizing합니다.
    #[default]
    Auto,
    /// 모든 implicit track에 반복할 하나의 고정 CSS px track입니다.
    LengthPx(f32),
    /// C11.4 TrackSizing profile과 area-backed C11.3.3 후보에서 track pattern으로 사용합니다. C11.3.3 후보는 area 뒤의 positive tracks에만 적용되며 signed leading 동작은 기존 계약을 유지합니다.
    TrackList(Vec<GridTrackSize>),
}

/// 제한 profile에서 허용하는 implicit row sizing 입력입니다.
pub type GridAutoRows = GridAutoTrackSize;

/// 제한 profile에서 허용하는 implicit column sizing 입력입니다.
pub type GridAutoColumns = GridAutoTrackSize;

/// 동일 revision의 계산된 Grid container 입력입니다.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GridContainerInput {
    /// Auto-repeat이 있으면 반복 fragment를 authored 순서로 한 번 포함하는 explicit track 목록입니다.
    pub columns: Vec<GridTrackSize>,
    /// Auto-repeat이 있으면 반복 fragment를 authored 순서로 한 번 포함하는 explicit track 목록입니다.
    pub rows: Vec<GridTrackSize>,
    /// C11.4 제한 profile에서 반복할 columns fragment와 방식입니다.
    pub columns_auto_repeat: Option<GridAutoRepeat>,
    /// C11.4 제한 profile에서 반복할 rows fragment와 방식입니다.
    pub rows_auto_repeat: Option<GridAutoRepeat>,
    /// 일반 축에서는 track 경계 이름이고, auto-repeat 축에서는 template component 경계 이름입니다.
    pub columns_line_names: Vec<Vec<String>>,
    /// 일반 축에서는 track 경계 이름이고, auto-repeat 축에서는 template component 경계 이름입니다.
    pub rows_line_names: Vec<Vec<String>>,
    /// 제한 TemplateGrid 또는 TrackSizing+auto-repeat의 `grid-template-areas`입니다.
    pub template_areas: Option<GridTemplateAreasInput>,
    /// Grid item의 inline 축 기본 정렬입니다.
    pub justify_items: crate::LayoutAlignItems,
    pub auto_flow: GridAutoFlow,
    pub auto_rows: GridAutoRows,
    pub auto_columns: GridAutoColumns,
    pub placement_mode: GridPlacementMode,
    /// 제한 Grid fixture나 Root HTML 반복 intrinsic auto-row의 양자화 보정에 track-sizing trace를 사용합니다.
    /// 기본값은 꺼져 있으며 해당 좁은 경로 외에는 제품 layout 비용을 추가하지 않습니다.
    pub track_sizing_trace_enabled: bool,
}

fn is_root_html_auto_track_list(tracks: &[GridTrackSize]) -> bool {
    !tracks.is_empty()
        && tracks.iter().all(|track| {
            matches!(
                track,
                GridTrackSize::LengthPx(_)
                    | GridTrackSize::Percentage(_)
                    | GridTrackSize::Fraction(_)
                    | GridTrackSize::Calc(_)
            )
        })
}

fn has_relative_auto_rows(auto_rows: &GridAutoRows) -> bool {
    matches!(auto_rows, GridAutoRows::TrackList(tracks) if tracks.iter().any(|track| matches!(track, GridTrackSize::Percentage(_) | GridTrackSize::Fraction(_) | GridTrackSize::Calc(_))))
}

pub(super) fn validate_grid_layout(
    input: &LayoutInput,
    index: &BTreeMap<NodeId, usize>,
    definite_axes: &BTreeMap<NodeId, DefiniteAxes>,
    intrinsic: crate::intrinsic_size::IntrinsicInputs<'_>,
) -> Result<(), LayoutError> {
    let css_math_by_id = if input.grid_containers.iter().any(|(grid_node, container)| {
        (matches!(
            container.placement_mode,
            GridPlacementMode::RootHtmlColumnFlowV1
                | GridPlacementMode::RootHtmlMixedCrossAxisColumnAutoPlacementV1
        ) && root_html_column::has_calc_auto_columns(&container.auto_columns))
            || (container.placement_mode == GridPlacementMode::RootHtmlImplicitRowsV1
                && root_html_row::has_calc_auto_rows(&container.auto_rows))
            || (matches!(
                container.placement_mode,
                GridPlacementMode::RootHtmlAutoRowStretchV1
                    | GridPlacementMode::RootHtmlGridItemSelfAlignmentV1
            ) && index
                .get(grid_node)
                .and_then(|&i| input.nodes.get(i))
                .is_some_and(|node| {
                    let gap = node.style.gap;
                    matches!(gap.row, LayoutLengthPercentage::Calc(_))
                        || (container.placement_mode
                            == GridPlacementMode::RootHtmlGridItemSelfAlignmentV1
                            && matches!(gap.column, LayoutLengthPercentage::Calc(_)))
                }))
            || root_html_fit_content_calc::has_calc_tracks(&container.columns, &container.rows)
            || root_html_minmax_calc_minimum::has_calc_minimum_tracks(
                &container.columns,
                &container.rows,
            )
    }) {
        root_html_column::index_css_math(&input.css_math)?
    } else {
        BTreeMap::new()
    };
    for &id in input.grid_containers.keys() {
        if !index.contains_key(&id) {
            return Err(LayoutError::UnknownGridContainer(id));
        }
        if input.nodes[index[&id]].style.display != LayoutDisplay::Grid {
            return Err(LayoutError::UnexpectedGridContainer(id));
        }
    }
    for &id in input.grid_items.keys() {
        if !index.contains_key(&id) {
            return Err(LayoutError::UnknownGridItem(id));
        }
    }

    for (&id, container) in &input.grid_containers {
        if root_html_fit_content_calc::has_calc_tracks(&container.columns, &container.rows) {
            root_html_fit_content_calc::validate_scene(
                input,
                index,
                id,
                container,
                &css_math_by_id,
            )?;
        }
        if container.placement_mode == GridPlacementMode::RootHtmlIntrinsicTrackSizingV1
            && root_html_minmax_calc_minimum::has_calc_minimum_tracks(
                &container.columns,
                &container.rows,
            )
        {
            root_html_minmax_calc_minimum::validate_scene(
                input,
                index,
                id,
                container,
                &css_math_by_id,
            )?;
        }
        if container.placement_mode == GridPlacementMode::RootHtmlGridItemSelfAlignmentV1 {
            let node = &input.nodes[index[&id]];
            if !root_html_auto_stretch_grid_is_supported(input, node, container) {
                return Err(LayoutError::UnsupportedGridContainerStyle {
                    node: id,
                    property: "C11.5 fixed-track auto-size/stretch contract",
                });
            }
            let style = &node.style;
            if style.gap != crate::LayoutGap::default() {
                root_html_gap::validate_alignment_gap(
                    id,
                    LayoutCssMathProperty::RowGap,
                    "grid-template-rows",
                    &container.rows,
                    style.gap.row,
                    &css_math_by_id,
                )?;
                root_html_gap::validate_alignment_gap(
                    id,
                    LayoutCssMathProperty::ColumnGap,
                    "grid-template-columns",
                    &container.columns,
                    style.gap.column,
                    &css_math_by_id,
                )?;
            }
        }
        if container.placement_mode == GridPlacementMode::RootHtmlDirectTextAspectRatioV1
            && !root_html_direct_text_aspect_ratio::is_supported(
                input,
                &input.nodes[index[&id]],
                container,
            )
        {
            return Err(LayoutError::UnsupportedGridContainerStyle {
                node: id,
                property: "C11.1 Root HTML direct-text aspect-ratio contract",
            });
        }
        if container.placement_mode == GridPlacementMode::RootHtmlImplicitRowsV1 {
            validate_root_html_implicit_rows_contract(id, container, &css_math_by_id)?;
        }
        if container
            .placement_mode
            .is_root_html_intrinsic_track_sizing()
        {
            validate_root_html_intrinsic_tracks_contract(
                input,
                index,
                id,
                input.nodes[index[&id]].style,
                container,
                &css_math_by_id,
            )?;
        }
        if container.placement_mode == GridPlacementMode::RootHtmlFitContentAutoRowsV1
            && !matches!(&container.auto_rows, GridAutoRows::Auto)
        {
            root_html_fit_content_auto_rows::validate_root_html_fit_content_auto_rows_contract(
                input,
                index,
                id,
                input.nodes[index[&id]].style,
                container,
            )?;
        }
        if container.placement_mode == GridPlacementMode::RootHtmlAutoRepeatV1 {
            root_html_auto_repeat::validate_root_html_auto_repeat_contract(
                id,
                input.nodes[index[&id]].style,
                container,
            )?;
        }
        if matches!(
            container.placement_mode,
            GridPlacementMode::RootHtmlColumnFlowV1
                | GridPlacementMode::RootHtmlMixedCrossAxisColumnAutoPlacementV1
        ) {
            validate_root_html_column_flow_contract(id, container, &css_math_by_id)?;
        }
        validate_template_areas(id, container)?;
        if matches!(
            container.placement_mode,
            GridPlacementMode::TemplateGridPositiveNamedLinePairAutoImplicitTracks
                | GridPlacementMode::TemplateGridNegativeNamedLinePairAutoImplicitTracks
                | GridPlacementMode::TemplateGridNegativeNamedLinePairAutoImplicitTracksBothAxes
        ) && container.template_areas.is_some()
        {
            return Err(LayoutError::InvalidGridPlacement {
                node: id,
                property: "grid-template-areas",
                reason: "named-line pair auto implicit sizing does not accept template areas",
            });
        }
        let template_area_track_sizing = container.template_areas.is_some()
            && matches!(
                container.placement_mode,
                GridPlacementMode::TemplateGrid
                    | GridPlacementMode::TemplateGridImplicitTracks
                    | GridPlacementMode::RootHtmlIntrinsicTrackSizingV1
                    | GridPlacementMode::RootHtmlAutoRowStretchV1
            );
        if template_area_track_sizing && (container.rows.is_empty() || container.columns.is_empty())
        {
            return Err(LayoutError::InvalidGridTrackList {
                node: id,
                property: if container.columns.is_empty() {
                    "grid-template-columns"
                } else {
                    "grid-template-rows"
                },
            });
        }
        match (container.placement_mode, &container.auto_rows) {
            (GridPlacementMode::TrackSizing, _) => {}
            (GridPlacementMode::RootHtmlAutoRepeatV1, GridAutoRows::Auto) => {}
            (GridPlacementMode::RootHtmlFitContentAutoRowsV1, GridAutoRows::TrackList(tracks))
                if root_html_fit_content_auto_rows::supports_track_list(tracks) => {}
            (GridPlacementMode::RootHtmlIntrinsicTrackSizingV1, GridAutoRows::Auto) => {}
            (GridPlacementMode::RootHtmlAutoRowStretchV1, GridAutoRows::Auto) => {}
            (
                GridPlacementMode::RootHtmlIntrinsicTrackSizingV1,
                GridAutoRows::TrackList(tracks),
            ) if matches!(
                tracks.as_slice(),
                [GridTrackSize::MinContent | GridTrackSize::MaxContent]
            ) => {}
            (GridPlacementMode::RootHtmlIntrinsicTrackSizingV1, _) => {
                return Err(LayoutError::UnsupportedGridAutoRows {
                    node: id,
                    reason: "Root HTML intrinsic explicit tracks require auto grid-auto-rows",
                });
            }
            (GridPlacementMode::RootHtmlImplicitRowsV1, GridAutoRows::Auto) => {}
            (GridPlacementMode::RootHtmlImplicitRowsV1, GridAutoRows::LengthPx(_)) => {}
            (GridPlacementMode::RootHtmlImplicitRowsV1, GridAutoRows::TrackList(tracks))
                if is_root_html_auto_track_list(tracks) => {}
            (GridPlacementMode::RootHtmlImplicitRowsV1, _) => {
                return Err(LayoutError::UnsupportedGridAutoRows {
                    node: id,
                    reason: "Root HTML implicit row mode requires direct px/percentage/fraction grid-auto-rows values",
                });
            }
            (GridPlacementMode::TemplateGridImplicitTracks, GridAutoRows::Auto)
                if container.template_areas.is_some() => {}
            (
                GridPlacementMode::TemplateGridPositiveNamedLineAutoImplicitTracks,
                GridAutoRows::Auto,
            ) => {}
            (
                GridPlacementMode::TemplateGridPositiveNamedLinePairAutoImplicitTracks,
                GridAutoRows::Auto,
            ) => {}
            (
                GridPlacementMode::TemplateGridNegativeNamedLinePairAutoImplicitTracks,
                GridAutoRows::Auto,
            ) => {}
            (
                GridPlacementMode::TemplateGridNegativeNamedLinePairAutoImplicitTracksBothAxes,
                GridAutoRows::Auto,
            ) => {}
            (GridPlacementMode::TemplateGridSignedImplicitTracks, GridAutoRows::Auto) => {
                return Err(LayoutError::UnsupportedGridAutoRows {
                    node: id,
                    reason: "C11.3.3 signed implicit named-line mode requires fixed px grid-auto-rows",
                });
            }
            (
                GridPlacementMode::TemplateGridImplicitTracks
                | GridPlacementMode::TemplateGridPositiveNamedLineAutoImplicitTracks
                | GridPlacementMode::TemplateGridPositiveNamedLinePairAutoImplicitTracks
                | GridPlacementMode::TemplateGridNegativeNamedLinePairAutoImplicitTracks
                | GridPlacementMode::TemplateGridNegativeNamedLinePairAutoImplicitTracksBothAxes
                | GridPlacementMode::TemplateGridSignedImplicitTracks,
                GridAutoRows::TrackList(tracks),
            ) if !tracks.is_empty()
                && tracks
                    .iter()
                    .all(|track| matches!(track, GridTrackSize::LengthPx(_))) => {}
            (GridPlacementMode::TemplateGridImplicitTracks, GridAutoRows::TrackList(tracks))
                if container.template_areas.is_some() && !tracks.is_empty() => {}
            (GridPlacementMode::TemplateGrid, GridAutoRows::TrackList(tracks))
                if container.template_areas.is_some() && !tracks.is_empty() => {}
            (
                GridPlacementMode::SparseRow
                | GridPlacementMode::RootHtmlDenseAutoPlacementV1
                | GridPlacementMode::RootHtmlOneAxisAutoPlacementV1
                | GridPlacementMode::RootHtmlMixedExplicitOneAxisAutoPlacementV1
                | GridPlacementMode::RootHtmlMixedCrossAxisAutoPlacementV1
                | GridPlacementMode::DenseAutoPlacement
                | GridPlacementMode::TemplateGrid
                | GridPlacementMode::TemplateGridImplicitTracks
                | GridPlacementMode::TemplateGridPositiveNamedLineAutoImplicitTracks
                | GridPlacementMode::TemplateGridPositiveNamedLinePairAutoImplicitTracks
                | GridPlacementMode::TemplateGridNegativeNamedLinePairAutoImplicitTracks
                | GridPlacementMode::TemplateGridNegativeNamedLinePairAutoImplicitTracksBothAxes
                | GridPlacementMode::TemplateGridSignedImplicitTracks,
                GridAutoRows::Auto | GridAutoRows::LengthPx(_),
            )
            | (_, GridAutoRows::Auto) => {}
            (_, GridAutoRows::LengthPx(_)) | (_, GridAutoRows::TrackList(_)) => {
                return Err(LayoutError::UnsupportedGridAutoRows {
                    node: id,
                    reason: "grid-auto-rows는 자동 배치 profile에서만 사용할 수 있습니다",
                });
            }
        }
        match (container.placement_mode, &container.auto_columns) {
            (GridPlacementMode::TrackSizing, _) => {}
            (GridPlacementMode::RootHtmlAutoRepeatV1, GridAutoColumns::Auto) => {}
            (GridPlacementMode::RootHtmlIntrinsicTrackSizingV1, GridAutoColumns::Auto) => {}
            (GridPlacementMode::RootHtmlAutoRowStretchV1, GridAutoColumns::Auto) => {}
            (GridPlacementMode::RootHtmlIntrinsicTrackSizingV1, _) => {
                return Err(LayoutError::UnsupportedGridAutoColumns {
                    node: id,
                    reason: "Root HTML intrinsic explicit tracks require auto grid-auto-columns",
                });
            }
            (GridPlacementMode::TemplateGridImplicitTracks, GridAutoColumns::Auto)
                if container.template_areas.is_some() => {}
            (
                GridPlacementMode::TemplateGridPositiveNamedLineAutoImplicitTracks,
                GridAutoColumns::Auto,
            ) => {}
            (
                GridPlacementMode::TemplateGridPositiveNamedLinePairAutoImplicitTracks,
                GridAutoColumns::Auto,
            ) => {}
            (
                GridPlacementMode::TemplateGridNegativeNamedLinePairAutoImplicitTracks,
                GridAutoColumns::Auto,
            ) => {}
            (
                GridPlacementMode::TemplateGridNegativeNamedLinePairAutoImplicitTracksBothAxes,
                GridAutoColumns::Auto,
            ) => {}
            (GridPlacementMode::TemplateGridSignedImplicitTracks, GridAutoColumns::Auto) => {
                return Err(LayoutError::UnsupportedGridAutoColumns {
                    node: id,
                    reason: "C11.3.3 signed implicit named-line mode requires fixed px grid-auto-columns",
                });
            }
            (
                GridPlacementMode::RootHtmlColumnFlowV1
                | GridPlacementMode::TemplateGridImplicitTracks
                | GridPlacementMode::TemplateGridPositiveNamedLineAutoImplicitTracks
                | GridPlacementMode::TemplateGridPositiveNamedLinePairAutoImplicitTracks
                | GridPlacementMode::TemplateGridNegativeNamedLinePairAutoImplicitTracks
                | GridPlacementMode::TemplateGridNegativeNamedLinePairAutoImplicitTracksBothAxes
                | GridPlacementMode::TemplateGridSignedImplicitTracks,
                GridAutoColumns::TrackList(tracks),
            ) if !tracks.is_empty()
                && tracks
                    .iter()
                    .all(|track| matches!(track, GridTrackSize::LengthPx(_))) => {}
            (GridPlacementMode::RootHtmlColumnFlowV1, GridAutoColumns::TrackList(tracks))
                if !tracks.is_empty()
                    && tracks.iter().all(|track| {
                        matches!(
                            track,
                            GridTrackSize::LengthPx(value)
                                | GridTrackSize::Percentage(value)
                                | GridTrackSize::Fraction(value)
                                if value.is_finite() && *value >= 0.0
                        ) || matches!(track, GridTrackSize::Calc(_))
                    }) => {}
            (GridPlacementMode::TemplateGridImplicitTracks, GridAutoColumns::TrackList(tracks))
                if container.template_areas.is_some() && !tracks.is_empty() => {}
            (GridPlacementMode::TemplateGrid, GridAutoColumns::TrackList(tracks))
                if container.template_areas.is_some() && !tracks.is_empty() => {}
            (
                GridPlacementMode::DenseAutoPlacement
                | GridPlacementMode::RootHtmlDenseAutoPlacementV1
                | GridPlacementMode::RootHtmlOneAxisAutoPlacementV1
                | GridPlacementMode::RootHtmlMixedExplicitOneAxisAutoPlacementV1
                | GridPlacementMode::RootHtmlMixedCrossAxisAutoPlacementV1
                | GridPlacementMode::RootHtmlColumnFlowV1
                | GridPlacementMode::TemplateGrid
                | GridPlacementMode::TemplateGridImplicitTracks
                | GridPlacementMode::TemplateGridPositiveNamedLineAutoImplicitTracks
                | GridPlacementMode::TemplateGridPositiveNamedLinePairAutoImplicitTracks
                | GridPlacementMode::TemplateGridNegativeNamedLinePairAutoImplicitTracks
                | GridPlacementMode::TemplateGridNegativeNamedLinePairAutoImplicitTracksBothAxes
                | GridPlacementMode::TemplateGridSignedImplicitTracks,
                GridAutoColumns::Auto | GridAutoColumns::LengthPx(_),
            )
            | (_, GridAutoColumns::Auto) => {}
            (_, GridAutoColumns::LengthPx(_)) | (_, GridAutoColumns::TrackList(_)) => {
                return Err(LayoutError::UnsupportedGridAutoColumns {
                    node: id,
                    reason: "grid-auto-columns는 C11.2.3 profile에서만 사용할 수 있습니다",
                });
            }
        }
        if let GridAutoRows::LengthPx(value) = &container.auto_rows
            && (!value.is_finite() || *value < 0.0)
        {
            return Err(LayoutError::InvalidGridTrack {
                node: id,
                property: "grid-auto-rows",
            });
        }
        if let GridAutoColumns::LengthPx(value) = &container.auto_columns
            && (!value.is_finite() || *value < 0.0)
        {
            return Err(LayoutError::InvalidGridTrack {
                node: id,
                property: "grid-auto-columns",
            });
        }
        if let GridAutoRows::TrackList(tracks) = &container.auto_rows {
            if tracks.is_empty() {
                return Err(LayoutError::InvalidGridTrackList {
                    node: id,
                    property: "grid-auto-rows",
                });
            }
            if container.placement_mode != GridPlacementMode::RootHtmlImplicitRowsV1 {
                let root_html_intrinsic_auto_rows = container
                    .placement_mode
                    .is_root_html_intrinsic_track_sizing()
                    && matches!(
                        tracks.as_slice(),
                        [GridTrackSize::MinContent | GridTrackSize::MaxContent]
                    );
                let root_html_fit_content_intrinsic_auto_rows = container.placement_mode
                    == GridPlacementMode::RootHtmlFitContentAutoRowsV1
                    && root_html_fit_content_auto_rows::supports_intrinsic_auto_track_list(tracks);
                validate_tracks(
                    id,
                    "grid-auto-rows",
                    tracks,
                    template_area_track_sizing
                        || container.placement_mode == GridPlacementMode::TrackSizing
                        || root_html_intrinsic_auto_rows
                        || root_html_fit_content_intrinsic_auto_rows,
                    container.placement_mode == GridPlacementMode::RootHtmlFitContentAutoRowsV1,
                    false,
                    container.placement_mode == GridPlacementMode::RootHtmlFitContentAutoRowsV1,
                )?;
            }
        }
        if let GridAutoColumns::TrackList(tracks) = &container.auto_columns {
            if tracks.is_empty() {
                return Err(LayoutError::InvalidGridTrackList {
                    node: id,
                    property: "grid-auto-columns",
                });
            }
            validate_tracks(
                id,
                "grid-auto-columns",
                tracks,
                template_area_track_sizing
                    || container.placement_mode == GridPlacementMode::TrackSizing
                    || container.placement_mode == GridPlacementMode::RootHtmlColumnFlowV1,
                false,
                false,
                false,
            )?;
        }
        validate_grid_line_metadata(id, container, input, index)?;
    }

    let normalized_grid = normalize_grid_layout(input, index)?;

    let mut parent_by_child = BTreeMap::new();
    for node in &input.nodes {
        for &child in &node.children {
            parent_by_child.insert(child, node.id);
        }
    }
    for &id in input.grid_items.keys() {
        let parent = parent_by_child.get(&id).copied();
        if !parent
            .is_some_and(|parent| input.nodes[index[&parent]].style.display == LayoutDisplay::Grid)
        {
            return Err(LayoutError::UnexpectedGridItem(id));
        }
    }

    let mut hidden = BTreeMap::new();
    let mut flex_descendants = BTreeSet::new();
    let mut pending = vec![(input.root, false, false)];
    while let Some((id, parent_hidden, in_flex)) = pending.pop() {
        let node = &input.nodes[index[&id]];
        let subtree_hidden = parent_hidden || node.style.display == LayoutDisplay::None;
        hidden.insert(id, subtree_hidden);
        let in_flex = in_flex
            && !input.positioning.get(&id).is_some_and(|position| {
                matches!(
                    position.position,
                    crate::LayoutPosition::Absolute | crate::LayoutPosition::Fixed
                )
            });
        if in_flex && node.style.display == LayoutDisplay::Grid {
            flex_descendants.insert(id);
        }
        let in_flex = node.style.display == LayoutDisplay::Flex
            || (in_flex
                && matches!(
                    node.style.display,
                    LayoutDisplay::Block | LayoutDisplay::FlowRoot
                ));
        pending.extend(
            node.children
                .iter()
                .rev()
                .copied()
                .map(|child| (child, subtree_hidden, in_flex)),
        );
    }

    for node in &input.nodes {
        if node.style.display != LayoutDisplay::Grid || hidden[&node.id] {
            continue;
        }
        let Some(container) = input.grid_containers.get(&node.id) else {
            return Err(LayoutError::MissingGridContainer(node.id));
        };
        let visible_items = node.children.iter().filter(|child| !hidden[child]).count();
        if container.placement_mode == GridPlacementMode::RootHtmlAutoRepeatV1 {
            root_html_auto_repeat::validate_root_html_auto_repeat_items(
                input, index, node, &hidden,
            )?;
        }
        if container.placement_mode == GridPlacementMode::RootHtmlImplicitRowsV1 {
            let required_rows = visible_items
                .div_ceil(container.columns.len())
                .max(container.rows.len());
            validate_root_html_implicit_rows_container_style(
                node.id,
                node.style,
                container,
                required_rows,
                &input.css_math,
                &css_math_by_id,
            )?;
        }
        if matches!(
            container.placement_mode,
            GridPlacementMode::RootHtmlColumnFlowV1
                | GridPlacementMode::RootHtmlMixedCrossAxisColumnAutoPlacementV1
        ) {
            validate_root_html_column_flow_container_style(
                node.id,
                node.style,
                container,
                visible_items,
                &input.css_math,
                &css_math_by_id,
            )?;
        }
        let template_area_track_sizing = container.template_areas.is_some()
            && matches!(
                container.placement_mode,
                GridPlacementMode::TemplateGrid
                    | GridPlacementMode::TemplateGridImplicitTracks
                    | GridPlacementMode::RootHtmlIntrinsicTrackSizingV1
                    | GridPlacementMode::RootHtmlAutoRowStretchV1
            );
        let flex_grid =
            flex_descendants.contains(&node.id) && container.supports_flex_baselines(node.style);
        let allow_intrinsic_tracks = matches!(
            container.placement_mode,
            GridPlacementMode::TrackSizing
                | GridPlacementMode::RootHtmlDirectTextAspectRatioV1
                | GridPlacementMode::RootHtmlIntrinsicTrackSizingV1
                | GridPlacementMode::RootHtmlAutoRowStretchV1
        ) || template_area_track_sizing;
        let allow_root_html_auto_repeat_tracks =
            container.placement_mode == GridPlacementMode::RootHtmlAutoRepeatV1;
        let allow_root_html_fit_content = container.placement_mode
            == GridPlacementMode::RootHtmlFitContentV1
            || root_html_fit_content_calc::is_intrinsic_column_auto_row_shape(container);
        let allow_template_area_auto_track = container.placement_mode
            == GridPlacementMode::TemplateGrid
            && container.template_areas.is_some();
        validate_tracks(
            node.id,
            "grid-template-columns",
            &container.columns,
            allow_intrinsic_tracks || flex_grid,
            allow_template_area_auto_track,
            container.placement_mode == GridPlacementMode::RootHtmlImplicitRowsV1
                || allow_root_html_auto_repeat_tracks,
            allow_root_html_fit_content,
        )?;
        validate_tracks(
            node.id,
            "grid-template-rows",
            &container.rows,
            allow_intrinsic_tracks || flex_grid,
            allow_template_area_auto_track,
            container.placement_mode == GridPlacementMode::RootHtmlImplicitRowsV1
                || allow_root_html_auto_repeat_tracks,
            allow_root_html_fit_content,
        )?;
        if container.columns_auto_repeat.is_some() || container.rows_auto_repeat.is_some() {
            if !matches!(
                container.placement_mode,
                GridPlacementMode::TrackSizing | GridPlacementMode::RootHtmlAutoRepeatV1
            ) {
                return Err(LayoutError::InvalidGridTrackList {
                    node: node.id,
                    property: if container.columns_auto_repeat.is_some() {
                        "grid-template-columns"
                    } else {
                        "grid-template-rows"
                    },
                });
            }
            validate_auto_repeat_axis(
                node.id,
                "grid-template-columns",
                &container.columns,
                &container.columns_line_names,
                container.columns_auto_repeat.as_ref(),
                AutoRepeatAxisContext {
                    style: &node.style,
                    percentage_basis_is_definite: definite_axes
                        .get(&node.id)
                        .is_some_and(|axes| axes.width),
                    root_html_auto_repeat_percentage_minimum: container.placement_mode
                        == GridPlacementMode::RootHtmlAutoRepeatV1,
                    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                    fixture_cyclic_percentage_auto_repeat:
                        fixture_cyclic_percentage_auto_repeat_allowed(input, node, container),
                },
                &input.css_math,
            )?;
            validate_auto_repeat_axis(
                node.id,
                "grid-template-rows",
                &container.rows,
                &container.rows_line_names,
                container.rows_auto_repeat.as_ref(),
                AutoRepeatAxisContext {
                    style: &node.style,
                    percentage_basis_is_definite: definite_axes
                        .get(&node.id)
                        .is_some_and(|axes| axes.height),
                    root_html_auto_repeat_percentage_minimum: container.placement_mode
                        == GridPlacementMode::RootHtmlAutoRepeatV1,
                    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                    fixture_cyclic_percentage_auto_repeat:
                        fixture_cyclic_percentage_auto_repeat_allowed(input, node, container),
                },
                &input.css_math,
            )?;
        }
        if matches!(
            container.placement_mode,
            GridPlacementMode::TrackSizing
                | GridPlacementMode::RootHtmlIntrinsicTrackSizingV1
                | GridPlacementMode::RootHtmlAutoRowStretchV1
                | GridPlacementMode::RootHtmlAutoRepeatV1
        ) || flex_grid
        {
            validate_grid_flex_factor_upper_bound(
                node.id,
                "grid-template-columns",
                &container.columns,
                container.columns_auto_repeat.as_ref(),
            )?;
            validate_grid_flex_factor_upper_bound(
                node.id,
                "grid-template-rows",
                &container.rows,
                container.rows_auto_repeat.as_ref(),
            )?;
        }
        if matches!(
            container.placement_mode,
            GridPlacementMode::SparseRow
                | GridPlacementMode::RootHtmlGridItemSelfAlignmentV1
                | GridPlacementMode::RootHtmlDirectTextAspectRatioV1
                | GridPlacementMode::RootHtmlIntrinsicTrackSizingV1
                | GridPlacementMode::RootHtmlAutoRowStretchV1
                | GridPlacementMode::RootHtmlAutoRepeatV1
        ) && container.auto_flow != GridAutoFlow::Row
        {
            return Err(LayoutError::UnsupportedGridAutoFlow(node.id));
        }
        if !matches!(
            container.placement_mode,
            GridPlacementMode::SparseRow
                | GridPlacementMode::RootHtmlDirectTextAspectRatioV1
                | GridPlacementMode::RootHtmlImplicitRowsV1
                | GridPlacementMode::RootHtmlColumnFlowV1
                | GridPlacementMode::RootHtmlMixedCrossAxisColumnAutoPlacementV1
                | GridPlacementMode::RootHtmlDenseAutoPlacementV1
                | GridPlacementMode::RootHtmlOneAxisAutoPlacementV1
                | GridPlacementMode::RootHtmlMixedExplicitOneAxisAutoPlacementV1
                | GridPlacementMode::RootHtmlMixedCrossAxisAutoPlacementV1
                | GridPlacementMode::DenseAutoPlacement
                | GridPlacementMode::TemplateGrid
                | GridPlacementMode::RootHtmlIntrinsicTrackSizingV1
                | GridPlacementMode::RootHtmlAutoRowStretchV1
                | GridPlacementMode::RootHtmlAutoRepeatV1
                | GridPlacementMode::TrackSizing
        ) && container.auto_flow != GridAutoFlow::Row
        {
            return Err(LayoutError::UnsupportedGridAutoFlow(node.id));
        }

        let definite = definite_axes.get(&node.id).copied().unwrap_or_default();
        let can_size_indefinite_track_sizing_height = !definite.height
            && matches!(
                container.placement_mode,
                GridPlacementMode::TrackSizing | GridPlacementMode::RootHtmlDirectTextAspectRatioV1
            )
            && indefinite_track_sizing_height_is_bounded(node, container);
        let height_supported = definite.height
            || can_size_indefinite_track_sizing_height
            || (flex_grid && flex_items::automatic_height(node.style));
        let width_supported =
            definite.width || (flex_grid && flex_items::automatic_width(node.style));
        if !width_supported || !height_supported {
            return Err(LayoutError::IndefiniteGridBasis {
                node: node.id,
                axis: if !width_supported { "width" } else { "height" },
            });
        }

        let cell_count = if container.placement_mode == GridPlacementMode::RootHtmlAutoRepeatV1 {
            root_html_auto_repeat::root_html_auto_repeat_cell_capacity(
                node.id, node.style, container,
            )?
        } else {
            container
                .columns
                .len()
                .checked_mul(container.rows.len())
                .ok_or(LayoutError::GridTrackExpansionOverflow(node.id))?
        };
        let c14_3_fixed_track_context = matches!(
            container.placement_mode,
            GridPlacementMode::DenseAutoPlacement
                | GridPlacementMode::TemplateGrid
                | GridPlacementMode::TrackSizing
        ) && !container.columns.is_empty()
            && !container.rows.is_empty()
            && container
                .columns
                .iter()
                .all(|track| matches!(track, GridTrackSize::LengthPx(_)))
            && container
                .rows
                .iter()
                .all(|track| matches!(track, GridTrackSize::LengthPx(_)));
        let has_explicit_placement = node
            .children
            .iter()
            .any(|child| normalized_grid.item_placements.contains_key(child));
        let visible_grid_children = node
            .children
            .iter()
            .copied()
            .filter(|child| !hidden.get(child).copied().unwrap_or(true))
            .collect::<Vec<_>>();
        let root_html_fit_content_text_span_profile = container.placement_mode
            == GridPlacementMode::RootHtmlFitContentAutoRowsV1
            && root_html_fit_content_auto_rows::supports_span_topology(
                input,
                &visible_grid_children,
            );
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        let supports_c114_absolute_probe_matrix =
            c114_absolute_auto_repeat_probes::supports_wpt_probe_matrix(
                input,
                node,
                container,
                &normalized_grid,
                &hidden,
                index,
            ) || c114_grid_auto_repeat_intrinsic_wpt::supports_wpt_probe_matrix(
                input,
                node,
                container,
                &normalized_grid,
                &hidden,
                index,
            );
        #[cfg(not(feature = "c11-4-grid-track-sizing-fixture-test"))]
        let supports_c114_absolute_probe_matrix = false;
        let flex_fit_rows = flex_grid
            && container
                .rows
                .iter()
                .any(|track| matches!(track, GridTrackSize::FitContent(_)));
        let mut item_count = 0usize;
        // 배치에서 제외할 절대 위치 항목도 보이는 자식의 순번에는 포함합니다.
        for (visible_index, &child_id) in visible_grid_children.iter().enumerate() {
            let child = &input.nodes[index[&child_id]];
            if matches!(
                container.placement_mode,
                GridPlacementMode::RootHtmlImplicitRowsV1 | GridPlacementMode::RootHtmlColumnFlowV1
            ) && !root_html_fixed_empty_item_is_supported(input, child)
            {
                return Err(LayoutError::UnsupportedGridItemSize(child_id));
            }
            if container.placement_mode == GridPlacementMode::RootHtmlGridItemSelfAlignmentV1 {
                // 두 축 모두 고정 크기인 항목만 기존 고정 트랙 간격을 사용할 수 있습니다.
                let has_auto_size = child.style.width == LayoutDimension::Auto
                    || child.style.height == LayoutDimension::Auto;
                if (has_auto_size && node.style.gap != crate::LayoutGap::default())
                    || !root_html_auto_stretch_empty_item_is_supported(input, child)
                {
                    return Err(LayoutError::UnsupportedGridItemSize(child_id));
                }
            }
            let positioned = input
                .positioning
                .get(&child_id)
                .copied()
                .unwrap_or_default();
            if positioned.position != LayoutPosition::Static {
                if positioned.position == LayoutPosition::Absolute
                    && supports_c114_absolute_probe_matrix
                {
                    continue;
                }
                return Err(LayoutError::UnsupportedGridPositionedItem(child_id));
            }
            let c14_3_replaced_item = c14_3_fixed_track_context
                && intrinsic.contains(&child_id)
                && [child.style.width, child.style.height]
                    .into_iter()
                    .any(|size| {
                        matches!(
                            size,
                            crate::LayoutDimension::Percent(_)
                                | crate::LayoutDimension::CyclicMinContentPercent(_)
                                | crate::LayoutDimension::MinContent
                                | crate::LayoutDimension::MaxContent
                                | crate::LayoutDimension::FitContent
                        )
                    });
            let root_html_default_grid_text_item = matches!(
                input.text_paragraphs.get(&child_id),
                Some(crate::TextParagraphInput::AnonymousGridText {
                    grid_container,
                    root_html_default: true,
                    ..
                })
                    if *grid_container == node.id
            );
            let valid_c14_3_dimension = |size| {
                matches!(
                    size,
                    crate::LayoutDimension::Auto
                        | crate::LayoutDimension::Fixed(_)
                        | crate::LayoutDimension::Percent(_)
                        | crate::LayoutDimension::CyclicMinContentPercent(_)
                        | crate::LayoutDimension::MinContent
                        | crate::LayoutDimension::MaxContent
                        | crate::LayoutDimension::FitContent
                )
            };
            let valid_track_sizing_dimension = |size| {
                matches!(
                    size,
                    crate::LayoutDimension::Auto
                        | crate::LayoutDimension::Fixed(_)
                        | crate::LayoutDimension::Percent(_)
                        | crate::LayoutDimension::CyclicMinContentPercent(_)
                        | crate::LayoutDimension::MinContent
                        | crate::LayoutDimension::MaxContent
                        | crate::LayoutDimension::FitContent
                )
            };
            let valid_root_html_intrinsic_dimension = |size| {
                matches!(
                    size,
                    crate::LayoutDimension::Auto | crate::LayoutDimension::Fixed(_)
                )
            };
            let valid_root_html_auto_repeat_dimension = |size| match size {
                crate::LayoutDimension::Auto => true,
                crate::LayoutDimension::Fixed(value) => value.is_finite() && value >= 0.0,
                _ => false,
            };
            let valid_item_size = |size| {
                if root_html_default_grid_text_item && matches!(size, crate::LayoutDimension::Auto)
                {
                    true
                } else {
                    match container.placement_mode {
                        GridPlacementMode::SparseRow
                        | GridPlacementMode::RootHtmlImplicitRowsV1
                        | GridPlacementMode::RootHtmlColumnFlowV1
                        | GridPlacementMode::DenseAutoPlacement
                        | GridPlacementMode::TemplateGrid
                        | GridPlacementMode::TemplateGridImplicitTracks
                        | GridPlacementMode::TemplateGridPositiveNamedLineAutoImplicitTracks
                        | GridPlacementMode::TemplateGridPositiveNamedLinePairAutoImplicitTracks
                        | GridPlacementMode::TemplateGridNegativeNamedLinePairAutoImplicitTracks
                        | GridPlacementMode::TemplateGridNegativeNamedLinePairAutoImplicitTracksBothAxes
                        | GridPlacementMode::TemplateGridSignedImplicitTracks
                            if normalized_grid.auto_placed_items.contains(&child_id) =>
                        {
                            matches!(size, crate::LayoutDimension::Fixed(_))
                                || (c14_3_replaced_item && valid_c14_3_dimension(size))
                        }
                        GridPlacementMode::TrackSizing
                            if normalized_grid.auto_placed_items.contains(&child_id) =>
                        {
                            valid_track_sizing_dimension(size)
                        }
                        GridPlacementMode::RootHtmlIntrinsicTrackSizingV1
                        | GridPlacementMode::RootHtmlAutoRowStretchV1 => {
                            valid_root_html_intrinsic_dimension(size)
                        }
                        GridPlacementMode::RootHtmlFitContentV1
                            if root_html_fit_content_calc::is_supported_calc_shape(container) =>
                        {
                            matches!(
                                size,
                                crate::LayoutDimension::Auto | crate::LayoutDimension::Fixed(_)
                            )
                        }
                        GridPlacementMode::RootHtmlFitContentAutoRowsV1
                            if matches!(&container.auto_rows, GridAutoRows::TrackList(_)) =>
                        {
                            valid_root_html_intrinsic_dimension(size)
                        }
                        GridPlacementMode::RootHtmlAutoRepeatV1 => {
                            valid_root_html_auto_repeat_dimension(size)
                        }
                        GridPlacementMode::Existing | GridPlacementMode::ExplicitOnly
                            if has_explicit_placement =>
                        {
                            matches!(
                                size,
                                crate::LayoutDimension::Auto | crate::LayoutDimension::Fixed(_)
                            )
                        }
                        GridPlacementMode::TrackSizing
                            if !normalized_grid.auto_placed_items.contains(&child_id) =>
                        {
                            valid_track_sizing_dimension(size)
                                || (c14_3_replaced_item && valid_c14_3_dimension(size))
                        }
                        GridPlacementMode::TemplateGrid
                            if !normalized_grid.auto_placed_items.contains(&child_id) =>
                        {
                            matches!(
                                size,
                                crate::LayoutDimension::Auto | crate::LayoutDimension::Fixed(_)
                            ) || (c14_3_replaced_item && valid_c14_3_dimension(size))
                        }
                        GridPlacementMode::TemplateGridPositiveNamedLineAutoImplicitTracks => {
                            matches!(size, crate::LayoutDimension::Fixed(_))
                        }
                        GridPlacementMode::TemplateGridPositiveNamedLinePairAutoImplicitTracks => {
                            matches!(size, crate::LayoutDimension::Fixed(_))
                        }
                        GridPlacementMode::TemplateGridNegativeNamedLinePairAutoImplicitTracks => {
                            matches!(size, crate::LayoutDimension::Fixed(_))
                        }
                        GridPlacementMode::TemplateGridNegativeNamedLinePairAutoImplicitTracksBothAxes => {
                            matches!(size, crate::LayoutDimension::Fixed(_))
                        }
                        GridPlacementMode::TemplateGridImplicitTracks
                        | GridPlacementMode::TemplateGridSignedImplicitTracks
                            if !normalized_grid.auto_placed_items.contains(&child_id) =>
                        {
                            matches!(
                                size,
                                crate::LayoutDimension::Auto | crate::LayoutDimension::Fixed(_)
                            )
                        }
                        GridPlacementMode::RootHtmlGridItemSelfAlignmentV1 => matches!(
                            size,
                            crate::LayoutDimension::Auto | crate::LayoutDimension::Fixed(_)
                        ),
                        GridPlacementMode::RootHtmlDirectTextAspectRatioV1 => matches!(
                            size,
                            crate::LayoutDimension::Auto | crate::LayoutDimension::Fixed(_)
                        ),
                        GridPlacementMode::RootHtmlOneAxisAutoPlacementV1
                            if normalized_grid.auto_placed_items.contains(&child_id) =>
                        {
                            matches!(
                                size,
                                crate::LayoutDimension::Auto | crate::LayoutDimension::Fixed(_)
                            )
                        }
                        GridPlacementMode::RootHtmlMixedExplicitOneAxisAutoPlacementV1 => {
                            matches!(
                                size,
                                crate::LayoutDimension::Auto | crate::LayoutDimension::Fixed(_)
                            )
                        }
                        GridPlacementMode::RootHtmlMixedCrossAxisAutoPlacementV1
                        | GridPlacementMode::RootHtmlMixedCrossAxisColumnAutoPlacementV1 => matches!(
                            size,
                            crate::LayoutDimension::Auto | crate::LayoutDimension::Fixed(_)
                        ),
                        _ => matches!(size, crate::LayoutDimension::Fixed(_)),
                    }
                }
            };
            // 이미지의 자연 크기는 비율 행의 최소 높이에 관여하며, 한 축만
            // 지정한 경우 실제 크기 계산은 대체 요소의 기존 비율 규칙을 따릅니다.
            let auto_cell = flex_grid
                && flex_items::simple_item(
                    child,
                    intrinsic.contains(&child_id),
                    intrinsic.decoded_image(child_id),
                );
            let image_cell = auto_cell && intrinsic.decoded_image(child_id);
            if flex_descendants.contains(&node.id)
                && crate::flex_baseline::effective_baseline_kind(node.style, child.style).is_some()
                && !auto_cell
            {
                return Err(LayoutError::UnsupportedBaseline {
                    node: node.id,
                    reason: "Flex 안의 Grid 기준선 정렬에는 행의 높이 기준과 일반 블록 셀이 필요합니다",
                });
            }
            if !auto_cell
                && (!valid_item_size(child.style.width) || !valid_item_size(child.style.height))
            {
                return Err(LayoutError::UnsupportedGridItemSize(child_id));
            }
            for (property, value) in [
                ("min-width", child.style.min_width),
                ("max-width", child.style.max_width),
                ("min-height", child.style.min_height),
                ("max-height", child.style.max_height),
            ] {
                let zero_minimum_on_definite_area =
                    matches!(
                        container.placement_mode,
                        GridPlacementMode::TemplateGrid
                            | GridPlacementMode::TemplateGridImplicitTracks
                            | GridPlacementMode::TemplateGridPositiveNamedLineAutoImplicitTracks
                            | GridPlacementMode::TemplateGridPositiveNamedLinePairAutoImplicitTracks
                            | GridPlacementMode::TemplateGridNegativeNamedLinePairAutoImplicitTracks
                            | GridPlacementMode::TemplateGridNegativeNamedLinePairAutoImplicitTracksBothAxes
                            | GridPlacementMode::TemplateGridSignedImplicitTracks
                    ) && !normalized_grid.auto_placed_items.contains(&child_id)
                        && matches!(property, "min-width" | "min-height")
                        && value == crate::LayoutDimension::Fixed(0.0);
                let flex_fit_row_minimum = auto_cell
                    && property == "min-height"
                    && value == crate::LayoutDimension::Fixed(0.0)
                    && flex_fit_rows;
                let track_sizing_constraint = container.placement_mode
                    == GridPlacementMode::TrackSizing
                    && matches!(
                        value,
                        crate::LayoutDimension::Auto
                            | crate::LayoutDimension::Fixed(_)
                            | crate::LayoutDimension::Percent(_)
                    );
                let root_html_intrinsic_zero_minimum = container
                    .placement_mode
                    .is_root_html_intrinsic_track_sizing()
                    && matches!(property, "min-width" | "min-height")
                    && value == crate::LayoutDimension::Fixed(0.0);
                let root_html_fit_content_calc_zero_minimum = container.placement_mode
                    == GridPlacementMode::RootHtmlFitContentV1
                    && root_html_fit_content_calc::is_supported_calc_shape(container)
                    && matches!(property, "min-width" | "min-height")
                    && value == crate::LayoutDimension::Fixed(0.0);
                let root_html_auto_repeat_zero_minimum = container.placement_mode
                    == GridPlacementMode::RootHtmlAutoRepeatV1
                    && matches!(property, "min-width" | "min-height")
                    && value == crate::LayoutDimension::Fixed(0.0);
                let root_html_fit_content_minimum = container.placement_mode
                    == GridPlacementMode::RootHtmlFitContentAutoRowsV1
                    && property == "min-height"
                    && (root_html_fit_content_text_span_profile
                        && value == crate::LayoutDimension::Fixed(0.0)
                        || match (visible_grid_children.len(), visible_index, value) {
                            (3, 1, crate::LayoutDimension::Fixed(value))
                                if value == 0.0 || value == 28.0 =>
                            {
                                true
                            }
                            (3, 2, crate::LayoutDimension::Fixed(0.0)) => true,
                            (5, 1..=4, crate::LayoutDimension::Fixed(0.0)) => true,
                            (6, 1..=5, crate::LayoutDimension::Fixed(0.0)) => matches!(
                                &container.auto_rows,
                                crate::GridAutoRows::TrackList(tracks)
                                    if root_html_fit_content_min_max_content_auto_track_list_is_supported(tracks)
                            ),
                            (9, 0..=8, crate::LayoutDimension::Fixed(0.0)) => matches!(
                                &container.auto_rows,
                                crate::GridAutoRows::TrackList(tracks)
                                    if root_html_fit_content_auto_rows::supports_repeated_min_max_content_auto_placement_track_list(tracks)
                                        || root_html_fit_content_auto_rows::supports_six_fit_auto_placement_track_list(tracks)
                            ),
                            _ => false,
                        })
                    && matches!(&container.auto_rows, GridAutoRows::TrackList(_));
                let root_html_direct_text_ratio_target_constraint = container.placement_mode
                    == GridPlacementMode::RootHtmlDirectTextAspectRatioV1
                    && node.children.get(1) == Some(&child_id)
                    && (value == crate::LayoutDimension::Auto
                        || matches!(
                            value,
                            crate::LayoutDimension::Fixed(value)
                                if value.is_finite() && (0.0..=70.0).contains(&value)
                        ));
                if value != crate::LayoutDimension::Auto
                    && !zero_minimum_on_definite_area
                    && !flex_fit_row_minimum
                    && !(image_cell
                        && matches!(
                            value,
                            crate::LayoutDimension::Fixed(_)
                                | crate::LayoutDimension::Percent(_)
                                | crate::LayoutDimension::Calc(_)
                        ))
                    && !track_sizing_constraint
                    && !root_html_intrinsic_zero_minimum
                    && !root_html_fit_content_calc_zero_minimum
                    && !root_html_auto_repeat_zero_minimum
                    && !root_html_fit_content_minimum
                    && !root_html_direct_text_ratio_target_constraint
                {
                    return Err(LayoutError::UnsupportedGridItemConstraint {
                        node: child_id,
                        property,
                    });
                }
            }
            item_count = item_count
                .checked_add(1)
                .ok_or(LayoutError::GridTrackExpansionOverflow(node.id))?;
        }
        if container.placement_mode
            == GridPlacementMode::TemplateGridPositiveNamedLinePairAutoImplicitTracks
        {
            let layout_participating_child_count =
                node.children.iter().filter(|child| !hidden[child]).count();
            let pair_item = (layout_participating_child_count == 1)
                .then(|| node.children.iter().find(|child| !hidden[*child]))
                .flatten()
                .and_then(|child| input.grid_items.get(child));
            c1133_positive_named_line_pair::validate_shape(
                node.id,
                container,
                layout_participating_child_count,
                pair_item,
            )?;
        }
        if container.placement_mode
            == GridPlacementMode::TemplateGridNegativeNamedLinePairAutoImplicitTracks
        {
            let layout_participating_child_count =
                node.children.iter().filter(|child| !hidden[child]).count();
            let pair_item = (layout_participating_child_count == 1)
                .then(|| node.children.iter().find(|child| !hidden[*child]))
                .flatten()
                .and_then(|child| input.grid_items.get(child));
            c1133_negative_named_line_pair::validate_shape(
                node.id,
                container,
                layout_participating_child_count,
                pair_item,
            )?;
        }
        if container.placement_mode
            == GridPlacementMode::TemplateGridNegativeNamedLinePairAutoImplicitTracksBothAxes
        {
            let layout_participating_child_count =
                node.children.iter().filter(|child| !hidden[child]).count();
            let pair_item = (layout_participating_child_count == 1)
                .then(|| node.children.iter().find(|child| !hidden[*child]))
                .flatten()
                .and_then(|child| input.grid_items.get(child));
            c1133_negative_named_line_pair_both_axes::validate_shape(
                node.id,
                container,
                layout_participating_child_count,
                pair_item,
            )?;
        }
        if !matches!(
            container.placement_mode,
            GridPlacementMode::SparseRow
                | GridPlacementMode::RootHtmlImplicitRowsV1
                | GridPlacementMode::RootHtmlColumnFlowV1
                | GridPlacementMode::RootHtmlDenseAutoPlacementV1
                | GridPlacementMode::RootHtmlOneAxisAutoPlacementV1
                | GridPlacementMode::RootHtmlMixedExplicitOneAxisAutoPlacementV1
                | GridPlacementMode::RootHtmlMixedCrossAxisAutoPlacementV1
                | GridPlacementMode::RootHtmlMixedCrossAxisColumnAutoPlacementV1
                | GridPlacementMode::RootHtmlIntrinsicTrackSizingV1
                | GridPlacementMode::RootHtmlAutoRowStretchV1
                | GridPlacementMode::RootHtmlFitContentAutoRowsV1
                | GridPlacementMode::DenseAutoPlacement
                | GridPlacementMode::TemplateGrid
                | GridPlacementMode::TemplateGridImplicitTracks
                | GridPlacementMode::TemplateGridPositiveNamedLineAutoImplicitTracks
                | GridPlacementMode::TemplateGridSignedImplicitTracks
                | GridPlacementMode::TrackSizing
        ) && (container.placement_mode == GridPlacementMode::RootHtmlAutoRepeatV1
            || !has_explicit_placement)
            && item_count > cell_count
        {
            return Err(LayoutError::GridImplicitTrackRequired(node.id));
        }
    }
    Ok(())
}

fn indefinite_track_sizing_height_is_bounded(
    node: &crate::LayoutNode,
    container: &GridContainerInput,
) -> bool {
    let has_definite_min_height = matches!(
        node.style.min_height,
        crate::LayoutDimension::Fixed(value) if value.is_finite() && value >= 0.0
    );
    node.style.height == crate::LayoutDimension::Auto
        && (node.style.min_height == crate::LayoutDimension::Auto || has_definite_min_height)
        && node.style.max_height == crate::LayoutDimension::Auto
        && container.rows_auto_repeat.is_none()
        && container
            .rows
            .iter()
            .all(|track| track_is_indefinite_height_safe(track, has_definite_min_height))
        && match &container.auto_rows {
            GridAutoRows::Auto | GridAutoRows::LengthPx(_) => true,
            GridAutoRows::TrackList(tracks) => tracks
                .iter()
                .all(|track| track_is_indefinite_height_safe(track, has_definite_min_height)),
        }
}

fn validate_root_html_implicit_rows_contract(
    node: spinon_core::NodeId,
    container: &crate::GridContainerInput,
    css_math: &root_html_column::CssMathIndex<'_>,
) -> Result<(), LayoutError> {
    if container.template_areas.is_some() {
        return Err(LayoutError::InvalidGridTrackList {
            node,
            property: "grid-template-areas",
        });
    }
    for (property, tracks, line_names, auto_repeat) in [
        (
            "grid-template-columns",
            container.columns.as_slice(),
            container.columns_line_names.as_slice(),
            container.columns_auto_repeat.as_ref(),
        ),
        (
            "grid-template-rows",
            container.rows.as_slice(),
            container.rows_line_names.as_slice(),
            container.rows_auto_repeat.as_ref(),
        ),
    ] {
        if tracks.is_empty()
            || auto_repeat.is_some()
            || line_names.iter().flatten().any(|name| !name.is_empty())
            || tracks.iter().any(|track| {
                !matches!(
                    track,
                    crate::GridTrackSize::LengthPx(value)
                        | crate::GridTrackSize::Percentage(value)
                        | crate::GridTrackSize::Fraction(value)
                        if value.is_finite() && *value >= 0.0
                ) && !matches!(
                    track,
                    crate::GridTrackSize::MinMax { min, max }
                        if valid_root_html_bounded_minmax(*min, *max)
                )
            })
        {
            return Err(LayoutError::InvalidGridTrackList { node, property });
        }
    }
    if container.auto_flow != crate::GridAutoFlow::Row {
        return Err(LayoutError::UnsupportedGridAutoFlow(node));
    }
    if !matches!(
        container.auto_rows,
        crate::GridAutoRows::Auto | crate::GridAutoRows::LengthPx(_)
    ) && !matches!(
        &container.auto_rows,
        crate::GridAutoRows::TrackList(tracks) if is_root_html_auto_track_list(tracks)
    ) {
        return Err(LayoutError::UnsupportedGridAutoRows {
            node,
            reason: "Root HTML implicit row mode requires direct px/percentage/fraction grid-auto-rows values",
        });
    }
    if let crate::GridAutoRows::TrackList(tracks) = &container.auto_rows
        && tracks.len() > GRID_MAX_TRACKS
    {
        return Err(LayoutError::GridTrackLimitExceeded {
            node,
            property: "grid-auto-rows",
            count: tracks.len(),
            maximum: GRID_MAX_TRACKS,
        });
    }
    let invalid_auto_rows = match &container.auto_rows {
        crate::GridAutoRows::LengthPx(value) => !value.is_finite() || *value < 0.0,
        crate::GridAutoRows::TrackList(tracks) => tracks.iter().any(|track| match track {
            crate::GridTrackSize::LengthPx(value)
            | crate::GridTrackSize::Percentage(value)
            | crate::GridTrackSize::Fraction(value) => !value.is_finite() || *value < 0.0,
            crate::GridTrackSize::Calc(_) => false,
            _ => true,
        }),
        crate::GridAutoRows::Auto => false,
    };
    if invalid_auto_rows {
        return Err(LayoutError::InvalidGridTrack {
            node,
            property: "grid-auto-rows",
        });
    }
    if let crate::GridAutoRows::TrackList(tracks) = &container.auto_rows {
        for track in tracks {
            if let GridTrackSize::Calc(id) = track {
                root_html_row::validate_auto_row_calc(node, *id, css_math)?;
            }
        }
    }
    if container.auto_columns != crate::GridAutoColumns::Auto {
        return Err(LayoutError::UnsupportedGridAutoColumns {
            node,
            reason: "Root HTML implicit row mode does not create implicit columns",
        });
    }
    Ok(())
}

fn validate_root_html_intrinsic_tracks_contract(
    input: &LayoutInput,
    index: &BTreeMap<NodeId, usize>,
    node: spinon_core::NodeId,
    style: LayoutStyle,
    container: &crate::GridContainerInput,
    css_math_by_id: &root_html_column::CssMathIndex<'_>,
) -> Result<(), LayoutError> {
    let intrinsic_fit_content_calc =
        root_html_fit_content_calc::is_intrinsic_column_auto_row_shape(container);
    let intrinsic_minmax_calc_minimum =
        root_html_minmax_calc_minimum::is_supported_shape(container);
    for (property, tracks, line_names, auto_repeat) in [
        (
            "grid-template-columns",
            container.columns.as_slice(),
            container.columns_line_names.as_slice(),
            container.columns_auto_repeat.as_ref(),
        ),
        (
            "grid-template-rows",
            container.rows.as_slice(),
            container.rows_line_names.as_slice(),
            container.rows_auto_repeat.as_ref(),
        ),
    ] {
        if tracks.is_empty() {
            return Err(LayoutError::InvalidGridTrackList { node, property });
        }
        if tracks.len() > GRID_MAX_TRACKS {
            return Err(LayoutError::GridTrackLimitExceeded {
                node,
                property,
                count: tracks.len(),
                maximum: GRID_MAX_TRACKS,
            });
        }
        if auto_repeat.is_some()
            || line_names.iter().flatten().any(|name| !name.is_empty())
            || tracks.iter().any(|track| {
                !root_html_intrinsic_track_is_supported(track)
                    && !(intrinsic_fit_content_calc
                        && matches!(
                            track,
                            GridTrackSize::FitContent(GridTrackLengthPercentage::Calc(_))
                        ))
                    && !(intrinsic_minmax_calc_minimum
                        && root_html_minmax_calc_minimum::is_calc_minimum_track(track))
            })
        {
            return Err(LayoutError::InvalidGridTrackList { node, property });
        }
    }
    if container.columns_auto_repeat.is_some() || container.rows_auto_repeat.is_some() {
        return Err(LayoutError::InvalidGridTrackList {
            node,
            property: if container.columns_auto_repeat.is_some() {
                "grid-template-columns"
            } else {
                "grid-template-rows"
            },
        });
    }
    if container.auto_flow != GridAutoFlow::Row {
        return Err(LayoutError::UnsupportedGridAutoFlow(node));
    }
    let intrinsic_auto_rows = matches!(
        &container.auto_rows,
        GridAutoRows::TrackList(tracks)
            if matches!(
                tracks.as_slice(),
                [GridTrackSize::MinContent | GridTrackSize::MaxContent]
            )
    );
    let min_content_auto_rows = matches!(
        &container.auto_rows,
        GridAutoRows::TrackList(tracks)
            if tracks.as_slice() == [GridTrackSize::MinContent]
    );
    let has_intrinsic_columns = container
        .columns
        .iter()
        .any(root_html_track_uses_intrinsic_sizing);
    let single_positive_px_track = |tracks: &[GridTrackSize]| {
        matches!(
            tracks,
            [GridTrackSize::LengthPx(value)] if value.is_finite() && *value > 0.0
        )
    };
    let zero_gaps = matches!(
        style.gap.row,
        LayoutLengthPercentage::LengthPx(value) if value == 0.0
    ) && matches!(
        style.gap.column,
        LayoutLengthPercentage::LengthPx(value) if value == 0.0
    );
    let allow_combined_intrinsic_auto_rows = min_content_auto_rows
        && has_intrinsic_columns
        && container.template_areas.is_none()
        && single_positive_px_track(&container.rows);
    let allow_fixed_intrinsic_auto_rows = intrinsic_auto_rows
        && !has_intrinsic_columns
        && container.template_areas.is_none()
        && single_positive_px_track(&container.columns)
        && single_positive_px_track(&container.rows)
        && zero_gaps;
    let allow_intrinsic_auto_rows =
        allow_combined_intrinsic_auto_rows || allow_fixed_intrinsic_auto_rows;
    let auto_row_stretch = container.placement_mode == GridPlacementMode::RootHtmlAutoRowStretchV1;
    if auto_row_stretch {
        let hidden = crate::grid_placement::hidden_subtrees(input, index);
        let visible_children = input.nodes[index[&node]]
            .children
            .iter()
            .copied()
            .filter(|child| !hidden.get(child).copied().unwrap_or(true))
            .collect::<Vec<_>>();
        let all_visible_item_placements_auto = visible_children.iter().all(|child| {
            input
                .grid_items
                .get(child)
                .is_none_or(crate::GridItemInput::is_auto)
        });
        if !root_html_auto_row_stretch::layout_profile_is_supported(
            style,
            container,
            visible_children.len(),
            all_visible_item_placements_auto,
        ) {
            return Err(LayoutError::UnsupportedGridContainerStyle {
                node,
                property: "C11.4 RootHtmlAutoRowStretchV1 profile",
            });
        }
    }
    let row_gap_supported = if auto_row_stretch {
        root_html_auto_row_stretch::row_gap_is_supported(node, style.gap.row, css_math_by_id)?
    } else {
        root_html_intrinsic_gap_is_supported(style.gap.row, container.rows.len(), style.height)
    };
    let column_gap_supported = if auto_row_stretch {
        matches!(style.gap.column, LayoutLengthPercentage::LengthPx(value) if value == 0.0)
    } else {
        root_html_intrinsic_gap_is_supported(style.gap.column, container.columns.len(), style.width)
    };
    if container.auto_rows != GridAutoRows::Auto && !allow_intrinsic_auto_rows {
        return Err(LayoutError::UnsupportedGridAutoRows {
            node,
            reason: "Root HTML intrinsic tracks require auto grid-auto-rows, except for one min-content or max-content track with fixed single explicit tracks and no gaps; only min-content rows combine with intrinsic columns",
        });
    }
    if container.auto_columns != GridAutoColumns::Auto {
        return Err(LayoutError::UnsupportedGridAutoColumns {
            node,
            reason: "Root HTML intrinsic explicit tracks require auto grid-auto-columns",
        });
    }
    let width_supported = matches!(
        style.width,
        LayoutDimension::Fixed(value) if value.is_finite() && value > 0.0
    ) || (intrinsic_fit_content_calc
        && style.width == LayoutDimension::MaxContent)
        || (intrinsic_minmax_calc_minimum
            && root_html_minmax_calc_minimum::allows_max_content_width(style, container));
    let height_supported = matches!(
        style.height,
        LayoutDimension::Fixed(value) if value.is_finite() && value > 0.0
    ) || (intrinsic_minmax_calc_minimum
        && root_html_minmax_calc_minimum::allows_max_content_height(style, container));
    let minmax_calc_margin = intrinsic_minmax_calc_minimum
        && root_html_minmax_calc_minimum::has_supported_margin(style.margin);
    let unsupported_property = if !width_supported {
        Some("width")
    } else if !height_supported {
        Some("height")
    } else if style.min_width != LayoutDimension::Auto {
        Some("min-width")
    } else if style.max_width != LayoutDimension::Auto {
        Some("max-width")
    } else if style.min_height != LayoutDimension::Auto {
        Some("min-height")
    } else if style.max_height != LayoutDimension::Auto {
        Some("max-height")
    } else if style.aspect_ratio.is_some() {
        Some("aspect-ratio")
    } else if style.direction != crate::TextDirection::Ltr {
        Some("direction")
    } else if style.overflow_x != crate::LayoutOverflow::Visible {
        Some("overflow-x")
    } else if style.overflow_y != crate::LayoutOverflow::Visible {
        Some("overflow-y")
    } else if !row_gap_supported {
        Some("row-gap")
    } else if !column_gap_supported {
        Some("column-gap")
    } else if style.margin != crate::LayoutEdges::default() && !minmax_calc_margin {
        Some("margin")
    } else if style.padding != crate::LayoutEdges::default() {
        Some("padding")
    } else if style.border != crate::LayoutBorder::default() {
        Some("border")
    } else if style.align_items != crate::LayoutAlignItems::Normal
        && !(intrinsic_minmax_calc_minimum && style.align_items == crate::LayoutAlignItems::Stretch)
    {
        Some("align-items")
    } else if style.align_content.is_some_and(|value| {
        !root_html_intrinsic_align_content_is_supported(value, container.placement_mode)
    }) {
        Some("align-content")
    } else if !matches!(
        style.justify_content,
        crate::LayoutJustifyContent::Normal | crate::LayoutJustifyContent::FlexStart
    ) && !matches!(
        style.justify_content,
        crate::LayoutJustifyContent::Position {
            position: crate::JustifyContentPosition::Start,
            safety: None,
        }
    ) {
        Some("justify-content")
    } else if container.justify_items != crate::LayoutAlignItems::Normal {
        Some("justify-items")
    } else {
        None
    };
    if let Some(property) = unsupported_property {
        return Err(LayoutError::UnsupportedGridContainerStyle { node, property });
    }
    Ok(())
}

pub(crate) fn root_html_intrinsic_align_content_is_supported(
    value: crate::LayoutAlignContent,
    placement_mode: GridPlacementMode,
) -> bool {
    if placement_mode == GridPlacementMode::RootHtmlAutoRowStretchV1 {
        matches!(
            value,
            crate::LayoutAlignContent::Normal
                | crate::LayoutAlignContent::Stretch
                | crate::LayoutAlignContent::FlexStart
                | crate::LayoutAlignContent::FlexEnd
                | crate::LayoutAlignContent::Center
                | crate::LayoutAlignContent::SpaceBetween
                | crate::LayoutAlignContent::SpaceAround
                | crate::LayoutAlignContent::SpaceEvenly
                | crate::LayoutAlignContent::FirstBaseline
                | crate::LayoutAlignContent::Position {
                    position: crate::ContentAlignmentPosition::Start
                        | crate::ContentAlignmentPosition::End,
                    safety: None,
                }
                | crate::LayoutAlignContent::Position {
                    position: crate::ContentAlignmentPosition::Center,
                    safety: Some(crate::AlignmentSafety::Safe),
                }
                | crate::LayoutAlignContent::Position {
                    position: crate::ContentAlignmentPosition::Center,
                    safety: Some(crate::AlignmentSafety::Unsafe),
                }
                | crate::LayoutAlignContent::Position {
                    position: crate::ContentAlignmentPosition::End,
                    safety: Some(crate::AlignmentSafety::Safe),
                }
                | crate::LayoutAlignContent::Position {
                    position: crate::ContentAlignmentPosition::End,
                    safety: Some(crate::AlignmentSafety::Unsafe),
                }
                | crate::LayoutAlignContent::Position {
                    position: crate::ContentAlignmentPosition::Start,
                    safety: Some(crate::AlignmentSafety::Safe),
                }
                | crate::LayoutAlignContent::Position {
                    position: crate::ContentAlignmentPosition::Start,
                    safety: Some(crate::AlignmentSafety::Unsafe),
                }
                | crate::LayoutAlignContent::Position {
                    position: crate::ContentAlignmentPosition::FlexStart,
                    safety: Some(crate::AlignmentSafety::Safe),
                }
                | crate::LayoutAlignContent::Position {
                    position: crate::ContentAlignmentPosition::FlexStart,
                    safety: Some(crate::AlignmentSafety::Unsafe),
                }
                | crate::LayoutAlignContent::Position {
                    position: crate::ContentAlignmentPosition::FlexEnd,
                    safety: Some(crate::AlignmentSafety::Safe),
                }
                | crate::LayoutAlignContent::Position {
                    position: crate::ContentAlignmentPosition::FlexEnd,
                    safety: Some(crate::AlignmentSafety::Unsafe),
                }
        )
    } else {
        matches!(
            value,
            crate::LayoutAlignContent::Normal
                | crate::LayoutAlignContent::FlexStart
                | crate::LayoutAlignContent::Position {
                    position: crate::ContentAlignmentPosition::Start,
                    safety: None,
                }
        )
    }
}

pub(super) fn root_html_intrinsic_gap_is_supported(
    gap: LayoutLengthPercentage,
    explicit_track_count: usize,
    basis: LayoutDimension,
) -> bool {
    let used_gap = match gap {
        LayoutLengthPercentage::LengthPx(value) if value.is_finite() && value >= 0.0 => {
            f64::from(value)
        }
        LayoutLengthPercentage::Percentage(fraction) if fraction.is_finite() && fraction >= 0.0 => {
            let LayoutDimension::Fixed(basis) = basis else {
                return false;
            };
            if !basis.is_finite() || basis < 0.0 {
                return false;
            }
            f64::from(fraction) * f64::from(basis)
        }
        _ => return false,
    };
    used_gap.is_finite()
        && used_gap <= f64::from(f32::MAX)
        && used_gap * explicit_track_count.saturating_sub(1) as f64 <= f64::from(f32::MAX)
}

pub(super) fn root_html_intrinsic_track_is_supported(track: &GridTrackSize) -> bool {
    let nonnegative = |value: f32| value.is_finite() && value >= 0.0;
    match track {
        GridTrackSize::LengthPx(value)
        | GridTrackSize::Percentage(value)
        | GridTrackSize::Fraction(value) => nonnegative(*value),
        GridTrackSize::Auto | GridTrackSize::MinContent | GridTrackSize::MaxContent => true,
        GridTrackSize::MinMax { min, max } => {
            let valid_minimum = match min {
                GridTrackMinSizingFunction::LengthPx(value)
                | GridTrackMinSizingFunction::Percentage(value) => nonnegative(*value),
                GridTrackMinSizingFunction::Auto
                | GridTrackMinSizingFunction::MinContent
                | GridTrackMinSizingFunction::MaxContent => true,
                GridTrackMinSizingFunction::Calc(_) => false,
            };
            let valid_maximum = match max {
                GridTrackMaxSizingFunction::LengthPx(value)
                | GridTrackMaxSizingFunction::Percentage(value)
                | GridTrackMaxSizingFunction::Fraction(value) => nonnegative(*value),
                GridTrackMaxSizingFunction::Auto
                | GridTrackMaxSizingFunction::MinContent
                | GridTrackMaxSizingFunction::MaxContent => true,
                GridTrackMaxSizingFunction::Calc(_) => false,
            };
            valid_minimum && valid_maximum
        }
        GridTrackSize::FitContent(_) | GridTrackSize::Calc(_) => false,
    }
}

fn root_html_track_uses_intrinsic_sizing(track: &GridTrackSize) -> bool {
    match track {
        GridTrackSize::Auto | GridTrackSize::MinContent | GridTrackSize::MaxContent => true,
        GridTrackSize::MinMax { min, max } => {
            let existing_auto_minimum_fraction = matches!(min, GridTrackMinSizingFunction::Auto)
                && matches!(max, GridTrackMaxSizingFunction::Fraction(value) if value.is_finite() && *value >= 0.0);
            let percentage_minimum_fraction_maximum = matches!(
                (min, max),
                (
                    GridTrackMinSizingFunction::Percentage(_),
                    GridTrackMaxSizingFunction::Fraction(_)
                )
            );
            !existing_auto_minimum_fraction
                && (percentage_minimum_fraction_maximum
                    || matches!(
                        min,
                        GridTrackMinSizingFunction::Auto
                            | GridTrackMinSizingFunction::MinContent
                            | GridTrackMinSizingFunction::MaxContent
                    )
                    || matches!(
                        max,
                        GridTrackMaxSizingFunction::Auto
                            | GridTrackMaxSizingFunction::MinContent
                            | GridTrackMaxSizingFunction::MaxContent
                    ))
        }
        GridTrackSize::LengthPx(_)
        | GridTrackSize::Percentage(_)
        | GridTrackSize::Fraction(_)
        | GridTrackSize::FitContent(_)
        | GridTrackSize::Calc(_) => false,
    }
}

fn validate_root_html_implicit_rows_container_style(
    node: spinon_core::NodeId,
    style: LayoutStyle,
    container: &crate::GridContainerInput,
    required_rows: usize,
    css_math: &[LayoutCssMathValue],
    css_math_by_id: &root_html_column::CssMathIndex<'_>,
) -> Result<(), LayoutError> {
    let unsupported_property = if style.overflow_x != crate::LayoutOverflow::Visible {
        Some("overflow-x")
    } else if style.overflow_y != crate::LayoutOverflow::Visible {
        Some("overflow-y")
    } else if !matches!(
        style.align_items,
        crate::LayoutAlignItems::Normal | crate::LayoutAlignItems::Stretch
    ) {
        Some("align-items")
    } else if style
        .align_content
        .is_some_and(|value| value != crate::LayoutAlignContent::Normal)
    {
        Some("align-content")
    } else if !matches!(
        style.justify_content,
        crate::LayoutJustifyContent::Normal | crate::LayoutJustifyContent::FlexStart
    ) {
        Some("justify-content")
    } else if container.justify_items != crate::LayoutAlignItems::Normal {
        Some("justify-items")
    } else {
        None
    };
    if let Some(property) = unsupported_property {
        return Err(LayoutError::UnsupportedGridContainerStyle { node, property });
    }
    if has_relative_auto_rows(&container.auto_rows) {
        let unsupported_property = if !matches!(
            style.height,
            LayoutDimension::Fixed(value) if value.is_finite() && value >= 0.0
        ) {
            Some("height")
        } else if style.min_height != LayoutDimension::Auto {
            Some("min-height")
        } else if style.max_height != LayoutDimension::Auto {
            Some("max-height")
        } else if style.aspect_ratio.is_some() {
            Some("aspect-ratio")
        } else {
            None
        };
        if let Some(property) = unsupported_property {
            return Err(LayoutError::UnsupportedGridContainerStyle { node, property });
        }
        let LayoutDimension::Fixed(height) = style.height else {
            unreachable!("a percentage auto-row basis was validated above")
        };
        let crate::GridAutoRows::TrackList(tracks) = &container.auto_rows else {
            unreachable!("percentage auto rows are represented by a track list")
        };
        if tracks.iter().any(|track| {
            let GridTrackSize::Percentage(ratio) = track else {
                return false;
            };
            let resolved = (*ratio as f64) * (height as f64);
            !resolved.is_finite() || resolved > f32::MAX as f64
        }) {
            return Err(LayoutError::InvalidGridTrack {
                node,
                property: "grid-auto-rows",
            });
        }
    }
    let column_gap =
        resolve_root_html_gap_px(node, "column-gap", style.gap.column, style, css_math)?;
    let row_gap = resolve_root_html_gap_px(node, "row-gap", style.gap.row, style, css_math)?;
    validate_root_html_track_extent(
        node,
        "grid-template-columns",
        "column-gap",
        &container.columns,
        column_gap,
        container.columns.len(),
        style.width,
    )?;
    let implicit_row_count = required_rows.saturating_sub(container.rows.len());
    let mut row_extent = f64::from(row_gap) * required_rows.saturating_sub(1) as f64;
    validate_root_html_extent(node, "row-gap", row_extent)?;
    for row in &container.rows {
        row_extent += root_html_track_extent(node, "grid-template-rows", *row, style.height)?;
        validate_root_html_extent(node, "grid-template-rows", row_extent)?;
    }
    for index in 0..implicit_row_count {
        let track = match &container.auto_rows {
            crate::GridAutoRows::LengthPx(value) => crate::GridTrackSize::LengthPx(*value),
            crate::GridAutoRows::TrackList(tracks) => tracks[index % tracks.len()],
            crate::GridAutoRows::Auto => {
                return Err(LayoutError::UnsupportedGridAutoRows {
                    node,
                    reason: "Root HTML implicit row mode requires definite auto-row sizes",
                });
            }
        };
        row_extent += match track {
            GridTrackSize::Calc(_) => {
                root_html_row::calc_track_extent(node, track, style.height, css_math_by_id)?
            }
            _ => root_html_track_extent(node, "grid-auto-rows", track, style.height)?,
        };
        validate_root_html_extent(node, "grid-auto-rows", row_extent)?;
    }
    Ok(())
}

pub(super) fn root_html_fixed_empty_item_is_supported(
    input: &LayoutInput,
    node: &crate::LayoutNode,
) -> bool {
    let size_is_fixed =
        |size| matches!(size, LayoutDimension::Fixed(value) if value.is_finite() && value >= 0.0);
    node.style.display == LayoutDisplay::Block
        && node.children.is_empty()
        && !input
            .text_paragraphs
            .get(&node.id)
            .is_some_and(crate::TextParagraphInput::has_content)
        && node.style.order == 0
        && size_is_fixed(node.style.width)
        && size_is_fixed(node.style.height)
        && node.style.min_width == LayoutDimension::Auto
        && node.style.max_width == LayoutDimension::Auto
        && node.style.min_height == LayoutDimension::Auto
        && node.style.max_height == LayoutDimension::Auto
        && node.style.aspect_ratio.is_none()
        && node.style.margin == crate::LayoutEdges::default()
        && node.style.padding == crate::LayoutEdges::default()
        && node.style.border == crate::LayoutBorder::default()
        && node.style.overflow_x == crate::LayoutOverflow::Visible
        && node.style.overflow_y == crate::LayoutOverflow::Visible
        && node.style.align_self == crate::LayoutAlignSelf::Auto
        && input
            .grid_items
            .get(&node.id)
            .is_none_or(crate::GridItemInput::is_auto)
        && input
            .positioning
            .get(&node.id)
            .is_none_or(|position| position.position == LayoutPosition::Static)
}

pub(super) fn root_html_auto_stretch_empty_item_is_supported(
    input: &LayoutInput,
    node: &crate::LayoutNode,
) -> bool {
    let size_is_auto_or_fixed = |size| {
        matches!(size, LayoutDimension::Auto)
            || matches!(size, LayoutDimension::Fixed(value) if value.is_finite() && value >= 0.0)
    };
    let alignment_is_supported = |alignment| match alignment {
        crate::LayoutAlignSelf::Auto
        | crate::LayoutAlignSelf::Normal
        | crate::LayoutAlignSelf::Stretch
        | crate::LayoutAlignSelf::FlexStart
        | crate::LayoutAlignSelf::FlexEnd
        | crate::LayoutAlignSelf::Center => true,
        crate::LayoutAlignSelf::Position { position, .. } => matches!(
            position,
            crate::ItemAlignmentPosition::Start
                | crate::ItemAlignmentPosition::End
                | crate::ItemAlignmentPosition::FlexStart
                | crate::ItemAlignmentPosition::FlexEnd
                | crate::ItemAlignmentPosition::SelfStart
                | crate::ItemAlignmentPosition::SelfEnd
                | crate::ItemAlignmentPosition::Center
        ),
        crate::LayoutAlignSelf::FirstBaseline | crate::LayoutAlignSelf::LastBaseline => false,
    };
    node.style.display == LayoutDisplay::Block
        && node.children.is_empty()
        && !input
            .text_paragraphs
            .get(&node.id)
            .is_some_and(crate::TextParagraphInput::has_content)
        && node.style.order == 0
        && size_is_auto_or_fixed(node.style.width)
        && size_is_auto_or_fixed(node.style.height)
        && node.style.min_width == LayoutDimension::Auto
        && node.style.max_width == LayoutDimension::Auto
        && node.style.min_height == LayoutDimension::Auto
        && node.style.max_height == LayoutDimension::Auto
        && node.style.aspect_ratio.is_none()
        && node.style.margin == crate::LayoutEdges::default()
        && node.style.padding == crate::LayoutEdges::default()
        && node.style.border == crate::LayoutBorder::default()
        && node.style.overflow_x == crate::LayoutOverflow::Visible
        && node.style.overflow_y == crate::LayoutOverflow::Visible
        && alignment_is_supported(node.style.align_self)
        && alignment_is_supported(node.style.justify_self)
        && input
            .grid_items
            .get(&node.id)
            .is_none_or(crate::GridItemInput::is_auto)
        && input
            .positioning
            .get(&node.id)
            .is_none_or(|position| position.position == LayoutPosition::Static)
}

fn root_html_auto_stretch_grid_is_supported(
    input: &LayoutInput,
    node: &crate::LayoutNode,
    container: &GridContainerInput,
) -> bool {
    let size_is_fixed =
        |size| matches!(size, LayoutDimension::Fixed(value) if value.is_finite() && value >= 0.0);
    let track_is_fixed = |track: &GridTrackSize| matches!(track, GridTrackSize::LengthPx(value) if value.is_finite() && *value >= 0.0);
    let Some(capacity) = container.columns.len().checked_mul(container.rows.len()) else {
        return false;
    };
    node.style.display == LayoutDisplay::Grid
        && size_is_fixed(node.style.width)
        && size_is_fixed(node.style.height)
        && node.style.min_width == LayoutDimension::Auto
        && node.style.max_width == LayoutDimension::Auto
        && node.style.min_height == LayoutDimension::Auto
        && node.style.max_height == LayoutDimension::Auto
        && node.style.aspect_ratio.is_none()
        && node.style.margin == crate::LayoutEdges::default()
        && node.style.padding == crate::LayoutEdges::default()
        && node.style.border == crate::LayoutBorder::default()
        && node.style.overflow_x == crate::LayoutOverflow::Visible
        && node.style.overflow_y == crate::LayoutOverflow::Visible
        && node.style.direction == crate::TextDirection::Ltr
        && input
            .positioning
            .get(&node.id)
            .is_none_or(|position| position.position == LayoutPosition::Static)
        && container.auto_flow == GridAutoFlow::Row
        && !container.columns.is_empty()
        && !container.rows.is_empty()
        && container.columns.iter().all(track_is_fixed)
        && container.rows.iter().all(track_is_fixed)
        && container.columns_auto_repeat.is_none()
        && container.rows_auto_repeat.is_none()
        && container.columns_line_names.iter().all(Vec::is_empty)
        && container.rows_line_names.iter().all(Vec::is_empty)
        && container.template_areas.is_none()
        && container.auto_rows == GridAutoRows::Auto
        && container.auto_columns == GridAutoColumns::Auto
        && node.children.len() <= capacity
}

fn validate_root_html_column_flow_contract(
    node: spinon_core::NodeId,
    container: &crate::GridContainerInput,
    css_math: &root_html_column::CssMathIndex<'_>,
) -> Result<(), LayoutError> {
    if container.template_areas.is_some() {
        return Err(LayoutError::InvalidGridTrackList {
            node,
            property: "grid-template-areas",
        });
    }
    for (property, tracks, line_names, auto_repeat) in [
        (
            "grid-template-columns",
            container.columns.as_slice(),
            container.columns_line_names.as_slice(),
            container.columns_auto_repeat.as_ref(),
        ),
        (
            "grid-template-rows",
            container.rows.as_slice(),
            container.rows_line_names.as_slice(),
            container.rows_auto_repeat.as_ref(),
        ),
    ] {
        if tracks.is_empty()
            || auto_repeat.is_some()
            || line_names.iter().flatten().any(|name| !name.is_empty())
            || tracks.iter().any(|track| {
                !matches!(
                    track,
                    crate::GridTrackSize::LengthPx(value)
                        if value.is_finite() && *value >= 0.0
                )
            })
        {
            return Err(LayoutError::InvalidGridTrackList { node, property });
        }
    }
    if container.auto_flow != crate::GridAutoFlow::Column {
        return Err(LayoutError::UnsupportedGridAutoFlow(node));
    }
    if container.auto_rows != crate::GridAutoRows::Auto {
        return Err(LayoutError::UnsupportedGridAutoRows {
            node,
            reason: "Root HTML column flow requires grid-auto-rows:auto",
        });
    }
    if container.placement_mode == GridPlacementMode::RootHtmlMixedCrossAxisColumnAutoPlacementV1
        && container.auto_columns != crate::GridAutoColumns::Auto
    {
        return Err(LayoutError::UnsupportedGridAutoColumns {
            node,
            reason: "Root HTML mixed column flow requires grid-auto-columns:auto",
        });
    }
    validate_root_html_column_flow_auto_columns(node, &container.auto_columns, css_math)
}

fn validate_root_html_column_flow_auto_columns(
    node: spinon_core::NodeId,
    auto_columns: &crate::GridAutoColumns,
    css_math: &root_html_column::CssMathIndex<'_>,
) -> Result<(), LayoutError> {
    match auto_columns {
        crate::GridAutoColumns::Auto => Ok(()),
        crate::GridAutoColumns::LengthPx(value) if value.is_finite() && *value >= 0.0 => Ok(()),
        crate::GridAutoColumns::LengthPx(_) => Err(LayoutError::InvalidGridTrack {
            node,
            property: "grid-auto-columns",
        }),
        crate::GridAutoColumns::TrackList(tracks) if tracks.is_empty() => {
            Err(LayoutError::InvalidGridTrackList {
                node,
                property: "grid-auto-columns",
            })
        }
        crate::GridAutoColumns::TrackList(tracks) if tracks.len() > GRID_MAX_TRACKS => {
            Err(LayoutError::GridTrackLimitExceeded {
                node,
                property: "grid-auto-columns",
                count: tracks.len(),
                maximum: GRID_MAX_TRACKS,
            })
        }
        crate::GridAutoColumns::TrackList(tracks) => {
            for track in tracks {
                match track {
                    GridTrackSize::LengthPx(value)
                    | GridTrackSize::Percentage(value)
                    | GridTrackSize::Fraction(value)
                        if value.is_finite() && *value >= 0.0 => {}
                    GridTrackSize::Calc(id) => {
                        root_html_column::validate_auto_column_calc(node, *id, css_math)?;
                    }
                    GridTrackSize::LengthPx(_)
                    | GridTrackSize::Percentage(_)
                    | GridTrackSize::Fraction(_) => {
                        return Err(LayoutError::InvalidGridTrack {
                            node,
                            property: "grid-auto-columns",
                        });
                    }
                    _ => {
                        return Err(LayoutError::UnsupportedGridAutoColumns {
                            node,
                            reason: "Root HTML column-flow mode는 direct px, percentage 또는 fraction auto column만 지원합니다",
                        });
                    }
                }
            }
            Ok(())
        }
    }
}

fn validate_root_html_column_flow_container_style(
    node: spinon_core::NodeId,
    style: LayoutStyle,
    container: &crate::GridContainerInput,
    visible_items: usize,
    css_math_values: &[LayoutCssMathValue],
    css_math_by_id: &root_html_column::CssMathIndex<'_>,
) -> Result<(), LayoutError> {
    validate_root_html_implicit_rows_container_style(
        node,
        style,
        container,
        container.rows.len(),
        css_math_values,
        css_math_by_id,
    )?;
    let has_relative_track = matches!(
        &container.auto_columns,
        crate::GridAutoColumns::TrackList(tracks)
            if tracks.iter().any(|track| matches!(track, GridTrackSize::Percentage(_) | GridTrackSize::Fraction(_) | GridTrackSize::Calc(_)))
    );
    if has_relative_track {
        let unsupported_property = if !matches!(
            style.width,
            LayoutDimension::Fixed(value) if value.is_finite() && value >= 0.0
        ) {
            Some("width")
        } else if style.min_width != LayoutDimension::Auto {
            Some("min-width")
        } else if style.max_width != LayoutDimension::Auto {
            Some("max-width")
        } else if style.aspect_ratio.is_some() {
            Some("aspect-ratio")
        } else {
            None
        };
        if let Some(property) = unsupported_property {
            return Err(LayoutError::UnsupportedGridContainerStyle { node, property });
        }
    }
    let required_columns = if container.placement_mode
        == GridPlacementMode::RootHtmlMixedCrossAxisColumnAutoPlacementV1
    {
        container.columns.len()
    } else {
        visible_items
            .div_ceil(container.rows.len())
            .max(container.columns.len())
    };
    let implicit_count = required_columns.saturating_sub(container.columns.len());
    let column_gap =
        resolve_root_html_gap_px(node, "column-gap", style.gap.column, style, css_math_values)?;
    let mut extent = f64::from(column_gap) * required_columns.saturating_sub(1) as f64;
    validate_root_html_extent(node, "column-gap", extent)?;
    for track in &container.columns {
        extent += root_html_track_extent(node, "grid-template-columns", *track, style.width)?;
        validate_root_html_extent(node, "grid-template-columns", extent)?;
    }
    for index in 0..implicit_count {
        let track = match &container.auto_columns {
            crate::GridAutoColumns::Auto => None,
            crate::GridAutoColumns::LengthPx(value) => Some(GridTrackSize::LengthPx(*value)),
            crate::GridAutoColumns::TrackList(tracks) => Some(tracks[index % tracks.len()]),
        };
        if let Some(track) = track {
            extent += match track {
                GridTrackSize::Calc(_) => {
                    root_html_column::calc_track_extent(node, track, style.width, css_math_by_id)?
                }
                _ => root_html_track_extent(node, "grid-auto-columns", track, style.width)?,
            };
            validate_root_html_extent(node, "grid-auto-columns", extent)?;
        }
    }
    Ok(())
}

fn track_is_indefinite_height_safe(track: &GridTrackSize, has_definite_min_height: bool) -> bool {
    match track {
        GridTrackSize::LengthPx(_)
        | GridTrackSize::Auto
        | GridTrackSize::MinContent
        | GridTrackSize::MaxContent => true,
        GridTrackSize::FitContent(GridTrackLengthPercentage::LengthPx(limit)) => {
            has_definite_min_height && limit.is_finite() && *limit >= 0.0
        }
        GridTrackSize::MinMax { min, max } => {
            matches!(
                min,
                GridTrackMinSizingFunction::LengthPx(_)
                    | GridTrackMinSizingFunction::Auto
                    | GridTrackMinSizingFunction::MinContent
                    | GridTrackMinSizingFunction::MaxContent
            ) && matches!(
                max,
                GridTrackMaxSizingFunction::LengthPx(_)
                    | GridTrackMaxSizingFunction::Auto
                    | GridTrackMaxSizingFunction::MinContent
                    | GridTrackMaxSizingFunction::MaxContent
            )
        }
        GridTrackSize::Percentage(_)
        | GridTrackSize::Fraction(_)
        | GridTrackSize::Calc(_)
        | GridTrackSize::FitContent(_) => false,
    }
}

fn validate_template_areas(
    node: NodeId,
    container: &GridContainerInput,
) -> Result<(), LayoutError> {
    let Some(areas) = &container.template_areas else {
        return Ok(());
    };
    let property = "grid-template-areas";
    let has_auto_repeat_axis =
        container.columns_auto_repeat.is_some() || container.rows_auto_repeat.is_some();
    let track_sizing_auto_repeat =
        container.placement_mode == GridPlacementMode::TrackSizing && has_auto_repeat_axis;
    let template_grid_area_tracks = matches!(
        container.placement_mode,
        GridPlacementMode::TemplateGrid
            | GridPlacementMode::TemplateGridImplicitTracks
            | GridPlacementMode::TemplateGridSignedImplicitTracks
            | GridPlacementMode::RootHtmlIntrinsicTrackSizingV1
            | GridPlacementMode::RootHtmlAutoRowStretchV1
    ) && !has_auto_repeat_axis;
    let template_grid_areas_allow_mismatched_tracks = matches!(
        container.placement_mode,
        GridPlacementMode::TemplateGrid
            | GridPlacementMode::TemplateGridImplicitTracks
            | GridPlacementMode::TemplateGridSignedImplicitTracks
    ) && !has_auto_repeat_axis;
    if (!track_sizing_auto_repeat && !template_grid_area_tracks)
        || areas.rows == 0
        || areas.columns == 0
        || usize::from(areas.rows) > GRID_MAX_TRACKS
        || usize::from(areas.columns) > GRID_MAX_TRACKS
    {
        return Err(LayoutError::InvalidGridTrackList { node, property });
    }
    if !template_grid_areas_allow_mismatched_tracks
        && ((container.rows_auto_repeat.is_none()
            && usize::from(areas.rows) != container.rows.len())
            || (container.columns_auto_repeat.is_none()
                && usize::from(areas.columns) != container.columns.len()))
    {
        return Err(LayoutError::InvalidGridTrackList { node, property });
    }

    let mut metadata_bytes = areas
        .areas
        .len()
        .checked_mul(std::mem::size_of::<GridTemplateAreaInput>())
        .filter(|bytes| *bytes <= MAX_GRID_LINE_METADATA_BYTES)
        .ok_or(LayoutError::InvalidGridTrackList { node, property })?;
    let mut names = std::collections::HashSet::new();
    names
        .try_reserve(areas.areas.len())
        .map_err(|_| LayoutError::GridAllocationFailure { node, property })?;
    for area in &areas.areas {
        if area.name.is_empty()
            || area.name.as_bytes().contains(&0)
            || area.row_start >= area.row_end
            || area.row_end > areas.rows
            || area.column_start >= area.column_end
            || area.column_end > areas.columns
            || !names.insert(area.name.as_str())
        {
            return Err(LayoutError::InvalidGridTrackList { node, property });
        }
        metadata_bytes = metadata_bytes
            .checked_add(area.name.len())
            .filter(|bytes| *bytes <= MAX_GRID_LINE_METADATA_BYTES)
            .ok_or(LayoutError::InvalidGridTrackList { node, property })?;
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct AutoRepeatAxisContext<'a> {
    style: &'a LayoutStyle,
    percentage_basis_is_definite: bool,
    root_html_auto_repeat_percentage_minimum: bool,
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    fixture_cyclic_percentage_auto_repeat: bool,
}

#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
pub(super) fn fixture_cyclic_percentage_auto_repeat_trace_scene(
    input: &LayoutInput,
    node: &crate::LayoutNode,
    container: &GridContainerInput,
) -> bool {
    // 짝이 되는 definite control도 fixture trace에 포함합니다. Validation에서는
    // indefinite target만 cyclic-percentage opt-in으로 허용합니다.
    fixture_cyclic_percentage_auto_repeat_scene(input, node, container, true)
}

#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
fn fixture_cyclic_percentage_auto_repeat_allowed(
    input: &LayoutInput,
    node: &crate::LayoutNode,
    container: &GridContainerInput,
) -> bool {
    fixture_cyclic_percentage_auto_repeat_scene(input, node, container, false)
}

#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
fn fixture_cyclic_percentage_auto_repeat_scene(
    input: &LayoutInput,
    node: &crate::LayoutNode,
    container: &GridContainerInput,
    allow_definite_control: bool,
) -> bool {
    if cyclic_percentage_auto_repeat_rows::fixture_cyclic_percentage_auto_repeat_generalized_rows_scene(
        input,
        node,
        container,
        allow_definite_control,
    ) {
        return true;
    }
    if input.root != node.id || input.nodes.len() != 2 || node.children.len() != 1 {
        return false;
    }
    let Some(item_id) = node.children.first().copied() else {
        return false;
    };
    let Some(item) = input.nodes.iter().find(|candidate| candidate.id == item_id) else {
        return false;
    };
    let row_axis = container.rows_auto_repeat.is_some();
    let (fixture_width, fixture_height) = if row_axis {
        let height = match node.style.height {
            LayoutDimension::MaxContent => LayoutDimension::MaxContent,
            LayoutDimension::Fixed(40.0) if allow_definite_control => LayoutDimension::Fixed(40.0),
            _ => return false,
        };
        (LayoutDimension::Fixed(24.0), height)
    } else {
        let width = match node.style.width {
            LayoutDimension::MaxContent => LayoutDimension::MaxContent,
            LayoutDimension::Fixed(40.0) if allow_definite_control => LayoutDimension::Fixed(40.0),
            _ => return false,
        };
        (width, LayoutDimension::Auto)
    };
    let expected_root_style = LayoutStyle {
        display: LayoutDisplay::Grid,
        box_sizing: if row_axis {
            LayoutBoxSizing::ContentBox
        } else {
            LayoutBoxSizing::BorderBox
        },
        width: fixture_width,
        height: fixture_height,
        flex_direction: crate::FlexDirection::Row,
        flex_shrink: 1.0,
        align_content: Some(crate::LayoutAlignContent::Position {
            position: crate::ContentAlignmentPosition::Start,
            safety: None,
        }),
        justify_content: crate::LayoutJustifyContent::Position {
            position: crate::JustifyContentPosition::Start,
            safety: None,
        },
        ..LayoutStyle::default()
    };
    let expected_item_style = LayoutStyle {
        display: LayoutDisplay::Block,
        width: LayoutDimension::Fixed(24.0),
        height: LayoutDimension::Fixed(16.0),
        min_width: if row_axis {
            LayoutDimension::Fixed(0.0)
        } else {
            LayoutDimension::Auto
        },
        min_height: if row_axis {
            LayoutDimension::Fixed(0.0)
        } else {
            LayoutDimension::Auto
        },
        flex_direction: crate::FlexDirection::Row,
        flex_shrink: 1.0,
        align_content: Some(crate::LayoutAlignContent::Normal),
        ..LayoutStyle::default()
    };
    let (tracks, repeat, line_names, other_tracks, other_repeat, other_line_names) = if row_axis {
        (
            &container.rows,
            container.rows_auto_repeat.as_ref(),
            &container.rows_line_names,
            &container.columns,
            container.columns_auto_repeat.as_ref(),
            &container.columns_line_names,
        )
    } else {
        (
            &container.columns,
            container.columns_auto_repeat.as_ref(),
            &container.columns_line_names,
            &container.rows,
            container.rows_auto_repeat.as_ref(),
            &container.rows_line_names,
        )
    };
    let placement_matches = if row_axis {
        input.grid_items.len() == 1
            && input.grid_items.get(&item_id)
                == Some(&crate::GridItemInput {
                    row_start: GridPlacementInput::Line(1),
                    row_end: GridPlacementInput::Auto,
                    column_start: GridPlacementInput::Line(1),
                    column_end: GridPlacementInput::Auto,
                })
    } else {
        input.grid_items.is_empty()
    };
    node.style == expected_root_style
        && container.placement_mode == crate::GridPlacementMode::TrackSizing
        && tracks.len() == 1
        && matches!(
            tracks[0],
            GridTrackSize::MinMax {
                min: GridTrackMinSizingFunction::LengthPx(0.0),
                max: GridTrackMaxSizingFunction::Percentage(0.5),
            }
        )
        && repeat.is_some_and(|repeat| {
            repeat.mode == GridAutoRepeatMode::AutoFill
                && repeat.start == 0
                && repeat.end == 1
                && repeat.line_names.iter().all(Vec::is_empty)
        })
        && line_names.iter().all(Vec::is_empty)
        && other_tracks.as_slice()
            == if row_axis {
                &[GridTrackSize::LengthPx(24.0)][..]
            } else {
                &[GridTrackSize::Auto][..]
            }
        && other_repeat.is_none()
        && other_line_names.iter().all(Vec::is_empty)
        && container.template_areas.is_none()
        && container.auto_flow == crate::GridAutoFlow::Row
        && container.auto_rows == crate::GridAutoRows::Auto
        && container.auto_columns == crate::GridAutoColumns::Auto
        && item.children.is_empty()
        && item.style == expected_item_style
        && placement_matches
        && input.positioning.len() == 2
        && input
            .positioning
            .values()
            .all(|positioning| positioning.position == crate::LayoutPosition::Static)
}

fn validate_auto_repeat_axis(
    node: NodeId,
    property: &'static str,
    tracks: &[GridTrackSize],
    outer_line_names: &[Vec<String>],
    auto_repeat: Option<&GridAutoRepeat>,
    context: AutoRepeatAxisContext<'_>,
    css_math: &[crate::LayoutCssMathValue],
) -> Result<(), LayoutError> {
    let Some(auto_repeat) = auto_repeat else {
        return Ok(());
    };
    if auto_repeat.start >= auto_repeat.end || auto_repeat.end > tracks.len() {
        return Err(LayoutError::InvalidGridTrackList { node, property });
    }
    let repeated_track_count = auto_repeat.end - auto_repeat.start;
    let outer_line_name_count = auto_repeat_axis_outer_line_count(tracks, auto_repeat);
    let has_authored_names = outer_line_names
        .iter()
        .chain(&auto_repeat.line_names)
        .any(|group| !group.is_empty());
    let has_repeated_names = auto_repeat.line_names.iter().any(|group| !group.is_empty());
    if outer_line_name_count.is_none_or(|count| {
        (has_authored_names && outer_line_names.len() != count)
            || (!outer_line_names.is_empty() && outer_line_names.len() != count)
            || (has_repeated_names && auto_repeat.line_names.len() != repeated_track_count + 1)
            || (!auto_repeat.line_names.is_empty()
                && auto_repeat.line_names.len() != repeated_track_count + 1)
    }) {
        return Err(LayoutError::InvalidGridTrackList { node, property });
    }
    let prefix = &tracks[..auto_repeat.start];
    let repeat_tracks = &tracks[auto_repeat.start..auto_repeat.end];
    let suffix = &tracks[auto_repeat.end..];
    let neighbors_supported = auto_repeat_neighbor_tracks_are_supported(
        node,
        prefix,
        suffix,
        property,
        auto_repeat.mode,
        context,
        css_math,
    );
    let repeat_tracks_supported = repeat_tracks.iter().all(|track| {
        auto_repeat_track_has_supported_fixed_size(track, node, property, context, css_math)
    });
    if !neighbors_supported || !repeat_tracks_supported {
        return Err(LayoutError::InvalidGridTrackList { node, property });
    }
    Ok(())
}

/// Taffy sums flexible track factors in `f32` during track sizing. Bound that sum before Taffy
/// expands an auto-repeat so a valid finite input cannot turn the sum into infinity there.
fn validate_grid_flex_factor_upper_bound(
    node: NodeId,
    property: &'static str,
    tracks: &[GridTrackSize],
    auto_repeat: Option<&GridAutoRepeat>,
) -> Result<(), LayoutError> {
    let mut factor_sum = 0.0_f32;
    let mut add_factor = |factor: f32| -> bool {
        if !factor.is_finite() || factor < 0.0 {
            return false;
        }
        let sum = factor_sum + factor;
        if !sum.is_finite() {
            return false;
        }
        factor_sum = sum;
        true
    };

    let repeated_range = auto_repeat.map(|repeat| repeat.start..repeat.end);
    for (index, track) in tracks.iter().enumerate() {
        if repeated_range
            .as_ref()
            .is_some_and(|range| range.contains(&index))
        {
            continue;
        }
        if !add_factor(grid_track_flex_factor(*track)) {
            return Err(LayoutError::InvalidGridTrackList { node, property });
        }
    }

    if let Some(auto_repeat) = auto_repeat {
        let Some(pattern) = tracks.get(auto_repeat.start..auto_repeat.end) else {
            return Err(LayoutError::InvalidGridTrackList { node, property });
        };
        if pattern.is_empty() {
            return Err(LayoutError::InvalidGridTrackList { node, property });
        }

        // Taffy preserves all tracks before the auto-repeat and clamps its expanded grid to
        // GRID_MAX_TRACKS. Count every remaining slot as repeatable; suffix tracks are already
        // included above, making this an upper bound even when Taffy truncates that suffix.
        let maximum_repeated_track_count = GRID_MAX_TRACKS.saturating_sub(auto_repeat.start);
        for repeated_index in 0..maximum_repeated_track_count {
            let track = pattern[repeated_index % pattern.len()];
            if !add_factor(grid_track_flex_factor(track)) {
                return Err(LayoutError::InvalidGridTrackList { node, property });
            }
        }
    }

    Ok(())
}

fn grid_track_flex_factor(track: GridTrackSize) -> f32 {
    match track {
        GridTrackSize::Fraction(factor)
        | GridTrackSize::MinMax {
            max: GridTrackMaxSizingFunction::Fraction(factor),
            ..
        } => factor,
        _ => 0.0,
    }
}

fn validate_grid_line_metadata(
    node: NodeId,
    container: &GridContainerInput,
    input: &LayoutInput,
    index: &BTreeMap<NodeId, usize>,
) -> Result<(), LayoutError> {
    let valid_column_line_names = match container.columns_auto_repeat.as_ref() {
        Some(auto_repeat) => {
            auto_repeat_axis_outer_line_count(&container.columns, auto_repeat).is_some_and(
                |count| {
                    container.columns_line_names.is_empty()
                        || container.columns_line_names.len() == count
                },
            ) && (auto_repeat.line_names.is_empty()
                || auto_repeat.line_names.len()
                    == auto_repeat
                        .end
                        .saturating_sub(auto_repeat.start)
                        .saturating_add(1))
        }
        None => {
            container.columns_line_names.is_empty()
                || container.columns.len().checked_add(1)
                    == Some(container.columns_line_names.len())
        }
    };
    let valid_row_line_names = match container.rows_auto_repeat.as_ref() {
        Some(auto_repeat) => {
            auto_repeat_axis_outer_line_count(&container.rows, auto_repeat).is_some_and(|count| {
                container.rows_line_names.is_empty() || container.rows_line_names.len() == count
            }) && (auto_repeat.line_names.is_empty()
                || auto_repeat.line_names.len()
                    == auto_repeat
                        .end
                        .saturating_sub(auto_repeat.start)
                        .saturating_add(1))
        }
        None => {
            container.rows_line_names.is_empty()
                || container.rows.len().checked_add(1) == Some(container.rows_line_names.len())
        }
    };
    let property = if !valid_column_line_names {
        "grid-template-columns"
    } else {
        "grid-template-rows"
    };
    if !valid_column_line_names || !valid_row_line_names {
        return Err(LayoutError::InvalidGridTrackList { node, property });
    }

    if container.columns_auto_repeat.is_none() && container.rows_auto_repeat.is_none() {
        return Ok(());
    };
    validate_auto_repeat_line_metadata_budget(node, container, input, index)
}

fn validate_auto_repeat_line_metadata_budget(
    node: NodeId,
    container: &GridContainerInput,
    input: &LayoutInput,
    index: &BTreeMap<NodeId, usize>,
) -> Result<(), LayoutError> {
    let mut source_bytes = 0_usize;
    let mut expanded_bytes_total = 0_usize;
    for (property, line_names, auto_repeat) in [
        (
            "grid-template-columns",
            &container.columns_line_names,
            container.columns_auto_repeat.as_ref(),
        ),
        (
            "grid-template-rows",
            &container.rows_line_names,
            container.rows_auto_repeat.as_ref(),
        ),
    ] {
        let mut bytes = grid_line_name_groups_metadata_bytes(line_names.iter())
            .ok_or(LayoutError::InvalidGridTrackList { node, property })?;
        if let Some(auto_repeat) = auto_repeat {
            let repeated_bytes =
                grid_line_name_groups_metadata_bytes(auto_repeat.line_names.iter())
                    .ok_or(LayoutError::InvalidGridTrackList { node, property })?;
            bytes = bytes
                .checked_add(repeated_bytes)
                .ok_or(LayoutError::InvalidGridTrackList { node, property })?;
            if !auto_repeat.line_names.is_empty() {
                let repeated_track_count = auto_repeat
                    .end
                    .checked_sub(auto_repeat.start)
                    .filter(|count| *count > 0)
                    .ok_or(LayoutError::InvalidGridTrackList { node, property })?;
                let maximum_repeat_count = GRID_MAX_TRACKS / repeated_track_count;
                let expanded_bytes = repeated_bytes
                    .checked_mul(maximum_repeat_count)
                    .ok_or(LayoutError::InvalidGridTrackList { node, property })?;
                expanded_bytes_total = expanded_bytes_total
                    .checked_add(expanded_bytes)
                    .ok_or(LayoutError::InvalidGridTrackList { node, property })?;
            }
        }
        source_bytes = source_bytes
            .checked_add(bytes)
            .ok_or(LayoutError::InvalidGridTrackList { node, property })?;
    }

    let grid_node = &input.nodes[index[&node]];
    for child in &grid_node.children {
        let Some(item) = input.grid_items.get(child) else {
            continue;
        };
        for placement in [
            &item.row_start,
            &item.row_end,
            &item.column_start,
            &item.column_end,
        ] {
            let name = match placement {
                GridPlacementInput::NamedLine { name, .. }
                | GridPlacementInput::SpanNamed { name, .. } => Some(name),
                GridPlacementInput::Auto
                | GridPlacementInput::Line(_)
                | GridPlacementInput::Span(_) => None,
            };
            if let Some(name) = name {
                if name.is_empty() {
                    return Err(LayoutError::InvalidGridPlacement {
                        node: *child,
                        property: "grid-placement",
                        reason: "named line 이름은 비어 있을 수 없습니다",
                    });
                }
                source_bytes = source_bytes
                    .checked_add(std::mem::size_of::<String>())
                    .and_then(|bytes| bytes.checked_add(name.len()))
                    .ok_or(LayoutError::InvalidGridTrackList {
                        node,
                        property: "grid-template-columns",
                    })?;
            }
        }
    }
    if source_bytes > MAX_GRID_LINE_METADATA_BYTES
        || expanded_bytes_total > MAX_EXPANDED_GRID_LINE_METADATA_BYTES
    {
        return Err(LayoutError::InvalidGridTrackList {
            node,
            property: if container.columns_auto_repeat.is_some() {
                "grid-template-columns"
            } else {
                "grid-template-rows"
            },
        });
    }
    Ok(())
}

fn grid_line_name_groups_metadata_bytes<'a>(
    groups: impl Iterator<Item = &'a Vec<String>>,
) -> Option<usize> {
    let mut bytes = 0_usize;
    for group in groups {
        bytes = bytes.checked_add(std::mem::size_of::<Vec<String>>())?;
        for name in group {
            if name.is_empty() {
                return None;
            }
            bytes = bytes
                .checked_add(std::mem::size_of::<String>())?
                .checked_add(name.len())?;
        }
    }
    Some(bytes)
}

fn auto_repeat_axis_outer_line_count(
    tracks: &[GridTrackSize],
    auto_repeat: &GridAutoRepeat,
) -> Option<usize> {
    let repeated_track_count = auto_repeat.end.checked_sub(auto_repeat.start)?;
    tracks
        .len()
        .checked_sub(repeated_track_count)?
        .checked_add(2)
}

fn validate_tracks(
    node: NodeId,
    property: &'static str,
    tracks: &[GridTrackSize],
    allow_intrinsic: bool,
    allow_auto: bool,
    allow_root_html_bounded_minmax: bool,
    allow_root_html_fit_content: bool,
) -> Result<(), LayoutError> {
    if tracks.is_empty() {
        return if allow_intrinsic {
            Ok(())
        } else {
            Err(LayoutError::InvalidGridTrackList { node, property })
        };
    }
    if tracks.len() > GRID_MAX_TRACKS {
        return Err(LayoutError::GridTrackLimitExceeded {
            node,
            property,
            count: tracks.len(),
            maximum: GRID_MAX_TRACKS,
        });
    }
    for track in tracks {
        let valid = match track {
            GridTrackSize::LengthPx(value) | GridTrackSize::Percentage(value) => {
                value.is_finite() && *value >= 0.0
            }
            GridTrackSize::Fraction(value) => value.is_finite() && *value >= 0.0,
            GridTrackSize::Calc(_) => allow_intrinsic,
            GridTrackSize::Auto => allow_intrinsic || allow_auto,
            GridTrackSize::MinContent | GridTrackSize::MaxContent => allow_intrinsic,
            GridTrackSize::MinMax { min, max } => {
                (allow_intrinsic
                    && valid_min_track_sizing_function(*min)
                    && valid_max_track_sizing_function(*max))
                    || (allow_root_html_bounded_minmax
                        && valid_root_html_bounded_minmax(*min, *max))
            }
            GridTrackSize::FitContent(value) => {
                (allow_intrinsic && valid_grid_track_length_percentage(*value))
                    || (allow_root_html_fit_content
                        && matches!(
                            value,
                            GridTrackLengthPercentage::LengthPx(limit)
                                | GridTrackLengthPercentage::Percentage(limit)
                                if limit.is_finite() && *limit >= 0.0
                        ))
                    || (allow_root_html_fit_content
                        && matches!(value, GridTrackLengthPercentage::Calc(_)))
            }
        };
        if !valid {
            return Err(LayoutError::InvalidGridTrack { node, property });
        }
    }
    Ok(())
}

fn valid_root_html_bounded_minmax(
    min: GridTrackMinSizingFunction,
    max: GridTrackMaxSizingFunction,
) -> bool {
    if min == GridTrackMinSizingFunction::Auto {
        return matches!(max, GridTrackMaxSizingFunction::Fraction(value) if value.is_finite() && value >= 0.0);
    }
    let valid_min = match min {
        GridTrackMinSizingFunction::LengthPx(value)
        | GridTrackMinSizingFunction::Percentage(value) => value.is_finite() && value >= 0.0,
        _ => false,
    };
    let valid_max = match max {
        GridTrackMaxSizingFunction::LengthPx(value)
        | GridTrackMaxSizingFunction::Percentage(value)
        | GridTrackMaxSizingFunction::Fraction(value) => value.is_finite() && value >= 0.0,
        _ => false,
    };
    valid_min && valid_max
}

fn valid_grid_track_length_percentage(value: GridTrackLengthPercentage) -> bool {
    match value {
        GridTrackLengthPercentage::LengthPx(value)
        | GridTrackLengthPercentage::Percentage(value) => value.is_finite() && value >= 0.0,
        GridTrackLengthPercentage::Calc(_) => true,
    }
}

fn auto_repeat_track_has_supported_fixed_size(
    track: &GridTrackSize,
    node: NodeId,
    property: &'static str,
    context: AutoRepeatAxisContext<'_>,
    css_math: &[crate::LayoutCssMathValue],
) -> bool {
    match track {
        GridTrackSize::LengthPx(value) => value.is_finite() && *value >= 0.0,
        GridTrackSize::Percentage(value) => {
            value.is_finite()
                && *value >= 0.0
                && definite_auto_repeat_content_basis(context, property)
                    .is_some_and(|basis| (value * basis).is_finite())
        }
        GridTrackSize::MinMax {
            min: GridTrackMinSizingFunction::LengthPx(value),
            max,
        } => {
            value.is_finite()
                && *value >= 0.0
                && auto_repeat_maximum_is_supported(*max, node, property, context, css_math)
        }
        GridTrackSize::MinMax {
            min: GridTrackMinSizingFunction::Percentage(value),
            max,
        } => {
            let basis = if context.root_html_auto_repeat_percentage_minimum {
                definite_auto_repeat_content_basis(context, property)
            } else {
                explicit_positive_content_axis(context.style, property)
            };
            value.is_finite()
                && *value >= 0.0
                && basis.is_some_and(|basis| (value * basis).is_finite())
                && auto_repeat_maximum_is_supported(*max, node, property, context, css_math)
        }
        GridTrackSize::MinMax {
            min: GridTrackMinSizingFunction::Calc(id),
            max,
        } => {
            context.percentage_basis_is_definite
                && auto_repeat_minimum_calc_is_supported(*id, node, property, css_math)
                && auto_repeat_maximum_is_supported(*max, node, property, context, css_math)
        }
        GridTrackSize::MinMax {
            min:
                GridTrackMinSizingFunction::Auto
                | GridTrackMinSizingFunction::MinContent
                | GridTrackMinSizingFunction::MaxContent,
            max,
        } => auto_repeat_fixed_maximum_is_supported(*max, node, property, context, css_math),
        _ => false,
    }
}

fn auto_repeat_fixed_maximum_is_supported(
    value: GridTrackMaxSizingFunction,
    node: NodeId,
    property: &'static str,
    context: AutoRepeatAxisContext<'_>,
    css_math: &[crate::LayoutCssMathValue],
) -> bool {
    match value {
        GridTrackMaxSizingFunction::LengthPx(value) => value.is_finite() && value >= 0.0,
        GridTrackMaxSizingFunction::Percentage(value) => {
            value.is_finite()
                && value >= 0.0
                && definite_auto_repeat_content_basis(context, property)
                    .is_some_and(|basis| (value * basis).is_finite())
        }
        GridTrackMaxSizingFunction::Calc(id) => {
            context.percentage_basis_is_definite
                && auto_repeat_maximum_calc_is_supported(id, node, property, context, css_math)
        }
        GridTrackMaxSizingFunction::Fraction(_)
        | GridTrackMaxSizingFunction::Auto
        | GridTrackMaxSizingFunction::MinContent
        | GridTrackMaxSizingFunction::MaxContent => false,
    }
}

fn auto_repeat_maximum_is_supported(
    value: GridTrackMaxSizingFunction,
    node: NodeId,
    property: &'static str,
    context: AutoRepeatAxisContext<'_>,
    css_math: &[crate::LayoutCssMathValue],
) -> bool {
    match value {
        GridTrackMaxSizingFunction::LengthPx(value)
        | GridTrackMaxSizingFunction::Fraction(value) => value.is_finite() && value >= 0.0,
        GridTrackMaxSizingFunction::Percentage(value) => {
            #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
            let cyclic_percentage_auto_repeat_fixture =
                context.fixture_cyclic_percentage_auto_repeat;
            #[cfg(not(feature = "c11-4-grid-track-sizing-fixture-test"))]
            let cyclic_percentage_auto_repeat_fixture = false;
            value.is_finite()
                && value >= 0.0
                && (cyclic_percentage_auto_repeat_fixture
                    || definite_auto_repeat_content_basis(context, property)
                        .is_some_and(|basis| (value * basis).is_finite()))
        }
        GridTrackMaxSizingFunction::Calc(id) => {
            context.percentage_basis_is_definite
                && auto_repeat_maximum_calc_is_supported(id, node, property, context, css_math)
        }
        GridTrackMaxSizingFunction::Auto
        | GridTrackMaxSizingFunction::MinContent
        | GridTrackMaxSizingFunction::MaxContent => false,
    }
}

fn explicit_positive_content_axis(style: &LayoutStyle, property: &str) -> Option<f32> {
    let (dimension, minimum, maximum, ..) = content_axis_properties(style, property)?;
    if minimum != LayoutDimension::Fixed(0.0) || maximum != LayoutDimension::Auto {
        return None;
    }
    fixed_content_axis_size(style, property, dimension)
}

fn explicit_positive_neighbor_content_axis(style: &LayoutStyle, property: &str) -> Option<f32> {
    let (dimension, minimum, maximum, ..) = content_axis_properties(style, property)?;
    if !matches!(minimum, LayoutDimension::Fixed(0.0) | LayoutDimension::Auto)
        || maximum != LayoutDimension::Auto
    {
        return None;
    }
    fixed_content_axis_size(style, property, dimension)
}

fn definite_auto_repeat_content_basis(
    context: AutoRepeatAxisContext<'_>,
    property: &str,
) -> Option<f32> {
    if !context.percentage_basis_is_definite {
        return None;
    }
    let (dimension, minimum, maximum, ..) = content_axis_properties(context.style, property)?;
    // Auto-repeat count는 definite preferred size를 사용합니다. 초기 `auto` minimum은 명시된
    // fixed preferred size를 indefinite로 만들지 않습니다. authored clamp는 계속 거부하도록
    // 기본 min/max 조합으로만 허용합니다.
    if (minimum != LayoutDimension::Auto && minimum != LayoutDimension::Fixed(0.0))
        || maximum != LayoutDimension::Auto
    {
        return None;
    }
    fixed_content_axis_size(context.style, property, dimension)
}

fn content_axis_properties(
    style: &LayoutStyle,
    property: &str,
) -> Option<(
    LayoutDimension,
    LayoutDimension,
    LayoutDimension,
    LayoutLengthPercentage,
    LayoutLengthPercentage,
    f32,
    f32,
)> {
    match property {
        "grid-template-columns" => Some((
            style.width,
            style.min_width,
            style.max_width,
            style.padding.left,
            style.padding.right,
            style.border.left,
            style.border.right,
        )),
        "grid-template-rows" => Some((
            style.height,
            style.min_height,
            style.max_height,
            style.padding.top,
            style.padding.bottom,
            style.border.top,
            style.border.bottom,
        )),
        _ => None,
    }
}

fn fixed_content_axis_size(
    style: &LayoutStyle,
    property: &str,
    dimension: LayoutDimension,
) -> Option<f32> {
    let (_, _, _, padding_start, padding_end, border_start, border_end) =
        content_axis_properties(style, property)?;
    let LayoutDimension::Fixed(dimension) = dimension else {
        return None;
    };
    if !dimension.is_finite() || dimension <= 0.0 {
        return None;
    }
    let content_size = match style.box_sizing {
        LayoutBoxSizing::ContentBox => dimension,
        LayoutBoxSizing::BorderBox => {
            let LayoutLengthPercentage::LengthPx(padding_start) = padding_start else {
                return None;
            };
            let LayoutLengthPercentage::LengthPx(padding_end) = padding_end else {
                return None;
            };
            if !padding_start.is_finite()
                || !padding_end.is_finite()
                || padding_start < 0.0
                || padding_end < 0.0
            {
                return None;
            }
            dimension - padding_start - padding_end - border_start - border_end
        }
    };
    (content_size.is_finite() && content_size > 0.0).then_some(content_size)
}

fn auto_repeat_minimum_calc_is_supported(
    id: crate::LayoutCalcId,
    node: NodeId,
    property: &'static str,
    css_math: &[crate::LayoutCssMathValue],
) -> bool {
    let math_property = match property {
        "grid-template-columns" => LayoutCssMathProperty::GridTemplateColumns,
        "grid-template-rows" => LayoutCssMathProperty::GridTemplateRows,
        _ => return false,
    };
    let Some(value) = css_math.iter().find(|value| value.id == id) else {
        return false;
    };
    if value.node_id != node || value.property != math_property {
        return false;
    }
    let LayoutCssMath::Sum(terms) = &value.expression else {
        return false;
    };
    let [first, second] = terms.as_slice() else {
        return false;
    };
    let (length, percentage) = match (first, second) {
        (LayoutCssMath::LengthPx(length), LayoutCssMath::Percentage(percentage))
        | (LayoutCssMath::Percentage(percentage), LayoutCssMath::LengthPx(length)) => {
            (length, percentage)
        }
        _ => return false,
    };
    length.is_finite() && *length > 0.0 && percentage.is_finite() && *percentage >= 0.0
}

fn auto_repeat_maximum_calc_is_supported(
    id: crate::LayoutCalcId,
    node: NodeId,
    property: &'static str,
    context: AutoRepeatAxisContext<'_>,
    css_math: &[crate::LayoutCssMathValue],
) -> bool {
    let Some(basis) = explicit_positive_content_axis(context.style, property) else {
        return false;
    };
    let math_property = match property {
        "grid-template-columns" => LayoutCssMathProperty::GridTemplateColumns,
        "grid-template-rows" => LayoutCssMathProperty::GridTemplateRows,
        _ => return false,
    };
    let Some(value) = css_math.iter().find(|value| value.id == id) else {
        return false;
    };
    if value.node_id != node || value.property != math_property {
        return false;
    }
    let LayoutCssMath::Sum(terms) = &value.expression else {
        return false;
    };
    let [first, second] = terms.as_slice() else {
        return false;
    };
    let (length, percentage) = match (first, second) {
        (LayoutCssMath::LengthPx(length), LayoutCssMath::Percentage(percentage))
        | (LayoutCssMath::Percentage(percentage), LayoutCssMath::LengthPx(length)) => {
            (length, percentage)
        }
        _ => return false,
    };
    let resolved = f64::from(*length) + f64::from(*percentage) * f64::from(basis);
    length.is_finite()
        && *length > 0.0
        && percentage.is_finite()
        && *percentage >= 0.0
        && resolved.is_finite()
}

fn auto_repeat_neighbor_tracks_are_supported(
    node: NodeId,
    prefix: &[GridTrackSize],
    suffix: &[GridTrackSize],
    property: &'static str,
    mode: GridAutoRepeatMode,
    context: AutoRepeatAxisContext<'_>,
    css_math: &[crate::LayoutCssMathValue],
) -> bool {
    let neighbors = prefix.iter().chain(suffix);
    let has_percentage = neighbors.clone().any(|track| match track {
        GridTrackSize::Percentage(_) | GridTrackSize::Calc(_) => true,
        GridTrackSize::MinMax { min, max } => {
            matches!(min, GridTrackMinSizingFunction::Percentage(_))
                || matches!(max, GridTrackMaxSizingFunction::Percentage(_))
        }
        _ => false,
    });
    let basis = if has_percentage {
        if !context.percentage_basis_is_definite {
            return false;
        }
        let Some(basis) = explicit_positive_neighbor_content_axis(context.style, property) else {
            return false;
        };
        Some(basis)
    } else {
        None
    };
    let math_property = match property {
        "grid-template-columns" => LayoutCssMathProperty::GridTemplateColumns,
        "grid-template-rows" => LayoutCssMathProperty::GridTemplateRows,
        _ => return false,
    };
    let mut resolved_neighbor_sum = 0.0_f64;
    for (neighbor_index, track) in neighbors.enumerate() {
        let resolved = match track {
            GridTrackSize::LengthPx(value) if value.is_finite() && *value >= 0.0 => {
                f64::from(*value)
            }
            GridTrackSize::MinMax {
                min: GridTrackMinSizingFunction::LengthPx(minimum),
                max: GridTrackMaxSizingFunction::LengthPx(maximum),
            } if minimum.is_finite()
                && *minimum >= 0.0
                && maximum.is_finite()
                && *maximum >= 0.0 =>
            {
                f64::from(minimum.max(*maximum))
            }
            GridTrackSize::MinMax {
                min: GridTrackMinSizingFunction::LengthPx(minimum),
                max: GridTrackMaxSizingFunction::MaxContent,
            } if minimum.is_finite() && *minimum >= 0.0 => f64::from(*minimum),
            GridTrackSize::MinMax {
                min: GridTrackMinSizingFunction::Percentage(minimum),
                max: GridTrackMaxSizingFunction::MaxContent,
            } => {
                let Some(minimum) = resolved_auto_repeat_neighbor_percentage(*minimum, basis)
                else {
                    return false;
                };
                minimum
            }
            GridTrackSize::MinMax {
                min: GridTrackMinSizingFunction::MinContent,
                max: GridTrackMaxSizingFunction::LengthPx(maximum),
            } if property == "grid-template-columns"
                && matches!(
                    mode,
                    GridAutoRepeatMode::AutoFill | GridAutoRepeatMode::AutoFit
                )
                && suffix.len() == 1
                && neighbor_index == prefix.len()
                && maximum.is_finite()
                && *maximum >= 0.0 =>
            {
                f64::from(*maximum)
            }
            GridTrackSize::MinMax {
                min: GridTrackMinSizingFunction::LengthPx(minimum),
                max: GridTrackMaxSizingFunction::Auto,
            } if property == "grid-template-columns"
                && suffix.len() == 1
                && neighbor_index == prefix.len()
                && minimum.is_finite()
                && *minimum >= 0.0 =>
            {
                f64::from(*minimum)
            }
            GridTrackSize::MinMax {
                min: GridTrackMinSizingFunction::Percentage(minimum),
                max: GridTrackMaxSizingFunction::Auto,
            } if property == "grid-template-columns"
                && suffix.len() == 1
                && neighbor_index == prefix.len() =>
            {
                let Some(minimum) = resolved_auto_repeat_neighbor_percentage(*minimum, basis)
                else {
                    return false;
                };
                minimum
            }
            GridTrackSize::Percentage(value) if value.is_finite() && *value >= 0.0 => {
                let Some(basis) = basis else {
                    return false;
                };
                let resolved = f64::from(*value) * f64::from(basis);
                if !resolved.is_finite() || resolved > f64::from(f32::MAX) {
                    return false;
                }
                resolved
            }
            GridTrackSize::MinMax {
                min: GridTrackMinSizingFunction::LengthPx(minimum),
                max: GridTrackMaxSizingFunction::Fraction(factor),
            } if minimum.is_finite() && *minimum >= 0.0 && factor.is_finite() && *factor >= 0.0 => {
                f64::from(*minimum)
            }
            GridTrackSize::MinMax {
                min: GridTrackMinSizingFunction::Percentage(minimum),
                max: GridTrackMaxSizingFunction::Fraction(factor),
            } if factor.is_finite() && *factor >= 0.0 => {
                let Some(minimum) = resolved_auto_repeat_neighbor_percentage(*minimum, basis)
                else {
                    return false;
                };
                minimum
            }
            GridTrackSize::MinMax { min, max }
                if matches!(
                    min,
                    GridTrackMinSizingFunction::LengthPx(_)
                        | GridTrackMinSizingFunction::Percentage(_)
                ) && matches!(
                    max,
                    GridTrackMaxSizingFunction::LengthPx(_)
                        | GridTrackMaxSizingFunction::Percentage(_)
                ) =>
            {
                let Some(minimum) = resolved_auto_repeat_neighbor_minimum(*min, basis) else {
                    return false;
                };
                let Some(maximum) = resolved_auto_repeat_neighbor_maximum(*max, basis) else {
                    return false;
                };
                minimum.max(maximum)
            }
            GridTrackSize::Calc(id) => {
                let Some(basis) = basis else {
                    return false;
                };
                let mut matches = css_math.iter().filter(|value| value.id == *id);
                let Some(value) = matches.next() else {
                    return false;
                };
                if matches.next().is_some()
                    || value.node_id != node
                    || value.property != math_property
                {
                    return false;
                }
                let Some((length, percentage)) = auto_repeat_neighbor_calc_terms(&value.expression)
                else {
                    return false;
                };
                let raw = f64::from(length) + f64::from(percentage) * f64::from(basis);
                if !raw.is_finite() || raw.abs() > f64::from(f32::MAX) {
                    return false;
                }
                let Ok(resolved) = value.resolve(basis) else {
                    return false;
                };
                if !resolved.is_finite() || resolved < 0.0 {
                    return false;
                }
                f64::from(resolved)
            }
            _ => return false,
        };
        let maximum = f64::from(f32::MAX);
        if !resolved.is_finite()
            || resolved_neighbor_sum > maximum
            || resolved > maximum
            || (resolved_neighbor_sum >= maximum && resolved > 0.0)
            || (resolved >= maximum && resolved_neighbor_sum > 0.0)
            || resolved_neighbor_sum + resolved > maximum
        {
            return false;
        }
        resolved_neighbor_sum += resolved;
    }
    true
}

fn resolved_auto_repeat_neighbor_percentage(value: f32, basis: Option<f32>) -> Option<f64> {
    if !value.is_finite() || value < 0.0 {
        return None;
    }
    let basis = basis?;
    let resolved = f64::from(value) * f64::from(basis);
    (resolved.is_finite() && resolved <= f64::from(f32::MAX)).then_some(resolved)
}

fn resolved_auto_repeat_neighbor_minimum(
    value: GridTrackMinSizingFunction,
    basis: Option<f32>,
) -> Option<f64> {
    match value {
        GridTrackMinSizingFunction::LengthPx(value) if value.is_finite() && value >= 0.0 => {
            Some(f64::from(value))
        }
        GridTrackMinSizingFunction::Percentage(value) => {
            resolved_auto_repeat_neighbor_percentage(value, basis)
        }
        _ => None,
    }
}

fn resolved_auto_repeat_neighbor_maximum(
    value: GridTrackMaxSizingFunction,
    basis: Option<f32>,
) -> Option<f64> {
    match value {
        GridTrackMaxSizingFunction::LengthPx(value) if value.is_finite() && value >= 0.0 => {
            Some(f64::from(value))
        }
        GridTrackMaxSizingFunction::Percentage(value) => {
            resolved_auto_repeat_neighbor_percentage(value, basis)
        }
        _ => None,
    }
}

fn auto_repeat_neighbor_calc_terms(expression: &crate::LayoutCssMath) -> Option<(f32, f32)> {
    let crate::LayoutCssMath::Sum(terms) = expression else {
        return None;
    };
    let [first, second] = terms.as_slice() else {
        return None;
    };
    let signed_length = |value: &crate::LayoutCssMath| match value {
        crate::LayoutCssMath::LengthPx(length) => Some(*length),
        crate::LayoutCssMath::Negate(value) => match value.as_ref() {
            crate::LayoutCssMath::LengthPx(length) => Some(-*length),
            _ => None,
        },
        _ => None,
    };
    let signed_percentage = |value: &crate::LayoutCssMath| match value {
        crate::LayoutCssMath::Percentage(percentage) => Some(*percentage),
        crate::LayoutCssMath::Negate(value) => match value.as_ref() {
            crate::LayoutCssMath::Percentage(percentage) => Some(-*percentage),
            _ => None,
        },
        _ => None,
    };
    let (length, percentage) = if let (Some(length), Some(percentage)) =
        (signed_length(first), signed_percentage(second))
    {
        (length, percentage)
    } else if let (Some(length), Some(percentage)) =
        (signed_length(second), signed_percentage(first))
    {
        (length, percentage)
    } else {
        return None;
    };
    (length.is_finite() && percentage.is_finite()).then_some((length, percentage))
}

fn valid_min_track_sizing_function(value: GridTrackMinSizingFunction) -> bool {
    match value {
        GridTrackMinSizingFunction::LengthPx(value)
        | GridTrackMinSizingFunction::Percentage(value) => value.is_finite() && value >= 0.0,
        GridTrackMinSizingFunction::Calc(_) => true,
        GridTrackMinSizingFunction::Auto
        | GridTrackMinSizingFunction::MinContent
        | GridTrackMinSizingFunction::MaxContent => true,
    }
}

fn valid_max_track_sizing_function(value: GridTrackMaxSizingFunction) -> bool {
    match value {
        GridTrackMaxSizingFunction::LengthPx(value)
        | GridTrackMaxSizingFunction::Percentage(value) => value.is_finite() && value >= 0.0,
        GridTrackMaxSizingFunction::Calc(_) => true,
        GridTrackMaxSizingFunction::Fraction(value) => value.is_finite() && value >= 0.0,
        GridTrackMaxSizingFunction::Auto
        | GridTrackMaxSizingFunction::MinContent
        | GridTrackMaxSizingFunction::MaxContent => true,
    }
}

#[cfg(test)]
#[path = "grid_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "grid_named_line_auto_tests.rs"]
mod named_line_auto_tests;

#[cfg(test)]
#[path = "grid_template_areas_tests.rs"]
mod template_areas_tests;

#[cfg(test)]
#[path = "grid_track_sizing_tests.rs"]
mod track_sizing_tests;

#[cfg(test)]
#[path = "grid_auto_track_sizing_tests.rs"]
mod auto_track_sizing_tests;

#[cfg(test)]
#[path = "grid_auto_placement_tests.rs"]
mod auto_placement_tests;

#[cfg(test)]
#[path = "grid_auto_placement/dense_column_tests.rs"]
mod dense_column_tests;

#[cfg(test)]
#[path = "grid_auto_placement/track_sizing_tests.rs"]
mod negative_track_sizing_tests;
