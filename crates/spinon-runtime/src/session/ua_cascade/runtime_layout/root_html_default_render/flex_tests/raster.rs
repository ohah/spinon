use spinon_render::{
    CssAxisClip, CssClip, CssRect, RuntimeBackgroundPaint, RuntimeBorderStyle, RuntimeMaskedRect,
    RuntimePaintCommand, RuntimePixelRect, RuntimeRenderBox, RuntimeRenderSnapshot,
    RuntimeRoundedClip, RuntimeRoundedMask, RuntimeScrollPlace, RuntimeSrgbColor, RuntimeTextStep,
    rounded_pixel_rects, snap_edges, snap_to_pixel,
};

/// 장면을 그리는 순서대로 섞은 화면이다. 채널은 0~255이고 크기의 단위는 픽셀이다.
pub(super) struct Raster {
    scale: f64,
    size: [i32; 2],
    /// 지금 칠하는 것을 왼쪽과 위로 옮긴 거리
    scroll: [i32; 2],
    /// 지금 칠하는 것이 보이는 화면의 왼쪽, 위, 오른쪽, 아래 픽셀. 스크롤 상자 안에서는 그 상자의 창이다.
    view: [i32; 4],
    pixels: Vec<[f64; 3]>,
    /// 글자의 가장자리에 있는 픽셀
    glyph_edges: Vec<bool>,
    /// 아직 섞지 않은 반투명한 묶음. 안쪽 묶음이 뒤에 있다.
    groups: Vec<Group>,
}

/// 칠한 줄만 만들어 두는 투명한 그림이다. 색에는 불투명도를 미리 곱해 둔다.
struct Group {
    opacity: f64,
    rows: std::collections::BTreeMap<i32, Vec<[f64; 4]>>,
}

impl Raster {
    pub(super) fn new(scene: &RuntimeRenderSnapshot, size: [i32; 2], canvas: [f64; 3]) -> Self {
        Self::new_at_scale(scene, 1., size, canvas)
    }

    pub(super) fn new_at_scale(
        scene: &RuntimeRenderSnapshot,
        scale: f64,
        size: [i32; 2],
        canvas: [f64; 3],
    ) -> Self {
        let mut raster = Self {
            scale,
            size,
            scroll: [0; 2],
            view: [0, 0, size[0], size[1]],
            pixels: vec![canvas; (size[0] * size[1]) as usize],
            glyph_edges: vec![false; (size[0] * size[1]) as usize],
            groups: Vec::new(),
        };
        for command in scene.paint_commands() {
            let place = match *command {
                RuntimePaintCommand::DrawBox { index } => {
                    Some(scene.box_place(scene.boxes()[index].node_id()))
                }
                RuntimePaintCommand::DrawText { index } => {
                    Some(scene.text_place(scene.texts()[index].node_id()))
                }
                RuntimePaintCommand::DrawImage { index } => {
                    Some(scene.box_place(scene.images()[index].node_id()))
                }
                RuntimePaintCommand::DrawOutline { index } => {
                    Some(scene.box_place(scene.outlines()[index].node_id()))
                }
                _ => None,
            };
            raster.place(place);
            if let (RuntimePaintCommand::DrawText { .. }, Some(place)) = (command, place) {
                raster.scroll = place.text_scroll_px();
            }
            match *command {
                RuntimePaintCommand::DrawBox { index } => raster.draw_box(scene, index),
                RuntimePaintCommand::DrawText { index } => raster.draw_text(scene, index),
                RuntimePaintCommand::DrawImage { index } => raster.draw_image(scene, index),
                RuntimePaintCommand::DrawOutline { index } => raster.draw_outline(scene, index),
                RuntimePaintCommand::BeginGroup { opacity } => raster.groups.push(Group {
                    opacity: f64::from(opacity),
                    rows: Default::default(),
                }),
                RuntimePaintCommand::FillGroup { color } => {
                    raster.fill([0, 0, size[0], size[1]], color, 1.);
                }
                RuntimePaintCommand::FilterGroup(filter) => {
                    let group = raster.groups.last_mut().unwrap();
                    if let spinon_render::ColorFilter::Opacity(v) = filter {
                        group.opacity *= f64::from(v);
                        continue;
                    }
                    let matrix = spinon_render::color_matrix(filter);
                    for pixel in group.rows.values_mut().flatten() {
                        let [r, g, b, a] = *pixel;
                        for (channel, row) in matrix.iter().enumerate() {
                            let [x, y, z, w] = row.map(f64::from);
                            pixel[channel] =
                                (r * x + g * y + b * z + a * 255. * w).clamp(0., a * 255.);
                        }
                    }
                }
                RuntimePaintCommand::EndGroup => raster.end_group(),
            }
        }
        assert!(raster.groups.is_empty());
        raster
    }

