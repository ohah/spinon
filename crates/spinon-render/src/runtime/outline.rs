use spinon_core::NodeId;

use super::rounded::Rounded;
use super::{
    CssClip, CssRect, RuntimeBorder, RuntimeBorderSide, RuntimeBorderStyle, RuntimeCornerRadii,
    RuntimePixelRect, RuntimeRenderError, moved_rect, rounded_pixel_rects, snap_edges,
};

/// 요소를 두르는 선입니다. 자리를 차지하지 않고 입력도 받지 않습니다. 길이의 단위는 CSS px입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct RuntimeOutline {
    node_id: NodeId,
    /// 두르는 영역. 줄이 바뀌거나 상자를 품은 인라인 요소에는 여러 개가 있다.
    areas: Vec<CssRect>,
    side: RuntimeBorderSide,
    offset: f32,
    radii: RuntimeCornerRadii,
    clip: CssClip,
    rounded_clip: Option<u32>,
}

impl RuntimeOutline {
    /// `offset`은 영역에서 선까지의 거리입니다. 음수이면 영역의 안쪽에 그립니다.
    pub fn new(
        node_id: NodeId,
        areas: Vec<CssRect>,
        side: RuntimeBorderSide,
        offset: f32,
    ) -> Result<Self, RuntimeRenderError> {
        if areas.is_empty() || !offset.is_finite() {
            return Err(RuntimeRenderError::InvalidOutline);
        }
        Ok(Self {
            node_id,
            areas,
            side,
            offset,
            radii: RuntimeCornerRadii::NONE,
            clip: CssClip::unconstrained(),
            rounded_clip: None,
        })
    }

    /// 두르는 상자의 모서리입니다. 영역이 하나일 때만 씁니다.
    pub fn with_corner_radii(mut self, radii: RuntimeCornerRadii) -> Self {
        self.radii = radii;
        self
    }

    pub fn with_clip(mut self, clip: CssClip, rounded_clip: Option<u32>) -> Self {
        self.clip = clip;
        self.rounded_clip = rounded_clip;
        self
    }

    pub const fn node_id(&self) -> NodeId {
        self.node_id
    }

    /// 두르는 영역과 자르는 범위를 오른쪽과 아래로 옮깁니다.
    pub(super) fn moved_by(&self, by: [f32; 2]) -> Self {
        let areas = self.areas.iter().map(|area| moved_rect(*area, by));
        Self {
            areas: areas.collect(),
            clip: self.clip.moved_by(by),
            ..self.clone()
        }
    }

    pub fn areas_css_px(&self) -> &[CssRect] {
        &self.areas
    }

    pub const fn side(&self) -> RuntimeBorderSide {
        self.side
    }

    pub const fn clip_css_px(&self) -> CssClip {
        self.clip
    }

    pub const fn rounded_clip(&self) -> Option<u32> {
        self.rounded_clip
    }

    /// 기기의 픽셀로 잰 선의 너비와, 영역에서 떨어진 거리입니다. 선이 없으면 `None`입니다.
    fn width_and_offset(&self, scale: [f64; 2]) -> Option<[i32; 2]> {
        let width = f64::from(self.side.width_css_px());
        // 거리는 스타일을 계산할 때 이미 픽셀에 맞췄다.
        let offset = (f64::from(self.offset) * scale[0]).round() as i32;
        (width > 0.0).then(|| [((width * scale[0]).round() as i32).max(1), offset])
    }

    /// 상자 하나를 두르는 선을, 배율이 1인 테두리와 그 모서리, 테두리 상자로 바꿉니다. 단위는 기기의 픽셀입니다.
    pub(super) fn frame(
        &self,
        scale: [f64; 2],
    ) -> Option<(RuntimeBorder, RuntimeCornerRadii, [i32; 4])> {
        let [area] = &self.areas[..] else {
            return None;
        };
        let [width, offset] = self.width_and_offset(scale)?;
        self.around_one(snapped(*area, scale), width, offset, scale)
    }

