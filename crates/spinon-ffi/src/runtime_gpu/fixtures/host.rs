use super::super::RuntimeGpuHost;
use spinon_runtime::RuntimeSession;

impl RuntimeGpuHost {
    #[cfg(feature = "c11-1-root-html-column-flow-mixed-cross-axis-fixture-test")]
    pub(in crate::runtime_gpu) fn new_c11_1_root_html_column_flow_mixed_cross_axis_fixture(
        scene_id: &str,
    ) -> Result<(Self, String), String> {
        let source = super::c11_1_root_html_column_flow_mixed_cross_axis::scene_source(scene_id)?;
        let (mut host, report) = Self::new_with_root_html(&source)?;
        host.include_node_frame_report = true;
        host.include_paint_order_report = true;
        #[cfg(feature = "c11-grid-metal-surface-pixels-test")]
        {
            host.surface_pixel_readback_test = true;
        }
        Ok((host, report))
    }

    #[cfg(feature = "c11-1-root-html-dense-placement-fixture-test")]
    pub(in crate::runtime_gpu) fn new_c11_1_root_html_dense_placement_fixture(
        scene_id: &str,
    ) -> Result<(Self, String), String> {
        let source =
            super::c11_1_root_html_dense::c11_1_root_html_dense_placement_source(scene_id)?;
        let (mut host, report) = Self::new_with_root_html(source)?;
        host.include_node_frame_report = true;
        host.include_paint_order_report = true;
        #[cfg(feature = "c11-grid-metal-surface-pixels-test")]
        {
            host.surface_pixel_readback_test = true;
        }
        Ok((host, report))
    }

    #[cfg(feature = "c11-1-root-html-percent-columns-fixture-test")]
    pub(in crate::runtime_gpu) fn new_c11_1_root_html_percent_columns_fixture()
    -> Result<(Self, String), String> {
        let source = include_str!(
            "../../../../../tests/fixtures/css/c11/root-html-grid-auto-row-calc-runtime.html"
        );
        let (mut host, report) = Self::new_with_root_html(source)?;
        host.include_node_frame_report = true;
        Ok((host, report))
    }

    #[cfg(feature = "c15-3-wgpu-glyph-paint-fixture-test")]
    pub(in crate::runtime_gpu) fn new_c15_3_glyph_paint_fixture() -> Result<(Self, String), String>
    {
        let (session, report) = RuntimeSession::new_runtime_gpu_c19_2_box_paint_opacity_fixture()?;
        let mut host = Self::from_session_with_frame_report(session);
        host.include_paint_order_report = true;
        host.c15_3_glyph_paint_fixture = true;
        host.surface_pixel_readback_test = true;
        Ok((host, report))
    }

    #[cfg(feature = "c15-3-wgpu-glyph-paint-fixture-test")]
    pub(in crate::runtime_gpu) fn new_c15_3_hostdocument_text_paint_fixture()
    -> Result<(Self, String), String> {
        let (session, report) = RuntimeSession::new_runtime_gpu_c19_2_box_paint_opacity_fixture()?;
        let mut host = Self::from_session_with_frame_report(session);
        host.include_paint_order_report = true;
        host.c15_3_hostdocument_text_paint_fixture = true;
        host.surface_pixel_readback_test = true;
        Ok((host, report))
    }

    #[cfg(feature = "c19-2-box-paint-opacity-fixture-test")]
    pub(in crate::runtime_gpu) fn new_c19_2_box_paint_opacity_fixture()
    -> Result<(Self, String), String> {
        let (session, report) = RuntimeSession::new_runtime_gpu_c19_2_box_paint_opacity_fixture()?;
        let mut host = Self::from_session_with_frame_report(session);
        host.include_paint_order_report = true;
        host.surface_pixel_readback_test = true;
        host.c19_2_android_surface_readback_test = true;
        Ok((host, report))
    }

    #[cfg(feature = "c18-1-image-paint-fixture-test")]
    pub(in crate::runtime_gpu) fn new_c18_1_image_paint_fixture() -> Result<(Self, String), String>
    {
        let (session, report) = RuntimeSession::new_runtime_gpu_c19_2_box_paint_opacity_fixture()?;
        let mut host = Self::from_session_with_frame_report(session);
        host.include_paint_order_report = true;
        host.c18_1_image_paint_fixture = true;
        host.surface_pixel_readback_test = true;
        Ok((host, report))
    }

