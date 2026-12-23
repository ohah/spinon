use spinon_render::{
    CssAxisClip, CssClip, CssRect, RuntimeMaskedRect, RuntimePaintCommand, RuntimePixelRect,
    RuntimeRenderBox, RuntimeRenderSnapshot, RuntimeRoundedClip, RuntimeRoundedMask,
    RuntimeSrgbColor, rounded_pixel_rects,
};

/// 배율이 1인 장면을 그리는 순서대로 섞은 화면이다. 채널은 0~255이다.
pub(super) struct Raster {
    size: [i32; 2],
    pixels: Vec<[f64; 3]>,
}

impl Raster {
    pub(super) fn new(scene: &RuntimeRenderSnapshot, size: [i32; 2], canvas: [f64; 3]) -> Self {
        let mut raster = Self {
            size,
            pixels: vec![canvas; (size[0] * size[1]) as usize],
        };
        for command in scene.paint_commands() {
            match *command {
                RuntimePaintCommand::DrawBox { index } => raster.draw_box(scene, index),
                RuntimePaintCommand::DrawText { index } => raster.draw_text(scene, index),
                RuntimePaintCommand::DrawImage { index } => raster.draw_image(scene, index),
                _ => panic!("기본 HTML에 없는 그리기 명령: {command:?}"),
            }
        }
        raster
    }

    pub(super) fn at(&self, [x, y]: [i32; 2]) -> [f64; 3] {
        self.pixels[(y * self.size[0] + x) as usize]
    }

    fn blend(&mut self, [x, y]: [i32; 2], color: RuntimeSrgbColor, coverage: f64) {
        if !(0..self.size[0]).contains(&x) || !(0..self.size[1]).contains(&y) {
            return;
        }
        let alpha = f64::from(color.alpha()) * coverage;
        let channels = [color.red(), color.green(), color.blue()];
        let pixel = &mut self.pixels[(y * self.size[0] + x) as usize];
        for (value, channel) in pixel.iter_mut().zip(channels) {
            *value = *value * (1. - alpha) + f64::from(channel) * 255. * alpha;
        }
    }