    /// 그리는 것이 스크롤에 따라 놓이는 자리와 보이는 범위를 정한다.
    fn place(&mut self, place: Option<RuntimeScrollPlace<'_>>) {
        self.scroll = [0; 2];
        self.view = [0, 0, self.size[0], self.size[1]];
        let Some(place) = place else {
            return;
        };
        for (clip, scroll) in place.ports() {
            self.scroll = scroll;
            let [left, top, right, bottom] = self.clipped(self.screen(), clip);
            let [across, down] = scroll;
            self.view = [left - across, top - down, right - across, bottom - down];
        }
        self.scroll = place.scroll_px();
    }

    fn scales(&self) -> [f64; 2] {
        [self.scale; 2]
    }

    fn snap(&self, css_px: f32) -> i32 {
        snap_to_pixel(f64::from(css_px) * self.scale)
    }

    fn snap_edges(&self, edges: [f32; 4]) -> [i32; 4] {
        snap_edges(edges.map(|edge| f64::from(edge) * self.scale))
    }

    pub(super) fn at(&self, [x, y]: [i32; 2]) -> [f64; 3] {
        self.pixels[(y * self.size[0] + x) as usize]
    }

    fn index(&self, at: [i32; 2]) -> Option<usize> {
        let [x, y] = [0, 1].map(|axis| at[axis] - self.scroll[axis]);
        let [left, top, right, bottom] = self.view;
        let is_inside = (left..right).contains(&x) && (top..bottom).contains(&y);
        is_inside.then_some((y * self.size[0] + x) as usize)
    }

    pub(super) fn is_glyph_edge(&self, at: [i32; 2]) -> bool {
        self.glyph_edges[(at[1] * self.size[0] + at[0]) as usize]
    }

    fn blend(&mut self, at: [i32; 2], color: RuntimeSrgbColor, coverage: f64) {
        let Some(index) = self.index(at) else {
            return;
        };
        let alpha = f64::from(color.alpha()) * coverage;
        let channels = [color.red(), color.green(), color.blue()];
        let [red, green, blue] = channels.map(|channel| f64::from(channel) * 255. * alpha);
        self.put(index, [red, green, blue, alpha]);
    }

    /// 불투명도를 미리 곱한 색을 가장 안쪽 묶음이나 화면에 섞는다.
    fn put(&mut self, index: usize, [red, green, blue, alpha]: [f64; 4]) {
        let width = self.size[0] as usize;
        let mix = |value: &mut f64, channel: f64| *value = *value * (1. - alpha) + channel;
        if let Some(group) = self.groups.last_mut() {
            let row = group.rows.entry((index / width) as i32);
            let pixel = &mut row.or_insert_with(|| vec![[0.; 4]; width])[index % width];
            for (value, channel) in pixel.iter_mut().zip([red, green, blue, alpha]) {
                mix(value, channel);
            }
            return;
        }
        for (value, channel) in self.pixels[index].iter_mut().zip([red, green, blue]) {
            mix(value, channel);
        }
    }

    fn end_group(&mut self) {
        let group = self.groups.pop().unwrap();
        for (row, pixels) in group.rows {
            for (x, pixel) in pixels.into_iter().enumerate() {
                let index = row as usize * self.size[0] as usize + x;
                self.put(index, pixel.map(|channel| channel * group.opacity));
            }
        }
    }

    fn fill(&mut self, edges: [i32; 4], color: RuntimeSrgbColor, coverage: f64) {
        let [left, top, right, bottom] = edges;
        let screen = self.screen();
        for y in top.max(screen[1])..bottom.min(screen[3]) {
            for x in left.max(screen[0])..right.min(screen[2]) {
                self.blend([x, y], color, coverage);
            }
        }
    }