    #[cfg(feature = "c18-2-alpha-image-compositing-fixture-test")]
    pub(in crate::runtime_gpu) fn new_c18_2_alpha_image_fixture() -> Result<(Self, String), String>
    {
        let (session, report) = RuntimeSession::new_runtime_gpu_c19_2_box_paint_opacity_fixture()?;
        let mut host = Self::from_session_with_frame_report(session);
        host.include_paint_order_report = true;
        host.c18_2_alpha_image_fixture = true;
        host.surface_pixel_readback_test = true;
        Ok((host, report))
    }

    #[cfg(feature = "c18-3-object-fit-position-fixture-test")]
    pub(in crate::runtime_gpu) fn new_c18_3_object_fit_position_fixture()
    -> Result<(Self, String), String> {
        let (session, report) = RuntimeSession::new_runtime_gpu_block_image_fixture()?;
        let mut host = Self::from_session_with_frame_report(session);
        host.include_paint_order_report = true;
        host.c18_3_object_fit_position_fixture = true;
        host.surface_pixel_readback_test = true;
        Ok((host, report))
    }

    #[cfg(feature = "c18-4-image-fixture-test")]
    pub(in crate::runtime_gpu) fn new_c18_4_async_image_fixture() -> Result<(Self, String), String>
    {
        let (session, report) = RuntimeSession::new_runtime_gpu_block_image_fixture()?;
        let mut host = Self::from_session_with_frame_report(session);
        host.include_paint_order_report = true;
        host.c18_4_async_image_fixture = true;
        host.surface_pixel_readback_test = true;
        Ok((host, report))
    }

    pub(in crate::runtime_gpu) fn new_registered_properties_fixture()
    -> Result<(Self, String), String> {
        let (session, report) = RuntimeSession::new_runtime_gpu_registered_properties_fixture()?;
        Ok((Self::from_session(session), report))
    }

    pub(in crate::runtime_gpu) fn new_block_paint_fixture() -> Result<(Self, String), String> {
        let (session, report) = RuntimeSession::new_runtime_gpu_block_paint_fixture()?;
        Ok((Self::from_session(session), report))
    }

    pub(in crate::runtime_gpu) fn new_block_formatting_fixture() -> Result<(Self, String), String> {
        let (session, report) = RuntimeSession::new_runtime_gpu_block_formatting_fixture()?;
        Ok((Self::from_session_with_frame_report(session), report))
    }

    pub(in crate::runtime_gpu) fn new_c12_1_position_fixture() -> Result<(Self, String), String> {
        let (session, report) = RuntimeSession::new_runtime_gpu()?;
        Ok((Self::from_session_with_frame_report(session), report))
    }

    pub(in crate::runtime_gpu) fn new_c12_2_absolute_block_fixture()
    -> Result<(Self, String), String> {
        let (session, report) = RuntimeSession::new_runtime_gpu_block_positioning_fixture()?;
        Ok((Self::from_session_with_frame_report(session), report))
    }

    pub(in crate::runtime_gpu) fn new_c12_3_fixed_fixture() -> Result<(Self, String), String> {
        let (session, report) = RuntimeSession::new_runtime_gpu_block_positioning_fixture()?;
        Ok((Self::from_session_with_frame_report(session), report))
    }

    pub(in crate::runtime_gpu) fn new_c12_4_stacking_fixture() -> Result<(Self, String), String> {
        let (session, report) = RuntimeSession::new_runtime_gpu_block_flex_stacking_fixture()?;
        let mut host = Self::from_session_with_frame_report(session);
        host.include_paint_order_report = true;
        Ok((host, report))
    }

    #[cfg(feature = "c12-5-sticky-fixture-test")]
    pub(in crate::runtime_gpu) fn new_c12_5_sticky_fixture() -> Result<(Self, String), String> {
        let (session, report) = RuntimeSession::new_runtime_gpu_block_flex_overflow_clip_fixture()?;
        let mut host = Self::from_session_with_frame_report(session);
        host.include_paint_order_report = true;
        host.surface_pixel_readback_test = true;
        Ok((host, report))
    }

