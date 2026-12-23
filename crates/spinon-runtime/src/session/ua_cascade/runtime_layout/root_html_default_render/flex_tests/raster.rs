use spinon_render::{
    RuntimePaintCommand, RuntimePixelRect, RuntimeRenderSnapshot, RuntimeSrgbColor,
    rounded_pixel_rects,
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

    fn fill(&mut self, [left, top, right, bottom]: [i32; 4], color: RuntimeSrgbColor) {
        for y in top.max(0)..bottom.min(self.size[1]) {
            for x in left.max(0)..right.min(self.size[0]) {
                self.blend([x, y], color, 1.);
            }
        }
    }

    fn draw_box(&mut self, scene: &RuntimeRenderSnapshot, index: usize) {
        let item = scene.boxes()[index];
        let rect = item.frame_css_px();
        let [left, top] = [rect.x(), rect.y()];
        let edges = [left, top, left + rect.width(), top + rect.height()];
        let outer = edges.map(|edge| edge.round() as i32);
        let (background, border) = (item.paint().color(), item.border());
        let radii = item.corner_radii();
        if !radii.is_zero() {
            for rect in rounded_pixel_rects(background, border, radii, outer, [1., 1.]) {
                self.fill(rect.edges, rect.color);
            }
            return;
        }
        if let Some(color) = background {
            self.fill(outer, color);
        }
        for RuntimePixelRect { edges, color } in border.pixel_rects(outer, [1., 1.]) {
            self.fill(edges, color);
        }
    }

    fn draw_text(&mut self, scene: &RuntimeRenderSnapshot, index: usize) {
        let text = &scene.texts()[index];
        let origin = [text.origin_x_css_px(), text.origin_y_css_px()];
        let [left, top] = origin.map(|edge| edge.round() as i32);
        let mut rects = text.rects().iter().peekable();
        for number in 0..=text.glyphs().len() {
            while let Some(item) = rects.next_if(|item| item.before_glyph() <= number) {
                let rect = item.rect_css_px();
                let (x, y) = (left as f32 + rect.x(), top as f32 + rect.y());
                let edges = [x, y, x + rect.width(), y + rect.height()];
                self.fill(edges.map(|edge| edge.round() as i32), item.color());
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
                let place = [x + index % width, y + index / width];
                self.blend(place, color, f64::from(*coverage) / 255.);
            }
        }
    }
}