    /// 조상의 네모난 영역과 둥근 영역 안에 있는 부분만 칠한다.
    fn fill_inside(
        &mut self,
        edges: [i32; 4],
        color: RuntimeSrgbColor,
        clip: CssClip,
        mask: &RuntimeRoundedMask,
    ) {
        let edges = self.clipped(edges, clip);
        if mask.is_empty() {
            self.fill(edges, color, 1.);
            return;
        }
        for piece in mask.split(edges) {
            self.fill(piece.edges, color, f64::from(piece.coverage));
        }
    }

    fn draw_box(&mut self, scene: &RuntimeRenderSnapshot, index: usize) {
        let item = &scene.boxes()[index];
        let mapped = scene.mapped_box(item, self.scales());
        let place = scene.box_place(item.node_id());
        let item = place.shown_box(item);
        if let Some([under, over]) = mapped {
            let outer = snap_edges(item.frame_css_px().edges_px(self.scales()));
            let screen = self.screen();
            let border = item.border();
            let sides = [border.top(), border.right(), border.bottom(), border.left()];
            let is_plain = item.corner_radii().is_zero()
                && sides.iter().all(|side| side.paint() == sides[0].paint());
            // 옮긴 곡선과, 색이 다른 테두리가 만나는 자리에서는 덮인 비율을 구하는 식이 Chrome과 조금 다르다.
            for rect in under.iter().chain(&over).filter(|_| !is_plain) {
                self.mark_partial(rect);
            }
            // 돌리거나 기울인 상자에서는 점선과 단추, 색이 다른 변, 둥글게 자른 곳의 섞인 픽셀이 Chrome과 조금 다르다.
            let map = scene.box_place(item.node_id()).map();
            let is_turned = map.is_some_and(|map| !map.is_upright());
            let is_dashed = matches!(
                border.top().style(),
                RuntimeBorderStyle::Dashed | RuntimeBorderStyle::Dotted
            );
            let is_odd = !is_plain
                || is_dashed
                || item.native_button().is_some()
                || item.rounded_clip().is_some();
            if is_turned && is_dashed {
                for rect in over.iter().filter(|rect| rect.color.alpha() < 0.97) {
                    self.mark_around(rect.edges);
                }
            }
            if is_turned && is_odd {
                let single = |rect: &&RuntimePixelRect| {
                    let [left, top, right, bottom] = rect.edges;
                    right - left == 1 && bottom - top == 1
                };
                for rect in under.iter().chain(&over).filter(single) {
                    self.mark_around(rect.edges);
                }
            }
            if is_turned {
                let shadows = scene.shadow_paints(&item, outer, screen, self.scales(), true);
                let pieces = shadows.iter().flat_map(|shadow| &shadow.rects);
                for piece in pieces.filter(|piece| piece.coverage < 0.97) {
                    self.mark_around(piece.edges);
                }
            }
            self.draw_shadows_in(scene, &item, outer, screen, false);
            for RuntimePixelRect { edges, color } in under {
                self.fill(edges, color, 1.);
            }
            for paint in scene.background_paints(&item, screen, self.scales()) {
                for RuntimeMaskedRect { edges, coverage } in
                    paint.rects.iter().filter(|_| !is_plain)
                {
                    let color = RuntimeSrgbColor::new(0., 0., 0., *coverage).unwrap();
                    self.mark_partial(&RuntimePixelRect {
                        edges: *edges,
                        color,
                    });
                }
                self.draw_background(&paint, &paint.rects, [0; 2]);
            }
            self.draw_shadows_in(scene, &item, outer, screen, true);
            for RuntimePixelRect { edges, color } in over {
                self.fill(edges, color, 1.);
            }
            return;
        }
        let clip = item.clip_css_px();
        let mask = place.rounded_mask(item.rounded_clip(), self.scales());
        let rect = item.frame_css_px();
        let [left, top] = [rect.x(), rect.y()];
        let edges = [left, top, left + rect.width(), top + rect.height()];
        let outer = self.snap_edges(edges);
        let (background, border) = (item.paint().color(), item.border());
        let radii = item.corner_radii();
        let scales = self.scales();
        self.draw_shadows(scene, &item, outer, false);
        let has_layers = item.has_backgrounds();
        let [under, over] = if let Some(button) = item.native_button() {
            [button.pixel_rects(outer, scales), Vec::new()]
        } else if radii.is_zero() {
            let background = background.map(|color| RuntimePixelRect {
                edges: outer,
                color,
            });
            [
                background.into_iter().collect(),
                border.pixel_rects(outer, scales),
            ]
        } else if has_layers {
            // 배경색은 층과 함께 합쳐서 칠한다.
            [
                Vec::new(),
                rounded_pixel_rects(None, border, radii, outer, scales),
            ]
        } else {
            [
                rounded_pixel_rects(background, border, radii, outer, scales),
                Vec::new(),
            ]
        };
        for RuntimePixelRect { edges, color } in under {
            self.fill_inside(edges, color, clip, &mask);
        }
        self.draw_backgrounds(scene, &item);
        self.draw_shadows(scene, &item, outer, true);
        for RuntimePixelRect { edges, color } in over {
            self.fill_inside(edges, color, clip, &mask);
        }
    }