    #[cfg(feature = "c13-1-overflow-clip-fixture-test")]
    pub(in crate::runtime_gpu) fn new_c13_1_overflow_clip_fixture() -> Result<(Self, String), String>
    {
        let (session, report) = RuntimeSession::new_runtime_gpu_block_flex_overflow_clip_fixture()?;
        let mut host = Self::from_session_with_frame_report(session);
        host.include_paint_order_report = true;
        host.include_c13_1_hit_test_report = true;
        Ok((host, report))
    }

    #[cfg(feature = "c13-1-overflow-clip-fixture-test")]
    pub(in crate::runtime_gpu) fn new_c13_1_overflow_clip_border_fixture()
    -> Result<(Self, String), String> {
        let (session, report) = RuntimeSession::new_runtime_gpu_block_flex_overflow_clip_fixture()?;
        let mut host = Self::from_session_with_frame_report(session);
        host.include_paint_order_report = true;
        host.include_c13_1_border_hit_test_report = true;
        Ok((host, report))
    }

    #[cfg(feature = "c13-1-overflow-clip-fixture-test")]
    pub(in crate::runtime_gpu) fn new_c13_1_compact_surface_matrix_fixture()
    -> Result<(Self, String), String> {
        let (session, report) = RuntimeSession::new_runtime_gpu_block_flex_overflow_clip_fixture()?;
        let mut host = Self::from_session_with_frame_report(session);
        host.include_paint_order_report = true;
        host.include_c13_1_compact_surface_matrix_hit_test_report = true;
        Ok((host, report))
    }

    #[cfg(feature = "c13-1-overflow-clip-fixture-test")]
    pub(in crate::runtime_gpu) fn new_c13_1_compact_surface_matrix_pixel_readback_fixture()
    -> Result<(Self, String), String> {
        let (mut host, report) = Self::new_c13_1_compact_surface_matrix_fixture()?;
        host.surface_pixel_readback_test = true;
        Ok((host, report))
    }

    #[cfg(feature = "c13-1-overflow-clip-fixture-test")]
    pub(in crate::runtime_gpu) fn new_c13_1_stacking_descendant_clip_fixture()
    -> Result<(Self, String), String> {
        let (session, report) = RuntimeSession::new_runtime_gpu_block_flex_overflow_clip_fixture()?;
        let mut host = Self::from_session_with_frame_report(session);
        host.include_paint_order_report = true;
        host.include_c13_1_stacking_descendant_clip_hit_test_report = true;
        host.surface_pixel_readback_test = true;
        Ok((host, report))
    }

    #[cfg(feature = "c13-2-scroll-fixture-test")]
    pub(in crate::runtime_gpu) fn new_c13_2_scroll_fixture() -> Result<(Self, String), String> {
        let (session, report) = RuntimeSession::new_runtime_gpu_c19_2_box_paint_opacity_fixture()?;
        let mut host = Self::from_session_with_frame_report(session);
        host.include_paint_order_report = true;
        Ok((host, report))
    }

    #[cfg(feature = "c13-2-scroll-fixture-test")]
    pub(in crate::runtime_gpu) fn new_c13_2_scroll_surface_pixel_readback_fixture()
    -> Result<(Self, String), String> {
        let (mut host, report) = Self::new_c13_2_scroll_fixture()?;
        host.surface_pixel_readback_test = true;
        Ok((host, report))
    }

    pub(in crate::runtime_gpu) fn new_c11_1_grid_fixture() -> Result<(Self, String), String> {
        let (session, report) = RuntimeSession::new_runtime_gpu_block_flex_grid_fixture()?;
        Ok((Self::from_session_with_frame_report(session), report))
    }

    pub(in crate::runtime_gpu) fn new_c11_2_1_grid_placement_fixture()
    -> Result<(Self, String), String> {
        let (session, report) =
            RuntimeSession::new_runtime_gpu_block_flex_grid_placement_fixture()?;
        let mut host = Self::from_session_with_frame_report(session);
        host.include_paint_order_report = true;
        #[cfg(feature = "c11-grid-metal-surface-pixels-test")]
        {
            host.surface_pixel_readback_test = true;
        }
        Ok((host, report))
    }

    pub(in crate::runtime_gpu) fn new_c11_2_2_grid_auto_placement_fixture()
    -> Result<(Self, String), String> {
        let (session, report) =
            RuntimeSession::new_runtime_gpu_block_flex_grid_auto_placement_fixture()?;
        let mut host = Self::from_session_with_frame_report(session);
        host.include_paint_order_report = true;
        #[cfg(feature = "c11-grid-metal-surface-pixels-test")]
        {
            host.surface_pixel_readback_test = true;
        }
        Ok((host, report))
    }

