use super::{RuntimeCssProfile, RuntimeSession};

impl RuntimeSession {
    /// C05.2 등록 사용자 지정 속성을 사용하는 내부 검증 runtime을 만듭니다.
    pub fn new_runtime_gpu_registered_properties_fixture() -> Result<(Self, String), String> {
        Self::new_with_css_profile(RuntimeCssProfile::RegisteredPropertiesFixture)
    }

    /// C08 제한 Block·기본 페인트 fixture 전용 runtime을 만듭니다.
    pub fn new_runtime_gpu_block_paint_fixture() -> Result<(Self, String), String> {
        Self::new_with_css_profile(RuntimeCssProfile::BlockPaintFixture)
    }

    /// C18.3 object-fit fixture 전용 runtime을 만듭니다.
    pub fn new_runtime_gpu_block_image_fixture() -> Result<(Self, String), String> {
        Self::new_with_css_profile(RuntimeCssProfile::BlockImageFixture)
    }

    /// C09.1 일반 Block 흐름 fixture 전용 runtime을 만듭니다.
    pub fn new_runtime_gpu_block_formatting_fixture() -> Result<(Self, String), String> {
        Self::new_with_css_profile(RuntimeCssProfile::BlockFormattingFixture)
    }

    /// C12.2 Block absolute positioning fixture 전용 runtime을 만듭니다.
    pub fn new_runtime_gpu_block_positioning_fixture() -> Result<(Self, String), String> {
        Self::new_with_css_profile(RuntimeCssProfile::BlockPositioningFixture)
    }

    /// C12.4 Block/Flex 쌓임 맥락 fixture 전용 runtime을 만듭니다.
    pub fn new_runtime_gpu_block_flex_stacking_fixture() -> Result<(Self, String), String> {
        Self::new_with_css_profile(RuntimeCssProfile::BlockFlexStackingFixture)
    }

    /// C13.1 overflow clip fixture 전용 runtime을 만듭니다.
    pub fn new_runtime_gpu_block_flex_overflow_clip_fixture() -> Result<(Self, String), String> {
        Self::new_with_css_profile(RuntimeCssProfile::BlockFlexOverflowClipFixture)
    }

    /// C11.1 Grid runtime fixture 전용 CSS profile로 V8 세션을 만듭니다.
    pub fn new_runtime_gpu_block_flex_grid_fixture() -> Result<(Self, String), String> {
        Self::new_with_css_profile(RuntimeCssProfile::BlockFlexGridFixture)
    }

    /// C11.2.1 numeric Grid placement fixture 전용 CSS profile로 V8 세션을 만듭니다.
    pub fn new_runtime_gpu_block_flex_grid_placement_fixture() -> Result<(Self, String), String> {
        Self::new_with_css_profile(RuntimeCssProfile::BlockFlexGridPlacementFixture)
    }

    /// C11.2.2 row sparse auto-placement fixture 전용 runtime을 만듭니다.
    pub fn new_runtime_gpu_block_flex_grid_auto_placement_fixture() -> Result<(Self, String), String>
    {
        Self::new_with_css_profile(RuntimeCssProfile::BlockFlexGridAutoPlacementFixture)
    }

    /// C11.2.3 dense·column Grid auto-placement fixture 전용 runtime을 만듭니다.
    pub fn new_runtime_gpu_block_flex_grid_dense_auto_placement_fixture()
    -> Result<(Self, String), String> {
        Self::new_with_css_profile(RuntimeCssProfile::BlockFlexGridDenseAutoPlacementFixture)
    }

    /// C11.3.1 정수 `repeat()` Grid fixture 전용 runtime을 만듭니다.
    pub fn new_runtime_gpu_block_flex_grid_template_fixture() -> Result<(Self, String), String> {
        Self::new_with_css_profile(RuntimeCssProfile::BlockFlexGridTemplateFixture)
    }

    /// C11.4 Grid intrinsic track-sizing fixture 전용 runtime을 만듭니다.
    pub fn new_runtime_gpu_block_flex_grid_track_sizing_fixture() -> Result<(Self, String), String>
    {
        Self::new_with_css_profile(RuntimeCssProfile::BlockFlexGridTrackSizingFixture)
    }
}