    fn draw_backgrounds(&mut self, scene: &RuntimeRenderSnapshot, item: &RuntimeRenderBox) {
        let bounds = self.clipped(self.screen(), item.clip_css_px());
        for paint in scene.background_paints(item, bounds, self.scales()) {
            self.draw_background(&paint, &paint.rects, [0; 2]);
        }
    }

    /// 화면에 보이는 내용의 왼쪽, 위, 오른쪽, 아래 끝
    fn screen(&self) -> [i32; 4] {
        [0, 1, 2, 3].map(|side| self.view[side] + self.scroll[side % 2])
    }

    /// `paint`는 `origin`에서 잰 픽셀에 놓여 있다.
    fn draw_background(
        &mut self,
        paint: &RuntimeBackgroundPaint,
        rects: &[RuntimeMaskedRect],
        origin: [i32; 2],
    ) {
        for RuntimeMaskedRect { edges, coverage } in rects {
            let [left, top, right, bottom] = *edges;
            for (x, y) in (top..bottom).flat_map(|y| (left..right).map(move |x| (x, y))) {
                let Some(index) = self.index([x, y]) else {
                    continue;
                };
                let [red, green, blue, alpha] = paint
                    .color_at([x - origin[0], y - origin[1]])
                    .map(|channel| channel * f64::from(*coverage));
                self.put(index, [red * 255., green * 255., blue * 255., alpha]);
            }
        }
    }

    fn draw_outline(&mut self, scene: &RuntimeRenderSnapshot, index: usize) {
        let outline = &scene.outlines()[index];
        if let Some(rects) = scene.mapped_outline(outline, self.scales()) {
            for RuntimePixelRect { edges, color } in rects {
                self.fill(edges, color, 1.);
            }
            return;
        }
        let place = scene.box_place(outline.node_id());
        let outline = place.shown_outline(outline);
        let mask = place.rounded_mask(outline.rounded_clip(), self.scales());
        for RuntimePixelRect { edges, color } in outline.pixel_rects(self.scales()) {
            self.fill_inside(edges, color, outline.clip_css_px(), &mask);
        }
    }

    fn draw_shadows(
        &mut self,
        scene: &RuntimeRenderSnapshot,
        item: &RuntimeRenderBox,
        outer: [i32; 4],
        is_inset: bool,
    ) {
        let bounds = self.clipped(self.screen(), item.clip_css_px());
        self.draw_shadows_in(scene, item, outer, bounds, is_inset);
    }

    fn draw_shadows_in(
        &mut self,
        scene: &RuntimeRenderSnapshot,
        item: &RuntimeRenderBox,
        outer: [i32; 4],
        bounds: [i32; 4],
        is_inset: bool,
    ) {
        for paint in scene.shadow_paints(item, outer, bounds, self.scales(), is_inset) {
            for RuntimeMaskedRect { edges, coverage } in paint.rects {
                let [left, top, right, bottom] = edges;
                for (x, y) in (top..bottom).flat_map(|y| (left..right).map(move |x| (x, y))) {
                    let center = [f64::from(x) + 0.5, f64::from(y) + 0.5];
                    let blur = paint.blur.map_or(1., |blur| blur.coverage_at(center));
                    self.blend([x, y], paint.color, f64::from(coverage) * blur);
                }
            }
        }
    }