    #[cfg(feature = "c11-2-3-grid-fixture-test")]
    pub(in crate::runtime_gpu) fn new_c11_2_3_grid_auto_placement_fixture()
    -> Result<(Self, String), String> {
        let (session, report) =
            RuntimeSession::new_runtime_gpu_block_flex_grid_dense_auto_placement_fixture()?;
        let mut host = Self::from_session_with_frame_report(session);
        host.include_paint_order_report = true;
        #[cfg(feature = "c11-grid-metal-surface-pixels-test")]
        {
            host.surface_pixel_readback_test = true;
        }
        Ok((host, report))
    }

    pub(in crate::runtime_gpu) fn new_c11_3_1_grid_repeat_fixture() -> Result<(Self, String), String>
    {
        let (session, report) = RuntimeSession::new_runtime_gpu_block_flex_grid_template_fixture()?;
        let mut host = Self::from_session_with_frame_report(session);
        host.include_paint_order_report = true;
        #[cfg(feature = "c11-grid-metal-surface-pixels-test")]
        {
            host.surface_pixel_readback_test = true;
        }
        Ok((host, report))
    }

    pub(in crate::runtime_gpu) fn new_c11_3_2_grid_named_lines_fixture()
    -> Result<(Self, String), String> {
        let (session, report) = RuntimeSession::new_runtime_gpu_block_flex_grid_template_fixture()?;
        let mut host = Self::from_session_with_frame_report(session);
        host.include_paint_order_report = true;
        #[cfg(feature = "c11-grid-metal-surface-pixels-test")]
        {
            host.surface_pixel_readback_test = true;
        }
        Ok((host, report))
    }

    pub(in crate::runtime_gpu) fn new_c11_3_3_grid_template_areas_fixture()
    -> Result<(Self, String), String> {
        let (session, report) =
            RuntimeSession::new_runtime_gpu_block_flex_grid_template_implicit_named_lines_fixture(
            )?;
        let mut host = Self::from_session_with_frame_report(session);
        host.include_paint_order_report = true;
        #[cfg(feature = "c11-grid-metal-surface-pixels-test")]
        {
            host.surface_pixel_readback_test = true;
        }
        Ok((host, report))
    }

    pub(in crate::runtime_gpu) fn new_c11_4_grid_track_sizing_fixture()
    -> Result<(Self, String), String> {
        let (session, report) =
            RuntimeSession::new_runtime_gpu_block_flex_grid_track_sizing_fixture()?;
        let mut host = Self::from_session_with_frame_report(session);
        host.include_paint_order_report = true;
        host.include_c11_4_grid_track_sizing_report = true;
        #[cfg(feature = "c11-grid-metal-surface-pixels-test")]
        {
            host.surface_pixel_readback_test = true;
        }
        Ok((host, report))
    }

    #[cfg(feature = "c12-4-worker-stack-residency-test")]
    pub(in crate::runtime_gpu) fn css_worker_stack_residency_sample_json_for_test(
        &self,
    ) -> Result<String, String> {
        self.session
            .css_worker_stack_residency_sample_json_for_test()
    }

    #[cfg(feature = "c12-4-metal-surface-readback-fixture-test")]
    pub(in crate::runtime_gpu) fn new_c12_4_surface_readback_fixture()
    -> Result<(Self, String), String> {
        let (mut host, report) = Self::new_c12_4_stacking_fixture()?;
        host.surface_pixel_readback_test = true;
        Ok((host, report))
    }

    #[cfg(feature = "c11-grid-metal-surface-pixels-test")]
    pub(in crate::runtime_gpu) fn new_c11_1_grid_surface_pixel_readback_fixture()
    -> Result<(Self, String), String> {
        let (mut host, report) = Self::new_c11_1_grid_fixture()?;
        host.surface_pixel_readback_test = true;
        Ok((host, report))
    }

    pub(in crate::runtime_gpu) fn new_c10_3_5_positioned_flex_fixture()
    -> Result<(Self, String), String> {
        let (session, report) = RuntimeSession::new_runtime_gpu()?;
        Ok((Self::from_session_with_frame_report(session), report))
    }
}