    fn fill(&mut self, edges: [i32; 4], color: RuntimeSrgbColor, coverage: f64) {
        let [left, top, right, bottom] = edges;
        for y in top.max(0)..bottom.min(self.size[1]) {
            for x in left.max(0)..right.min(self.size[0]) {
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
        let edges = clipped(edges, clip);
        if mask.is_empty() {
            self.fill(edges, color, 1.);
            return;
        }
        for piece in mask.split(edges) {
            self.fill(piece.edges, color, f64::from(piece.coverage));
        }
    }

    fn draw_box(&mut self, scene: &RuntimeRenderSnapshot, index: usize) {
        let item = scene.boxes()[index];
        let clip = item.clip_css_px();
        let mask = scene.rounded_mask(item.rounded_clip(), [1.; 2]);
        let rect = item.frame_css_px();
        let [left, top] = [rect.x(), rect.y()];
        let edges = [left, top, left + rect.width(), top + rect.height()];
        let outer = edges.map(|edge| edge.round() as i32);
        let (background, border) = (item.paint().color(), item.border());
        let radii = item.corner_radii();
        self.draw_shadows(scene, &item, outer, false);
        if !radii.is_zero() {
            for rect in rounded_pixel_rects(background, border, radii, outer, [1., 1.]) {
                self.fill_inside(rect.edges, rect.color, clip, &mask);
            }
            self.draw_shadows(scene, &item, outer, true);
            return;
        }
        if let Some(color) = background {
            self.fill_inside(outer, color, clip, &mask);
        }
        self.draw_shadows(scene, &item, outer, true);
        for RuntimePixelRect { edges, color } in border.pixel_rects(outer, [1., 1.]) {
            self.fill_inside(edges, color, clip, &mask);
        }
    }

    fn draw_shadows(
        &mut self,
        scene: &RuntimeRenderSnapshot,
        item: &RuntimeRenderBox,
        outer: [i32; 4],
        is_inset: bool,
    ) {
        let bounds = clipped([0, 0, self.size[0], self.size[1]], item.clip_css_px());
        for paint in scene.shadow_paints(item, outer, bounds, [1.; 2], is_inset) {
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
        let clip = text.clip_css_px();
        let mask = scene.rounded_mask(text.rounded_clip(), [1.; 2]);
        let origin = [text.origin_x_css_px(), text.origin_y_css_px()];
        let [left, top] = origin.map(|edge| edge.round() as i32);
        let mut rects = text.rects().iter().peekable();
        for number in 0..=text.glyphs().len() {
            while let Some(item) = rects.next_if(|item| item.before_glyph() <= number) {
                let rect = item.rect_css_px();
                let (x, y) = (left as f32 + rect.x(), top as f32 + rect.y());
                let edges = [x, y, x + rect.width(), y + rect.height()];
                let edges = edges.map(|edge| edge.round() as i32);
                self.fill_inside(edges, item.color(), clip, &mask);
            }
            let Some(glyph) = text.glyphs().get(number) else {
                continue;
            };
            let colors = text.glyph_colors();
            let color = colors.map_or(text.color(), |list| list[number]);
            let x = left + glyph.origin_x_px() + glyph.left_px();
            let y = top + glyph.baseline_y_px() + glyph.top_px();
            let width = glyph.width_px() as i32;
            for (index, coverage) in glyph.pixels().iter().enumerate() {
                let index = index as i32;
                let (x, y) = (x + index % width, y + index / width);
                let alpha = color.alpha() * f32::from(*coverage) / 255.;
                let color = RuntimeSrgbColor::new(color.red(), color.green(), color.blue(), alpha);
                self.fill_inside([x, y, x + 1, y + 1], color.unwrap(), clip, &mask);
            }
        }
    }

    /// 원래 크기로 그린 이미지만 받는다. 픽셀마다 원본의 색을 그대로 칠한다.
    fn draw_image(&mut self, scene: &RuntimeRenderSnapshot, index: usize) {
        let image = &scene.images()[index];
        let owner = scene
            .boxes()
            .iter()
            .find(|item| item.node_id() == image.node_id());
        let item = owner.unwrap();
        let outer = item.frame_css_px();
        let object = image.object_rect_css_px(outer).unwrap();
        let size = [image.width(), image.height()].map(|side| side as i32);
        assert_eq!(
            [object.width(), object.height()],
            size.map(|side| side as f32)
        );
        let content = image.content_rect_css_px(outer).unwrap();
        let mut mask = scene.rounded_mask(item.rounded_clip(), [1.; 2]);
        if !item.corner_radii().is_zero() {
            let insets = image.content_insets_css_px();
            let clip = RuntimeRoundedClip::new(outer, item.corner_radii(), insets, None);
            mask.push(clip.unwrap(), [1.; 2]);
        }
        let edges = |rect: CssRect| {
            let (x, y) = (rect.x(), rect.y());
            [x, y, x + rect.width(), y + rect.height()].map(|edge| edge.round() as i32)
        };
        let ([left, top, ..], bounds) = (edges(object), edges(content));
        for (index, texel) in image.rgba8().chunks(4).enumerate() {
            let index = index as i32;
            let (x, y) = (left + index % size[0], top + index / size[0]);
            if x < bounds[0] || y < bounds[1] || x >= bounds[2] || y >= bounds[3] {
                continue;
            }
            let [red, green, blue, alpha] = [0, 1, 2, 3].map(|at| f32::from(texel[at]) / 255.);
            let color = RuntimeSrgbColor::new(red, green, blue, alpha).unwrap();
            self.fill_inside([x, y, x + 1, y + 1], color, item.clip_css_px(), &mask);
        }
    }
}

fn clipped([left, top, right, bottom]: [i32; 4], clip: CssClip) -> [i32; 4] {
    let within = |low: i32, high: i32, axis: Option<CssAxisClip>| match axis {
        Some(axis) => {
            let [min, max] = [axis.min(), axis.max()].map(|edge| edge.round() as i32);
            (low.max(min), high.min(max))
        }
        None => (low, high),
    };
    let ((left, right), (top, bottom)) =
        (within(left, right, clip.x()), within(top, bottom, clip.y()));
    [left, top, right, bottom]
}