    fn draw_text(&mut self, scene: &RuntimeRenderSnapshot, index: usize) {
        let text = &scene.texts()[index];
        let place = scene.text_place(text.node_id());
        let text = &*place.shown_text(text);
        let (clip, mask) = place.text_clip(text, self.scales());
        let origin = [text.origin_x_css_px(), text.origin_y_css_px()];
        let [left, top] = origin.map(|edge| self.snap(edge));
        for step in text.steps() {
            let number = match step {
                RuntimeTextStep::Rect(index) => {
                    let item = text.rects()[index];
                    let rect = item.rect_css_px();
                    let (x, y) = (origin[0] + rect.x(), origin[1] + rect.y());
                    let exact = [x, y, x + rect.width(), y + rect.height()];
                    let edges = self.snap_edges(exact);
                    self.fill_inside(edges, item.color(), clip, &mask);
                    // 돌린 밑줄은 획을 피한 자리의 끝이 Chrome과 조금 다르다.
                    let is_turned = place.map().is_some_and(|map| !map.is_upright());
                    if is_turned && edges[2] - edges[0] == 1 && edges[3] - edges[1] == 1 {
                        self.mark_around(edges);
                    }
                    // 밑줄의 양 끝은 글자의 자리를 따르므로 픽셀을 다 덮지 않는다.
                    for end in [exact[0], exact[2]].map(|end| f64::from(end) * self.scale) {
                        if (end - end.round()).abs() < 0.01 {
                            continue;
                        }
                        for row in edges[1]..edges[3] {
                            if let Some(index) = self.index([end.floor() as i32, row]) {
                                self.glyph_edges[index] = true;
                            }
                        }
                    }
                    continue;
                }
                RuntimeTextStep::Background(index) => {
                    let background = &text.backgrounds()[index];
                    let bounds = self.clipped(self.screen(), clip);
                    let scales = self.scales();
                    let paint =
                        scene.text_background_paint(text, background, [left, top], bounds, scales);
                    if let Some(paint) = paint {
                        self.draw_background(&paint, &paint.rects, [left, top]);
                    }
                    continue;
                }
                RuntimeTextStep::Glyph(index) => index,
            };
            let glyph = &text.glyphs()[number];
            let colors = text.glyph_colors();
            let color = colors.map_or(text.color(), |list| list[number]);
            let x = left + glyph.origin_x_px() + glyph.left_px();
            let y = top + glyph.baseline_y_px() + glyph.top_px();
            let width = glyph.width_px() as i32;
            self.mark_glyph_edges([x, y], width, glyph.pixels());
            for (index, coverage) in glyph.pixels().iter().enumerate() {
                let index = index as i32;
                let (x, y) = (x + index % width, y + index / width);
                let alpha = color.alpha() * f32::from(*coverage) / 255.;
                let color = RuntimeSrgbColor::new(color.red(), color.green(), color.blue(), alpha);
                self.fill_inside([x, y, x + 1, y + 1], color.unwrap(), clip, &mask);
            }
        }
    }

    /// 배경과 테두리가 다 덮지 않은 픽셀을 적어 둔다.
    fn mark_partial(&mut self, rect: &RuntimePixelRect) {
        let [left, top, right, bottom] = rect.edges;
        if rect.color.alpha() == 1. {
            return;
        }
        for (x, y) in (top..bottom).flat_map(|y| (left..right).map(move |x| (x, y))) {
            if let Some(index) = self.index([x, y]) {
                self.glyph_edges[index] = true;
            }
        }
    }

    /// 사각형과 그 둘레의 픽셀을 적어 둔다.
    fn mark_around(&mut self, [left, top, right, bottom]: [i32; 4]) {
        for (x, y) in (top - 1..=bottom).flat_map(|y| (left - 1..=right).map(move |x| (x, y))) {
            if let Some(index) = self.index([x, y]) {
                self.glyph_edges[index] = true;
            }
        }
    }

