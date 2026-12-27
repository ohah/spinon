mod backgrounds;
pub(super) use backgrounds::background_range;
mod hit_test;

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use spinon_core::{HostDocumentSnapshot, NodeId, ScrollStateRevision};

#[cfg(feature = "c13-3-gesture-fixture-test")]
use super::scroll::RuntimeScrollInputPolicy;
use super::scroll::{
    RuntimeScrollClipLayer, RuntimeScrollContainer, RuntimeScrollRenderMetadata,
    apply_scroll_state, scroll_offset_sum,
};
use super::{
    CssClip, CssRect, CssSize, RuntimeBoxShadow, RuntimeOutline, RuntimePage,
    RuntimePageScaleTransform, RuntimePaintCommand, RuntimeRenderBox, RuntimeRenderError,
    RuntimeRenderImage, RuntimeRenderKey, RuntimeRenderSnapshot, RuntimeRenderText,
    RuntimeRoundedClip, RuntimeRoundedMask, scroll_boxes::ScrollPositions, snap_to_pixel,
};
impl RuntimeRenderSnapshot {
    pub fn new(
        key: RuntimeRenderKey,
        viewport_css_px: CssSize,
        boxes: Vec<RuntimeRenderBox>,
    ) -> Result<Self, RuntimeRenderError> {
        Self::new_with_scroll_containers(key, viewport_css_px, boxes, Vec::new())
    }

    pub fn new_with_scroll_containers(
        key: RuntimeRenderKey,
        viewport_css_px: CssSize,
        boxes: Vec<RuntimeRenderBox>,
        scroll_containers: Vec<RuntimeScrollContainer>,
    ) -> Result<Self, RuntimeRenderError> {
        let metadata = boxes
            .iter()
            .map(|render_box| {
                RuntimeScrollRenderMetadata::new(
                    render_box.frame_css_px,
                    Vec::new(),
                    vec![RuntimeScrollClipLayer::new(
                        render_box.paint_clip_css_px,
                        render_box.hit_test_clip_css_px,
                        Vec::new(),
                    )],
                )
            })
            .collect();
        Self::new_with_scroll_metadata(key, viewport_css_px, boxes, scroll_containers, metadata)
    }

    pub fn new_with_scroll_metadata(
        key: RuntimeRenderKey,
        viewport_css_px: CssSize,
        base_boxes: Vec<RuntimeRenderBox>,
        scroll_containers: Vec<RuntimeScrollContainer>,
        scroll_metadata: Vec<RuntimeScrollRenderMetadata>,
    ) -> Result<Self, RuntimeRenderError> {
        let paint_commands = (0..base_boxes.len())
            .map(|index| RuntimePaintCommand::DrawBox { index })
            .collect();
        Self::new_with_scroll_metadata_and_paint_commands(
            key,
            viewport_css_px,
            base_boxes,
            scroll_containers,
            scroll_metadata,
            paint_commands,
        )
    }

    pub fn new_with_scroll_metadata_and_paint_commands(
        key: RuntimeRenderKey,
        viewport_css_px: CssSize,
        base_boxes: Vec<RuntimeRenderBox>,
        scroll_containers: Vec<RuntimeScrollContainer>,
        scroll_metadata: Vec<RuntimeScrollRenderMetadata>,
        paint_commands: Vec<RuntimePaintCommand>,
    ) -> Result<Self, RuntimeRenderError> {
        Self::new_with_scroll_metadata_texts_and_paint_commands(
            key,
            viewport_css_px,
            base_boxes,
            scroll_containers,
            scroll_metadata,
            Vec::new(),
            paint_commands,
        )
    }