    /// 선을 기기 픽셀에 맞춘 사각형으로 나눕니다. `scale`은 CSS 1px이 차지하는 가로와 세로 픽셀 수입니다.
    pub fn pixel_rects(&self, scale: [f64; 2]) -> Vec<RuntimePixelRect> {
        let Some([width, offset]) = self.width_and_offset(scale) else {
            return Vec::new();
        };
        let areas = self.areas.iter().map(|area| snapped(*area, scale));
        let areas: Vec<_> = areas.collect();
        if let [_] = areas.as_slice() {
            let Some((border, radii, outer)) = self.frame(scale) else {
                return Vec::new();
            };
            return match radii.is_zero() {
                true => border.pixel_rects(outer, [1.0; 2]),
                false => rounded_pixel_rects(None, border, radii, outer, [1.0; 2]),
            };
        }
        let Some(color) = self.side.paint().color() else {
            return Vec::new();
        };
        let outer = areas.iter().map(|area| grown(moved(*area, offset), width));
        let outer: Vec<_> = outer.collect();
        let third = (width + 1) / 3;
        let bands = match self.side.style() {
            RuntimeBorderStyle::Double if width >= 3 => vec![[0, third], [width - third, width]],
            _ => vec![[0, width]],
        };
        let rects = bands.into_iter().flat_map(|band| band_inside(&outer, band));
        rects
            .map(|edges| RuntimePixelRect { edges, color })
            .collect()
    }

    fn around_one(
        &self,
        area: [i32; 4],
        width: i32,
        offset: i32,
        scale: [f64; 2],
    ) -> Option<(RuntimeBorder, RuntimeCornerRadii, [i32; 4])> {
        let [left, top, right, bottom] = area;
        // Chrome은 크기가 없는 상자의 선이 상자 밖으로 나오지 않으면 그리지 않는다.
        if (left == right || top == bottom) && offset + width <= 0 {
            return None;
        }
        // 픽셀로 바꾼 길이를 그대로 쓰도록 배율이 1인 테두리로 그린다.
        let side = RuntimeBorderSide::new(width as f32, self.side.paint()).ok()?;
        let side = side.with_style(self.side.style());
        let border = RuntimeBorder::new(side, side, side, side);
        let outer = grown(moved(area, offset), width);
        if self.radii.is_zero() {
            return Some((border, RuntimeCornerRadii::NONE, outer));
        }
        let [left, top, right, bottom] = area.map(f64::from);
        let inner = Rounded::new([left, top], [right, bottom], self.radii.scaled(scale));
        // 상자가 작아서 멈춘 만큼만 모서리도 옮긴다.
        let by = [left - f64::from(outer[0]), top - f64::from(outer[1])];
        let radii = inner.radii.map(|radius| match radius.contains(&0.0) {
            true => [0.0; 2],
            false => [0, 1].map(|axis| (radius[axis] + by[axis]).max(0.0) as f32),
        });
        let radii = RuntimeCornerRadii::new(radii).unwrap_or_default();
        Some((border, radii, outer))
    }
}

fn snapped(area: CssRect, scale: [f64; 2]) -> [i32; 4] {
    snap_edges(area.edges_px(scale))
}

/// 영역의 네 변을 바깥으로 옮깁니다. 안쪽으로 많이 옮기면 영역의 가운데에서 멈춥니다.
fn moved(area: [i32; 4], offset: i32) -> [i32; 4] {
    let [left, top, right, bottom] = area;
    let [across, down] = [right - left, bottom - top].map(|side| offset.max(-side / 2));
    [left - across, top - down, right + across, bottom + down]
}

fn grown([left, top, right, bottom]: [i32; 4], by: i32) -> [i32; 4] {
    [left - by, top - by, right + by, bottom + by]
}