    /// 글자가 닿은 픽셀과 그 둘레에서 다 덮지 않은 픽셀을 적어 둔다.
    fn mark_glyph_edges(&mut self, [left, top]: [i32; 2], width: i32, pixels: &[u8]) {
        let coverage = |x: i32, y: i32| {
            let is_inside = (0..width).contains(&x) && y >= 0;
            let index = is_inside.then_some((y * width + x) as usize);
            index.and_then(|index| pixels.get(index)).copied()
        };
        for index in 0..pixels.len() as i32 {
            let (x, y) = (index % width, index / width);
            if coverage(x, y) < Some(8) {
                continue;
            }
            for (x, y) in (y - 1..=y + 1).flat_map(|y| (x - 1..=x + 1).map(move |x| (x, y))) {
                if coverage(x, y).unwrap_or(0) < 248
                    && let Some(index) = self.index([left + x, top + y])
                {
                    self.glyph_edges[index] = true;
                }
            }
        }
    }

    /// 한 가지 색의 이미지이거나, 배율이 1이고 원래 크기로 그린 이미지만 받는다. 픽셀마다 원본의 색을 그대로 칠한다.
    fn draw_image(&mut self, scene: &RuntimeRenderSnapshot, index: usize) {
        let image = &scene.images()[index];
        let owner = scene
            .boxes()
            .iter()
            .find(|item| item.node_id() == image.node_id());
        let place = scene.box_place(image.node_id());
        let item = &place.shown_box(owner.unwrap());
        let outer = item.frame_css_px();
        let object = image.object_rect_css_px(outer).unwrap();
        let content = image.content_rect_css_px(outer).unwrap();
        let mut mask = place.rounded_mask(item.rounded_clip(), self.scales());
        if !item.corner_radii().is_zero() {
            let insets = image.content_insets_css_px();
            let clip = RuntimeRoundedClip::new(outer, item.corner_radii(), insets, None);
            mask.push(clip.unwrap(), self.scales(), [0; 2]);
        }
        let edges = |rect: CssRect| {
            let (x, y) = (rect.x(), rect.y());
            [x, y, x + rect.width(), y + rect.height()].map(|edge| edge.round() as i32)
        };
        let mut texels = image.rgba8().chunks(4);
        let color = |texel: &[u8]| {
            let [red, green, blue, alpha] = [0, 1, 2, 3].map(|at| f32::from(texel[at]) / 255.);
            RuntimeSrgbColor::new(red, green, blue, alpha).unwrap()
        };
        let first = texels.next().unwrap();
        if texels.all(|texel| texel == first) {
            let (x, y) = (content.x(), content.y());
            let edges = [x, y, x + content.width(), y + content.height()];
            let edges = self.snap_edges(edges);
            let insets = image.content_insets_css_px();
            if let Some((map, pieces)) = scene.mapped_image(item, edges, insets, self.scales()) {
                for piece in pieces {
                    if !map.is_upright() && piece.coverage < 0.97 {
                        self.mark_around(piece.edges);
                    }
                    self.fill(piece.edges, color(first), f64::from(piece.coverage));
                    if !item.corner_radii().is_zero() {
                        let color = RuntimeSrgbColor::new(0., 0., 0., piece.coverage).unwrap();
                        self.mark_partial(&RuntimePixelRect {
                            edges: piece.edges,
                            color,
                        });
                    }
                }
                return;
            }
            self.fill_inside(edges, color(first), item.clip_css_px(), &mask);
            return;
        }
        assert_eq!(self.scale, 1.);
        let size = [image.width(), image.height()].map(|side| side as i32);
        assert_eq!(
            [object.width(), object.height()],
            size.map(|side| side as f32)
        );
        let ([left, top, ..], bounds) = (edges(object), edges(content));
        for (index, texel) in image.rgba8().chunks(4).enumerate() {
            let index = index as i32;
            let (x, y) = (left + index % size[0], top + index / size[0]);
            if x < bounds[0] || y < bounds[1] || x >= bounds[2] || y >= bounds[3] {
                continue;
            }
            self.fill_inside(
                [x, y, x + 1, y + 1],
                color(texel),
                item.clip_css_px(),
                &mask,
            );
        }
    }

    fn clipped(&self, [left, top, right, bottom]: [i32; 4], clip: CssClip) -> [i32; 4] {
        let within = |low: i32, high: i32, axis: Option<CssAxisClip>| match axis {
            Some(axis) => {
                let [min, max] = [axis.min(), axis.max()].map(|edge| self.snap(edge));
                (low.max(min), high.min(max))
            }
            None => (low, high),
        };
        let ((left, right), (top, bottom)) =
            (within(left, right, clip.x()), within(top, bottom, clip.y()));
        [left, top, right, bottom]
    }
}