    pub fn new_with_scroll_metadata_texts_and_paint_commands(
        key: RuntimeRenderKey,
        viewport_css_px: CssSize,
        base_boxes: Vec<RuntimeRenderBox>,
        scroll_containers: Vec<RuntimeScrollContainer>,
        scroll_metadata: Vec<RuntimeScrollRenderMetadata>,
        texts: Vec<RuntimeRenderText>,
        paint_commands: Vec<RuntimePaintCommand>,
    ) -> Result<Self, RuntimeRenderError> {
        Self::build(
            key,
            viewport_css_px,
            base_boxes,
            scroll_containers,
            scroll_metadata,
            Vec::new(),
            texts,
            paint_commands,
            Arc::from([]),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn build(
        key: RuntimeRenderKey,
        viewport_css_px: CssSize,
        base_boxes: Vec<RuntimeRenderBox>,
        scroll_containers: Vec<RuntimeScrollContainer>,
        scroll_metadata: Vec<RuntimeScrollRenderMetadata>,
        images: Vec<RuntimeRenderImage>,
        mut texts: Vec<RuntimeRenderText>,
        paint_commands: Vec<RuntimePaintCommand>,
        outlines: Arc<[RuntimeOutline]>,
    ) -> Result<Self, RuntimeRenderError> {
        let counts = [base_boxes.len(), images.len(), texts.len(), outlines.len()];
        validate_paint_commands(&paint_commands, counts)?;
        let mut node_ids = BTreeMap::new();
        let mut hit_test_orders = BTreeSet::new();
        for (index, render_box) in base_boxes.iter().enumerate() {
            if let Some(owner) = render_box.anonymous_text_owner
                && node_ids.get(&owner) != Some(&None)
            {
                return Err(RuntimeRenderError::TextOwnerMissing(owner));
            }
            if node_ids
                .insert(render_box.node_id, render_box.anonymous_text_owner)
                .is_some()
            {
                return Err(RuntimeRenderError::DuplicateNode(render_box.node_id));
            }
            if usize::try_from(render_box.paint_order).ok() != Some(index) {
                return Err(RuntimeRenderError::InvalidPaintOrder);
            }
            if usize::try_from(render_box.hit_test_order)
                .ok()
                .is_none_or(|order| order >= base_boxes.len())
                || !hit_test_orders.insert(render_box.hit_test_order)
            {
                return Err(RuntimeRenderError::InvalidHitTestOrder);
            }
        }
        if scroll_metadata.len() != base_boxes.len() {
            return Err(RuntimeRenderError::InvalidScrollState);
        }
        if base_boxes
            .iter()
            .zip(&scroll_metadata)
            .any(|(render_box, metadata)| render_box.frame_css_px != metadata.base_frame_css_px())
        {
            return Err(RuntimeRenderError::InvalidScrollState);
        }
        let mut scroll_owners = BTreeSet::new();
        for container in &scroll_containers {
            if !scroll_owners.insert(container.owner()) {
                return Err(RuntimeRenderError::DuplicateScrollOwner(container.owner()));
            }
        }
        let scroll_offsets = scroll_containers
            .iter()
            .map(|container| {
                (
                    container.owner(),
                    (container.offset_x_css_px(), container.offset_y_css_px()),
                )
            })
            .collect::<BTreeMap<_, _>>();
        let boxes = apply_scroll_state(&base_boxes, &scroll_containers, &scroll_metadata)?;
        validate_texts_and_apply_owner_clips(
            &mut texts,
            key,
            &boxes,
            &scroll_containers,
            &scroll_metadata,
            &scroll_offsets,
        )?;
        validate_images(&images, key, &boxes)?;
        let base_boxes: Arc<[RuntimeRenderBox]> = base_boxes.into();
        let scroll_containers: Arc<[RuntimeScrollContainer]> = scroll_containers.into();
        let scroll_metadata: Arc<[RuntimeScrollRenderMetadata]> = scroll_metadata.into();
        Ok(Self {
            key,
            viewport_css_px,
            root_frame_css_px: None,
            page: None,
            scroll: ScrollPositions::default(),
            page_background: None,
            rounded_clips: Arc::from([]),
            box_shadows: Arc::from([]),
            backgrounds: Arc::from([]),
            outlines,
            page_scale_transform: None,
            boxes: boxes.into(),
            base_boxes,
            scroll_containers,
            scroll_metadata,
            images: images.into(),
            texts: texts.into(),
            paint_commands: paint_commands.into(),
        })
    }

    /// Natural-size image resource를 revision과 frame 검사를 거쳐 장면에 결합합니다.
    /// 이미지는 자기 상자의 배경과 테두리 바로 다음에 그립니다.
    pub fn with_images(&self, images: Vec<RuntimeRenderImage>) -> Result<Self, RuntimeRenderError> {
        validate_images(&images, self.key, &self.boxes)?;
        let mut paint_commands = Vec::with_capacity(self.boxes.len() + images.len());
        for command in self.paint_commands.iter().copied() {
            if matches!(command, RuntimePaintCommand::DrawImage { .. }) {
                continue;
            }
            paint_commands.push(command);
            if let RuntimePaintCommand::DrawBox { index } = command
                && let Some(index) = images
                    .iter()
                    .position(|image| image.node_id() == self.boxes[index].node_id())
            {
                paint_commands.push(RuntimePaintCommand::DrawImage { index });
            }
        }
        let mut snapshot = self.clone();
        snapshot.images = images.into();
        snapshot.paint_commands = paint_commands.into();
        Ok(snapshot)
    }

    /// `is_hidden`인 노드의 상자와 이미지를 그리지 않고 입력도 받지 않게 합니다. 자리는 그대로 남습니다.
    pub fn with_hidden_nodes(&self, is_hidden: impl Fn(&NodeId) -> bool) -> Self {
        let nothing = CssClip::empty();
        let hide = |boxes: &[RuntimeRenderBox]| {
            let boxes = boxes.iter().map(|item| match is_hidden(&item.node_id) {
                true => item.with_clip(nothing),
                false => *item,
            });
            boxes.collect()
        };
        let metadata = self.base_boxes.iter().zip(self.scroll_metadata.iter());
        let metadata = metadata.map(|(item, metadata)| match is_hidden(&item.node_id) {
            true => metadata.clone().with_clip(nothing),
            false => metadata.clone(),
        });
        let mut snapshot = self.clone();
        snapshot.scroll_metadata = metadata.collect();
        let outlines = self.outlines.iter().cloned();
        let outlines = outlines.map(|outline| match is_hidden(&outline.node_id()) {
            true => outline.with_clip(nothing, None),
            false => outline,
        });
        snapshot.outlines = outlines.collect();
        snapshot.boxes = hide(&self.boxes);
        snapshot.base_boxes = hide(&self.base_boxes);
        snapshot
    }

    /// Root HTML 환경에서 검증된 DPR·초기 page scale을 이 scene의 WGPU 투영에 연결합니다.
    ///
    /// CSS layout viewport, CSS hit-test 좌표, native background에는 적용하지 않습니다.
    pub fn with_page_scale_transform(
        &self,
        device_scale_factor: f32,
        page_scale: f32,
    ) -> Result<Self, RuntimeRenderError> {
        let mut snapshot = self.clone();
        snapshot.page_scale_transform = Some(RuntimePageScaleTransform::new(
            device_scale_factor,
            page_scale,
        )?);
        Ok(snapshot)
    }

    /// Layout과 raster가 끝난 text bitmap을 revision 검사 후 paint 순서에 연결합니다.
    pub fn with_texts_and_paint_commands(
        &self,
        texts: Vec<RuntimeRenderText>,
        paint_commands: Vec<RuntimePaintCommand>,
    ) -> Result<Self, RuntimeRenderError> {
        let mut snapshot = Self::build(
            self.key,
            self.viewport_css_px,
            self.base_boxes.to_vec(),
            self.scroll_containers.to_vec(),
            self.scroll_metadata.to_vec(),
            self.images.to_vec(),
            texts,
            paint_commands,
            Arc::clone(&self.outlines),
        )?;
        snapshot.root_frame_css_px = self.root_frame_css_px;
        snapshot.page = self.page.clone();
        snapshot.scroll = self.scroll.clone();
        snapshot.page_background = self.page_background;
        snapshot.rounded_clips = Arc::clone(&self.rounded_clips);
        snapshot.box_shadows = Arc::clone(&self.box_shadows);
        snapshot.backgrounds = Arc::clone(&self.backgrounds);
        snapshot.page_scale_transform = self.page_scale_transform;
        Ok(snapshot)
    }

    /// 같은 문서 세대와 연결 트리 revision의 snapshot에서 document revision을 다시 발행합니다.
    pub fn with_document_snapshot_revision(&self, snapshot: &HostDocumentSnapshot) -> Option<Self> {
        if self.key.generation != snapshot.generation()
            || self.key.render_tree_revision != snapshot.render_tree_revision()
            || (!self.images.is_empty() || !self.texts.is_empty())
                && self.key.document_revision != snapshot.document_revision()
        {
            return None;
        }
        let key = RuntimeRenderKey::new(
            self.key.generation,
            snapshot.document_revision(),
            self.key.render_tree_revision,
            self.key.style_revision,
            self.key.environment_revision,
        )
        .with_intrinsic_size_revision(self.key.intrinsic_size_revision)
        .with_scroll_state_revision(self.key.scroll_state_revision);
        Some(Self {
            key,
            viewport_css_px: self.viewport_css_px,
            root_frame_css_px: self.root_frame_css_px,
            page: self.page.clone(),
            scroll: self.scroll.clone(),
            page_background: self.page_background,
            rounded_clips: Arc::clone(&self.rounded_clips),
            box_shadows: Arc::clone(&self.box_shadows),
            backgrounds: Arc::clone(&self.backgrounds),
            outlines: Arc::clone(&self.outlines),
            page_scale_transform: self.page_scale_transform,
            boxes: Arc::clone(&self.boxes),
            base_boxes: Arc::clone(&self.base_boxes),
            scroll_containers: Arc::clone(&self.scroll_containers),
            scroll_metadata: Arc::clone(&self.scroll_metadata),
            images: Arc::clone(&self.images),
            texts: Arc::clone(&self.texts),
            paint_commands: Arc::clone(&self.paint_commands),
        })
    }

    /// 같은 immutable scene의 scroll offset을 보존하면서 내부 state revision을 다시 발행합니다.
    pub fn with_scroll_state_revision(&self, revision: ScrollStateRevision) -> Self {
        Self {
            key: self.key.with_scroll_state_revision(revision),
            viewport_css_px: self.viewport_css_px,
            root_frame_css_px: self.root_frame_css_px,
            page: self.page.clone(),
            scroll: self.scroll.clone(),
            page_background: self.page_background,
            rounded_clips: Arc::clone(&self.rounded_clips),
            box_shadows: Arc::clone(&self.box_shadows),
            backgrounds: Arc::clone(&self.backgrounds),
            outlines: Arc::clone(&self.outlines),
            page_scale_transform: self.page_scale_transform,
            boxes: Arc::clone(&self.boxes),
            base_boxes: Arc::clone(&self.base_boxes),
            scroll_containers: Arc::clone(&self.scroll_containers),
            scroll_metadata: Arc::clone(&self.scroll_metadata),
            images: Arc::clone(&self.images),
            texts: Arc::clone(&self.texts),
            paint_commands: Arc::clone(&self.paint_commands),
        }
    }

    pub const fn key(&self) -> RuntimeRenderKey {
        self.key
    }

    pub const fn viewport_css_px(&self) -> CssSize {
        self.viewport_css_px
    }

    pub const fn page_scale_transform(&self) -> Option<RuntimePageScaleTransform> {
        self.page_scale_transform
    }

    /// 루트가 그리기 목록에 없어도 배치 단계의 CSS 좌표를 보존한다.
    pub fn with_root_frame_css_px(mut self, frame: CssRect) -> Self {
        self.root_frame_css_px = Some(frame);
        self
    }

    /// 루트의 배치 정보가 없는 장면에서는 첫 번째 그리기 요소로 대체하지 않는다.
    pub const fn root_frame_css_px(&self) -> Option<CssRect> {
        self.root_frame_css_px
    }

    pub fn with_page(mut self, page: RuntimePage) -> Self {
        self.page = Some(Arc::new(page));
        self
    }

    pub fn page(&self) -> Option<&RuntimePage> {
        self.page.as_deref()
    }

    /// CSS 1px이 차지하는 기기의 픽셀 수입니다.
    pub(super) fn physical_scale(&self) -> f64 {
        let scale = self.page_scale_transform;
        scale.map_or(1.0, |transform| f64::from(transform.physical_scale()))
    }

    /// 문서를 끝까지 스크롤했을 때 옮긴 거리(기기의 픽셀)입니다. 화면보다 작은 축은 0입니다.
    pub fn page_scroll_limit_px(&self) -> [i32; 2] {
        let scale = self.physical_scale();
        let extent = self.page().map_or([0.0; 2], RuntimePage::extent_css_px);
        let viewport = [self.viewport_css_px.width(), self.viewport_css_px.height()];
        [0, 1].map(|axis| {
            let [end, visible] = [extent[axis], viewport[axis]].map(f64::from);
            (snap_to_pixel(end * scale) - snap_to_pixel(visible * scale)).max(0)
        })
    }

    /// 문서를 왼쪽과 위로 옮긴 장면입니다. 배치와 글자의 모양은 그대로이고, 화면에 붙은 상자는 옮기지 않습니다.
    pub fn with_page_scroll_px(mut self, scroll: [i32; 2]) -> Self {
        self.set_page_scroll_px(scroll);
        self
    }

    /// 문서의 끝을 넘는 자리는 끝으로 맞춥니다.
    pub fn set_page_scroll_px(&mut self, scroll: [i32; 2]) {
        let limit = self.page_scroll_limit_px();
        self.scroll.page = [0, 1].map(|axis| scroll[axis].clamp(0, limit[axis]));
    }

    pub const fn page_scroll_px(&self) -> [i32; 2] {
        self.scroll.page
    }

    /// 장면을 그리기 전에 화면 전체에 칠하는 sRGB 색을 정합니다.
    pub fn with_page_background(mut self, color_rgba: [u8; 4]) -> Self {
        self.page_background = Some(color_rgba);
        self
    }

    /// 기본 HTML 장면에서 페이지로 번진 배경의 색입니다. 다른 장면에는 없습니다.
    pub const fn page_background(&self) -> Option<[u8; 4]> {
        self.page_background
    }

    /// 상자와 글자가 번호로 가리키는 둥근 영역을 정합니다. 바깥 영역이 안쪽 영역보다 앞에 있어야 합니다.
    pub fn with_rounded_clips(
        mut self,
        clips: Vec<RuntimeRoundedClip>,
    ) -> Result<Self, RuntimeRenderError> {
        let is_before = |parent: Option<u32>, end: usize| {
            parent.is_none_or(|parent| usize::try_from(parent).is_ok_and(|parent| parent < end))
        };
        let is_ordered = clips
            .iter()
            .enumerate()
            .all(|(index, clip)| is_before(clip.parent(), index));
        let mut owners = self.boxes.iter().map(|item| item.rounded_clip());
        if !is_ordered || !owners.all(|clip| is_before(clip, clips.len())) {
            return Err(RuntimeRenderError::InvalidClip);
        }
        self.rounded_clips = clips.into();
        Ok(self)
    }

    /// 번호가 `clip`인 영역과 그 바깥 영역이 겹친 부분입니다. `scale`은 CSS 1px이 차지하는 픽셀 수이고,
    /// `place`는 영역이 놓이는 자리와 그 영역을 옮길 거리(기기의 픽셀)를 돌려줍니다.
    pub(super) fn rounded_mask_at(
        &self,
        clip: Option<u32>,
        scale: [f64; 2],
        place: impl Fn(RuntimeRoundedClip) -> (RuntimeRoundedClip, [i32; 2]),
    ) -> RuntimeRoundedMask {
        let mut mask = RuntimeRoundedMask::default();
        for clip in self.rounded_clips(clip) {
            let (shown, shift) = place(clip);
            mask.push(shown, scale, shift);
        }
        mask
    }

    /// 번호가 `clip`인 영역부터 바깥으로 이어지는 영역입니다.
    pub(super) fn rounded_clips(
        &self,
        clip: Option<u32>,
    ) -> impl Iterator<Item = RuntimeRoundedClip> + '_ {
        let find = |index: u32| self.rounded_clips.get(index as usize).copied();
        std::iter::successors(clip.and_then(find), move |clip| {
            clip.parent().and_then(find)
        })
    }

    /// 상자가 자리로 가리키는 그림자를 정합니다. 한 상자의 그림자는 위에 있는 것부터 놓습니다.
    pub fn with_box_shadows(
        mut self,
        shadows: Vec<RuntimeBoxShadow>,
    ) -> Result<Self, RuntimeRenderError> {
        self.box_shadows = shadows.into();
        let mut places = self.boxes.iter().map(|item| self.shadow_range(item));
        if !places.all(|place| self.box_shadows.get(place).is_some()) {
            return Err(RuntimeRenderError::InvalidBoxShadow);
        }
        Ok(self)
    }

    pub fn has_box_shadows(&self) -> bool {
        !self.box_shadows.is_empty()
    }

    /// 상자의 그림자입니다. 위에 있는 것부터 놓여 있습니다.
    pub fn box_shadows(&self, item: &RuntimeRenderBox) -> &[RuntimeBoxShadow] {
        self.box_shadows
            .get(self.shadow_range(item))
            .unwrap_or_default()
    }

    fn shadow_range(&self, item: &RuntimeRenderBox) -> std::ops::Range<usize> {
        let [start, end] = item.shadows.map(|at| at as usize);
        start..end
    }

    /// 그리기 명령이 번호로 가리키는 아우트라인을 정합니다. 스크롤하는 장면에서는 함께 움직이지 않으므로 받지
    /// 않습니다.
    pub fn with_outlines(
        mut self,
        outlines: Vec<RuntimeOutline>,
    ) -> Result<Self, RuntimeRenderError> {
        let mut clips = outlines.iter().filter_map(RuntimeOutline::rounded_clip);
        let is_scrolled = !self.scroll_containers.is_empty() && !outlines.is_empty();
        if is_scrolled || !clips.all(|clip| self.rounded_clips.get(clip as usize).is_some()) {
            return Err(RuntimeRenderError::InvalidOutline);
        }
        self.outlines = outlines.into();
        Ok(self)
    }

    pub fn outlines(&self) -> &[RuntimeOutline] {
        &self.outlines
    }

    pub fn boxes(&self) -> &[RuntimeRenderBox] {
        &self.boxes
    }

    pub fn images(&self) -> &[RuntimeRenderImage] {
        &self.images
    }

    pub fn texts(&self) -> &[RuntimeRenderText] {
        &self.texts
    }

    pub fn paint_commands(&self) -> &[RuntimePaintCommand] {
        &self.paint_commands
    }

    pub fn scroll_containers(&self) -> &[RuntimeScrollContainer] {
        &self.scroll_containers
    }

    /// Fixture에서 계산된 입력 정책을 immutable snapshot에 붙입니다.
    #[cfg(feature = "c13-3-gesture-fixture-test")]
    pub fn with_scroll_input_policies(
        &self,
        policies: &[(NodeId, RuntimeScrollInputPolicy)],
    ) -> Result<Self, RuntimeRenderError> {
        let mut seen = BTreeSet::new();
        let mut containers = self.scroll_containers.to_vec();
        for (owner, policy) in policies.iter().copied() {
            if !seen.insert(owner) {
                return Err(RuntimeRenderError::DuplicateScrollRequest(owner));
            }
            let Some(container) = containers
                .iter_mut()
                .find(|container| container.owner() == owner)
            else {
                return Err(RuntimeRenderError::InvalidScrollRequest(owner));
            };
            *container = container.with_input_policy(policy);
        }
        let mut snapshot = Self::build(
            self.key,
            self.viewport_css_px,
            self.base_boxes.to_vec(),
            containers,
            self.scroll_metadata.to_vec(),
            self.images.to_vec(),
            self.texts.to_vec(),
            self.paint_commands.to_vec(),
            Arc::clone(&self.outlines),
        )?;
        snapshot.root_frame_css_px = self.root_frame_css_px;
        snapshot.page = self.page.clone();
        snapshot.scroll = self.scroll.clone();
        snapshot.page_background = self.page_background;
        snapshot.rounded_clips = Arc::clone(&self.rounded_clips);
        snapshot.box_shadows = Arc::clone(&self.box_shadows);
        snapshot.backgrounds = Arc::clone(&self.backgrounds);
        snapshot.page_scale_transform = self.page_scale_transform;
        Ok(snapshot)
    }

    /// 한 hit target의 scroll owner ancestor 목록을 nearest-to-outer 순서로 반환합니다.
    /// target 자체가 owner인 경우 이 목록에는 포함되지 않으며 입력 라우터가 별도로 처리합니다.
    pub fn scroll_ancestors_for_node(&self, node: NodeId) -> Option<&[NodeId]> {
        let index = self
            .base_boxes
            .iter()
            .position(|render_box| render_box.node_id() == node)?;
        Some(self.scroll_metadata.get(index)?.scroll_ancestors())
    }

    /// Creates a new immutable render and hit-test snapshot from validated internal offsets.
    pub fn with_scroll_offsets(
        &self,
        expected_revision: ScrollStateRevision,
        updates: &[(NodeId, f32, f32)],
    ) -> Result<Self, RuntimeRenderError> {
        if expected_revision != self.key.scroll_state_revision {
            return Err(RuntimeRenderError::StaleScrollRevision);
        }
        let mut seen = BTreeSet::new();
        let mut containers = self.scroll_containers.to_vec();
        let mut changed = false;
        for (owner, requested_x, requested_y) in updates.iter().copied() {
            if !seen.insert(owner) {
                return Err(RuntimeRenderError::DuplicateScrollRequest(owner));
            }
            if !requested_x.is_finite() || !requested_y.is_finite() {
                return Err(RuntimeRenderError::InvalidScrollRequest(owner));
            }
            let Some(container) = containers
                .iter_mut()
                .find(|container| container.owner() == owner)
            else {
                return Err(RuntimeRenderError::InvalidScrollRequest(owner));
            };
            let next_x = requested_x.clamp(0.0, container.max_offset_x_css_px());
            let next_y = requested_y.clamp(0.0, container.max_offset_y_css_px());
            if next_x != container.offset_x_css_px() || next_y != container.offset_y_css_px() {
                changed = true;
                *container = container.with_offsets(next_x, next_y)?;
            }
        }
        let scroll_revision = if changed {
            self.key
                .scroll_state_revision
                .checked_next()
                .ok_or(RuntimeRenderError::ScrollRevisionExhausted)?
        } else {
            self.key.scroll_state_revision
        };
        let key = self.key.with_scroll_state_revision(scroll_revision);
        let mut snapshot = Self::build(
            key,
            self.viewport_css_px,
            self.base_boxes.to_vec(),
            containers,
            self.scroll_metadata.to_vec(),
            self.images.to_vec(),
            self.texts.to_vec(),
            self.paint_commands.to_vec(),
            Arc::clone(&self.outlines),
        )?;
        snapshot.root_frame_css_px = self.root_frame_css_px;
        snapshot.page = self.page.clone();
        snapshot.scroll = self.scroll.clone();
        snapshot.page_background = self.page_background;
        snapshot.rounded_clips = Arc::clone(&self.rounded_clips);
        snapshot.box_shadows = Arc::clone(&self.box_shadows);
        snapshot.backgrounds = Arc::clone(&self.backgrounds);
        snapshot.page_scale_transform = self.page_scale_transform;
        Ok(snapshot)
    }
}

fn validate_images(
    images: &[RuntimeRenderImage],
    key: RuntimeRenderKey,
    boxes: &[RuntimeRenderBox],
) -> Result<(), RuntimeRenderError> {
    let mut seen = BTreeSet::new();
    for image in images {
        if !seen.insert(image.node_id()) {
            return Err(RuntimeRenderError::DuplicateImage(image.node_id()));
        }
        if !image.source().matches(key) {
            return Err(RuntimeRenderError::InvalidImageSource(image.node_id()));
        }
        if image.object_style().is_some()
            && image.object_style_revision() != Some(key.style_revision())
        {
            return Err(RuntimeRenderError::InvalidImageStyleRevision(
                image.node_id(),
            ));
        }
        let Some(render_box) = boxes
            .iter()
            .find(|render_box| render_box.node_id() == image.node_id())
        else {
            return Err(RuntimeRenderError::ImageNodeMissing(image.node_id()));
        };
        image.validate_border(render_box.border())?;
        image.object_rect_css_px(render_box.frame_css_px())?;
    }
    Ok(())
}

fn validate_paint_commands(
    commands: &[RuntimePaintCommand],
    [box_count, image_count, text_count, outline_count]: [usize; 4],
) -> Result<(), RuntimeRenderError> {
    let mut drawn_images = BTreeSet::new();
    let mut drawn_outlines = BTreeSet::new();
    let mut next_box = 0_usize;
    let mut next_text = 0_usize;
    let mut group_depth = 0_usize;
    let mut previous = None;
    let mut filter_count = 0;
    for command in commands {
        if filter_count != 0
            && !matches!(
                command,
                RuntimePaintCommand::FilterGroup(_) | RuntimePaintCommand::EndGroup
            )
        {
            return Err(RuntimeRenderError::InvalidPaintCommands);
        }
        let starts_group = matches!(
            previous.replace(*command),
            Some(RuntimePaintCommand::BeginGroup { .. })
        );
        match *command {
            RuntimePaintCommand::FilterGroup(filter) => {
                filter_count += 1;
                if group_depth == 0
                    || filter_count > spinon_core::ColorFilter::MAX_COUNT
                    || !filter.is_valid()
                {
                    return Err(RuntimeRenderError::InvalidPaintCommands);
                }
            }
            RuntimePaintCommand::FillGroup { .. } => {
                if !starts_group {
                    return Err(RuntimeRenderError::InvalidPaintCommands);
                }
            }
            RuntimePaintCommand::BeginGroup { opacity } => {
                if !opacity.is_finite() || !(0.0..=1.0).contains(&opacity) {
                    return Err(RuntimeRenderError::InvalidPaintCommands);
                }
                group_depth = group_depth
                    .checked_add(1)
                    .ok_or(RuntimeRenderError::InvalidPaintCommands)?;
            }
            RuntimePaintCommand::DrawBox { index } => {
                if index != next_box || index >= box_count {
                    return Err(RuntimeRenderError::InvalidPaintCommands);
                }
                next_box = next_box
                    .checked_add(1)
                    .ok_or(RuntimeRenderError::InvalidPaintCommands)?;
            }
            RuntimePaintCommand::DrawImage { index } => {
                if index >= image_count || !drawn_images.insert(index) {
                    return Err(RuntimeRenderError::InvalidPaintCommands);
                }
            }
            RuntimePaintCommand::DrawText { index } => {
                if index != next_text || index >= text_count {
                    return Err(RuntimeRenderError::InvalidPaintCommands);
                }
                next_text = next_text
                    .checked_add(1)
                    .ok_or(RuntimeRenderError::InvalidPaintCommands)?;
            }
            RuntimePaintCommand::DrawOutline { index } => {
                if index >= outline_count || !drawn_outlines.insert(index) {
                    return Err(RuntimeRenderError::InvalidPaintCommands);
                }
            }
            RuntimePaintCommand::EndGroup => {
                filter_count = 0;
                if group_depth == 0 {
                    return Err(RuntimeRenderError::InvalidPaintCommands);
                }
                group_depth -= 1;
            }
        }
    }
    if next_box != box_count
        || drawn_images.len() != image_count
        || next_text != text_count
        || group_depth != 0
    {
        return Err(RuntimeRenderError::InvalidPaintCommands);
    }
    Ok(())
}

fn validate_texts_and_apply_owner_clips(
    texts: &mut [RuntimeRenderText],
    key: RuntimeRenderKey,
    boxes: &[RuntimeRenderBox],
    scroll_containers: &[RuntimeScrollContainer],
    scroll_metadata: &[RuntimeScrollRenderMetadata],
    scroll_offsets: &BTreeMap<NodeId, (f32, f32)>,
) -> Result<(), RuntimeRenderError> {
    for text in texts {
        if !text.source().matches_text_source(key) {
            return Err(RuntimeRenderError::InvalidTextSource(text.node_id()));
        }
        let Some(index) = boxes
            .iter()
            .position(|render_box| render_box.node_id() == text.node_id())
        else {
            return Err(RuntimeRenderError::TextOwnerMissing(text.node_id()));
        };
        if scroll_containers
            .iter()
            .any(|container| container.owner() == text.node_id())
        {
            return Err(RuntimeRenderError::UnsupportedTextScroll(text.node_id()));
        }
        let (scroll_x_css_px, scroll_y_css_px) =
            scroll_offset_sum(scroll_metadata[index].scroll_ancestors(), scroll_offsets)?;
        text.apply_scroll_transform(scroll_x_css_px, scroll_y_css_px, boxes[index].clip_css_px())?;
    }
    Ok(())
}