/// `rects`를 합친 영역에서 가장자리로부터 `from`과 `to` 픽셀 사이에 있는 띠를 사각형으로 나눕니다.
fn band_inside(rects: &[[i32; 4]], [from, to]: [i32; 2]) -> Vec<[i32; 4]> {
    let areas = Areas::new(rects);
    let mut rows: Vec<i32> = rects
        .iter()
        .flat_map(|[_, top, _, bottom]| [*top, *bottom])
        .flat_map(|y| [y - to, y - from, y + from, y + to])
        .collect();
    rows.sort_unstable();
    rows.dedup();
    let mut found = Vec::new();
    for row in rows.windows(2) {
        let [outer, inner] = [from, to].map(|depth| areas.spans_inside(row[0], depth));
        let mut holes = inner.into_iter().peekable();
        for [mut left, right] in outer {
            while let Some([hole, end]) = holes.next_if(|hole| hole[0] < right) {
                if left < hole {
                    found.push([left, row[0], hole, row[1]]);
                }
                left = end;
            }
            if left < right {
                found.push([left, row[0], right, row[1]]);
            }
        }
    }
    found
}

/// 위쪽 끝의 순서로 놓은 영역입니다. 줄이 많은 요소에서 가까운 영역만 찾아볼 수 있습니다.
struct Areas {
    rects: Vec<[i32; 4]>,
    /// 처음부터 이 영역까지에서 가장 아래에 있는 끝
    bottoms: Vec<i32>,
}

impl Areas {
    fn new(rects: &[[i32; 4]]) -> Self {
        let mut rects = rects.to_vec();
        rects.sort_unstable_by_key(|rect| rect[1]);
        let bottoms = rects.iter().scan(i32::MIN, |lowest, rect| {
            *lowest = rect[3].max(*lowest);
            Some(*lowest)
        });
        let bottoms = bottoms.collect();
        Self { rects, bottoms }
    }

    /// 합친 영역의 가장자리에서 `depth` 픽셀보다 안쪽에 있는, 높이가 `y`인 줄의 구간입니다.
    fn spans_inside(&self, y: i32, depth: i32) -> Vec<[i32; 2]> {
        let first = self.bottoms.partition_point(|bottom| *bottom < y - depth);
        let last = self.rects.partition_point(|rect| rect[1] <= y + depth);
        let near = self.rects.get(first..last).unwrap_or_default();
        let changes = near.iter().flat_map(|[_, top, _, bottom]| [*top, *bottom]);
        let changes = changes.filter(|at| (y - depth + 1..=y + depth).contains(at));
        let mut kept: Option<Vec<[i32; 2]>> = None;
        for row in changes.chain([y - depth]) {
            let mut spans: Vec<_> = near
                .iter()
                .filter(|[_, top, _, bottom]| (*top..*bottom).contains(&row))
                .map(|[left, _, right, _]| [*left, *right])
                .collect();
            spans.sort_unstable();
            let mut joined: Vec<[i32; 2]> = Vec::new();
            for [left, right] in spans {
                match joined.last_mut() {
                    Some(last) if left <= last[1] => last[1] = last[1].max(right),
                    _ => joined.push([left, right]),
                }
            }
            let shrunk = joined
                .iter()
                .map(|[left, right]| [left + depth, right - depth]);
            let shrunk = shrunk.filter(|[left, right]| left < right);
            kept = Some(match kept {
                None => shrunk.collect(),
                Some(kept) => common(&kept, &shrunk.collect::<Vec<_>>()),
            });
        }
        kept.unwrap_or_default()
    }
}

/// 두 목록에 모두 들어 있는 구간입니다.
fn common(a: &[[i32; 2]], b: &[[i32; 2]]) -> Vec<[i32; 2]> {
    let both = a.iter().flat_map(|a| {
        let both = b.iter().map(move |b| [a[0].max(b[0]), a[1].min(b[1])]);
        both.filter(|[left, right]| left < right)
    });
    both.collect()
}

#[cfg(test)]
#[path = "outline_tests.rs"]
mod tests;
