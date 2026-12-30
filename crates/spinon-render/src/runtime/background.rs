mod bitmap;
mod place;
pub use bitmap::{RuntimeBackgroundBitmap, RuntimeBackgroundBrush, RuntimeBackgroundImage};
#[cfg(test)]
mod tests;

pub use place::RuntimeBackgroundPlace;

use super::{
    CssRect, RuntimeBorder, RuntimeGradient, RuntimeInk, RuntimeLength, RuntimeMaskedRect,
    RuntimePixelMap, RuntimePlacedGradient, RuntimeSrgbColor, snap_to_pixel,
};

/// 그림을 한 축에서 반복하는 방법입니다.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RuntimeBackgroundRepeat {
    #[default]
    Repeat,
    NoRepeat,
    /// 잘리지 않는 만큼만 놓고 남은 자리를 그림 사이에 나눈다.
    Space,
    /// 잘리지 않도록 그림의 크기를 바꾼다.
    Round,
}

/// 상자의 배경에 놓는 그림 한 층입니다. 단위는 CSS px입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct RuntimeBackgroundLayer {
    pub image: RuntimeBackgroundImage,
    pub position: [RuntimeLength; 2],
    /// 그림의 크기. 자동 크기는 PNG의 고유 크기와 비율 또는 그러데이션을 놓을 자리로 정한다.
    pub size: [Option<RuntimeLength>; 2],
    pub repeat: [RuntimeBackgroundRepeat; 2],
    /// 그림을 놓는 기준 상자
    pub origin: RuntimeBackgroundBox,
    /// 칠할 자리
    pub clip: RuntimeBackgroundBox,
    pub edges: RuntimeBackgroundEdges,
}

/// 배경의 기준이 되는 상자입니다.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RuntimeBackgroundBox {
    #[default]
    Border,
    Padding,
    Content,
    /// 요소의 글이 덮은 자리. 칠할 자리에만 쓰고, 테두리 상자를 벗어나지 않는다.
    Text,
    /// 문서 전체. `html`이나 `body`에서 페이지로 번진 배경을 칠할 자리에만 쓴다.
    Page,
}

/// 테두리와 안쪽 여백의 너비(CSS px)입니다. 위, 오른쪽, 아래, 왼쪽의 차례로 놓습니다.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuntimeBackgroundEdges {
    pub border: [f32; 4],
    pub padding: [f32; 4],
}

impl RuntimeBackgroundEdges {
    /// 테두리 상자에서 들어간 거리입니다. 단위는 기기의 픽셀입니다.
    fn insets(self, area: RuntimeBackgroundBox, scale: [f64; 2]) -> [f64; 4] {
        let Self { border, padding } = self;
        [0, 1, 2, 3].map(|side| {
            let scale = scale[(side + 1) % 2];
            let [border, padding] =
                [border[side], padding[side]].map(|width| whole(f64::from(width) * scale));
            match area {
                RuntimeBackgroundBox::Border
                | RuntimeBackgroundBox::Text
                | RuntimeBackgroundBox::Page => 0.0,
                RuntimeBackgroundBox::Padding => border,
                RuntimeBackgroundBox::Content => border + padding,
            }
        })
    }

    /// Chrome은 테두리의 안쪽 끝만 자리를 정할 때부터 픽셀에 맞춘다. 안쪽 여백이 없으면 콘텐츠 상자의 끝도
    /// 같은 자리다.
    fn is_snapped(self, area: RuntimeBackgroundBox) -> bool {
        match area {
            RuntimeBackgroundBox::Border
            | RuntimeBackgroundBox::Text
            | RuntimeBackgroundBox::Page => false,
            RuntimeBackgroundBox::Padding => true,
            RuntimeBackgroundBox::Content => self.padding == [0.0; 4],
        }
    }
}

/// 그림을 한 축에서 되풀이하는 자리입니다. 단위는 기기의 픽셀입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuntimeBackgroundTile {
    /// 첫 그림의 시작
    pub start: f64,
    /// 그림과 뒤따르는 사이를 나눈 칸의 수. 0이면 한 장을 그대로 놓는다.
    pub cells: f64,
    /// 1픽셀에 들어가는 칸의 수
    pub density: f64,
    /// 그림에서 잰 칸의 너비
    pub cell_px: f64,
    /// 그림이 차지하는 칸의 수. 나머지는 비어 있다.
    pub filled: f64,
}

/// 자리를 정한 배경 한 층입니다. 단위는 기기의 픽셀입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct RuntimeBackgroundFill {
    /// 칠할 자리의 왼쪽, 위, 오른쪽, 아래 끝. 오른쪽과 아래는 픽셀 사이에 놓이기도 한다.
    pub area: [f64; 4],
    pub tiles: [RuntimeBackgroundTile; 2],
    pub brush: RuntimeBackgroundBrush,
    /// 층을 오려 낼 글. 없으면 모두 칠한다.
    pub ink: Option<RuntimeInk>,
    /// 돌리거나 기울인 층이면, 화면의 자리를 그림의 자리로 되돌리는 변환
    pub back: Option<RuntimePixelMap>,
}

/// 한 번에 칠할 배경입니다. 단위는 기기의 픽셀입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct RuntimeBackgroundPaint {
    /// 칠할 자리와 덮인 비율
    pub rects: Vec<RuntimeMaskedRect>,
    /// 아래에 있는 것부터 놓은 층. 모두 합친 다음에 덮인 비율을 곱한다.
    pub fills: Vec<RuntimeBackgroundFill>,
}

impl RuntimeBackgroundPaint {
    /// 왼쪽 위가 `pixel`인 픽셀에서 층을 모두 합친 색입니다. 불투명도를 곱한 빨강, 초록, 파랑과 불투명도를
    /// 차례로 놓습니다.
    pub fn color_at(&self, pixel: [i32; 2]) -> [f64; 4] {
        let mut color = [0.0; 4];
        for fill in &self.fills {
            let over = fill.color_at(pixel);
            for (channel, value) in color.iter_mut().zip(over) {
                *channel = *channel * (1.0 - over[3]) + value;
            }
        }
        color
    }
}

impl RuntimeBackgroundFill {
    /// 변환한 자리에 놓은 층과, 칠할 자리의 네 끝입니다. 덮인 비율은 칠할 조각에 따로 적으므로 층의 자리는 넉넉하게 엽니다.
    pub(super) fn mapped(self, map: RuntimePixelMap) -> (Self, [f64; 4]) {
        let area = map.edges(self.area);
        let start = map.point(self.tiles.map(|tile| tile.start));
        let mut tiles = self.tiles;
        for (tile, start) in tiles.iter_mut().zip(start) {
            tile.start = start;
            tile.density /= map.scale();
            tile.cell_px *= map.scale();
        }
        let fill = Self {
            area: [
                area[0].floor(),
                area[1].floor(),
                area[2].ceil(),
                area[3].ceil(),
            ],
            tiles,
            brush: self.brush.scaled(map.scale()),
            ink: self.ink,
            back: None,
        };
        (fill, area)
    }

    /// 돌리거나 기울인 자리에 놓은 층입니다. 넓이가 0이면 없습니다.
    pub(super) fn turned(self, map: RuntimePixelMap) -> Option<Self> {
        const FAR: f64 = (1 << 24) as f64;
        let scale = map.scale();
        let back = map.turn()?.back()?;
        let grown = RuntimePixelMap::new([scale, 0.0, 0.0, scale], [0.0; 2]);
        let (fill, _) = self.mapped(grown);
        Some(Self {
            area: [-FAR, -FAR, FAR, FAR],
            back: Some(back),
            ..fill
        })
    }

    /// Chrome은 되풀이하는 그림을 정수 개의 칸으로 그려 두고 이웃한 칸을 섞어 늘어놓습니다.
    fn color_at(&self, pixel: [i32; 2]) -> [f64; 4] {
        let [left, top, right, bottom] = self.area;
        let [x, y] = pixel.map(f64::from);
        let ink = match &self.ink {
            Some(RuntimeInk::Mask(mask)) => mask.at(pixel),
            Some(RuntimeInk::Of(_)) => 0.0,
            None => 1.0,
        };
        let covered = ((x + 1.0).min(right) - x.max(left)).clamp(0.0, 1.0)
            * ((y + 1.0).min(bottom) - y.max(top)).clamp(0.0, 1.0)
            * ink;
        let mut color = [0.0; 4];
        if covered == 0.0 {
            return color;
        }
        let center = [x + 0.5, y + 0.5];
        let center = self.back.map_or(center, |back| back.point(center));
        let [across, down] = [0, 1].map(|axis| self.tiles[axis].samples(center[axis]));
        for down in down {
            for across in across {
                let inside = corner_coverage(across.covered, down.covered);
                let weight = across.weight * down.weight * inside * covered;
                if weight > 0.0 {
                    let sample = self.brush.color_at([across.at, down.at], self);
                    for (channel, value) in color.iter_mut().zip(sample) {
                        *channel += value * weight;
                    }
                }
            }
        }
        color
    }
}

impl RuntimeBackgroundTile {
    /// 픽셀에 섞을 이웃한 두 칸입니다.
    fn samples(self, center: f64) -> [Sample; 2] {
        let center = center - self.start;
        if self.cells == 0.0 {
            return [1.0, 0.0].map(|weight| Sample {
                at: center,
                weight,
                covered: 1.0,
            });
        }
        let at = center * self.density - 0.5;
        let near = at.floor();
        let share = at - near;
        [(near, 1.0 - share), (near + 1.0, share)].map(|(cell, weight)| {
            let cell = cell.rem_euclid(self.cells);
            Sample {
                // 그림이 일부만 덮은 칸은 그림의 끝에 있는 색으로 칠한다.
                at: (cell + 0.5).min(self.filled) * self.cell_px,
                weight,
                covered: (self.filled - cell).clamp(0.0, 1.0),
            }
        })
    }
}

/// 가로와 세로에서 덮인 비율로 구한, 그림이 칸을 덮은 비율입니다.
///
/// Chrome은 적게 덮인 쪽을 따르고, 두 축이 모두 반보다 적게 덮이면 모서리를 팔각형처럼 깎습니다.
pub(super) fn corner_coverage(across: f64, down: f64) -> f64 {
    let (less, more) = (across.min(down), across.max(down));
    let cut = (std::f64::consts::SQRT_2 - 1.0) * (0.5 - more).max(0.0);
    (less - cut).max(0.0)
}

/// 한 축에서 픽셀에 섞을 칸입니다.
#[derive(Clone, Copy)]
struct Sample {
    /// 그림의 시작에서 잰 자리
    at: f64,
    /// 섞을 비율
    weight: f64,
    /// 그림이 칸을 덮은 비율
    covered: f64,
}

const CELL_SLACK: f64 = 1.0 / 256.0;

/// 한 축에서 놓은 결과입니다.
struct Placed {
    /// 칠할 자리의 시작과 끝
    area: [f64; 2],
    /// 첫 그림의 시작
    start: f64,
    tile: f64,
    space: f64,
    /// 그림 한 장이 칠할 자리를 모두 덮는지 여부
    is_single: bool,
}

/// 한 축에서 기준 상자와 칠할 자리의 시작과 끝입니다. 단위는 기기의 픽셀입니다.
#[derive(Clone, Copy)]
struct Areas {
    exact_clip: [f64; 2],
    exact_origin: [f64; 2],
    /// 픽셀에 맞춘 자리
    clip: [f64; 2],
    origin: [f64; 2],
}

impl Areas {
    /// `frame`은 테두리 상자의 시작과 끝이고 `page`는 문서의 길이입니다.
    fn new(
        layer: &RuntimeBackgroundLayer,
        axis: usize,
        frame: [f64; 2],
        page: f64,
        scale: [f64; 2],
    ) -> Self {
        // 위, 오른쪽, 아래, 왼쪽의 차례에서 이 축의 앞과 뒤
        let sides = [[3, 1], [0, 2]][axis];
        let inset = |area| {
            if area == RuntimeBackgroundBox::Page {
                return [0.0, page];
            }
            let insets = layer.edges.insets(area, scale);
            let [near, far] = sides.map(|side| insets[side]);
            [frame[0] + near, frame[1] - far]
        };
        let snapped = |edges: [f64; 2]| edges.map(|edge| f64::from(snap_to_pixel(edge)));
        let (exact_clip, exact_origin) = (inset(layer.clip), inset(layer.origin));
        Self {
            exact_clip,
            exact_origin,
            clip: snapped(exact_clip),
            origin: snapped(exact_origin),
        }
    }
}

fn length(edges: [f64; 2]) -> f64 {
    (edges[1] - edges[0]).max(0.0)
}

/// Blink의 길이 단위인 1/64픽셀에 맞춰 버립니다.
fn units(px: f64) -> f64 {
    const SLACK: f64 = 1.0 / 1024.0;
    ((px * 64.0) + SLACK.copysign(px)).trunc() / 64.0
}

impl RuntimeBackgroundLayer {
    /// `clip`까지 한 색으로 채운 층입니다.
    pub fn solid(
        color: RuntimeSrgbColor,
        clip: RuntimeBackgroundBox,
        edges: RuntimeBackgroundEdges,
    ) -> Self {
        Self {
            image: RuntimeBackgroundImage::Gradient(RuntimeGradient::solid(color)),
            position: Default::default(),
            size: [None; 2],
            repeat: Default::default(),
            origin: clip,
            clip,
            edges,
        }
    }

    /// 층을 놓을 자리와 색을 구합니다. `page`는 문서의 너비와 높이(픽셀)입니다. 보이지 않으면 `None`입니다.
    pub(super) fn fill(
        &self,
        frame: CssRect,
        border: RuntimeBorder,
        page: [f64; 2],
        scale: [f64; 2],
    ) -> Option<RuntimeBackgroundFill> {
        let starts = [frame.x(), frame.y()].map(f64::from);
        let lengths = [frame.width(), frame.height()].map(f64::from);
        let areas = [0, 1].map(|axis| {
            let from = (starts[axis] * scale[axis] * 64.0).round() / 64.0;
            let to = ((starts[axis] + lengths[axis]) * scale[axis] * 64.0).round() / 64.0;
            Areas::new(self, axis, [from, to], page[axis], scale)
        });
        let mut tiles = self.tile_size([0, 1].map(|i| length(areas[i].origin)), scale);
        if tiles.iter().any(|tile| *tile <= 0.0) {
            return None;
        }
        // 백분율로 정한 자리는 크기를 바꾸기 전의 그림으로 계산한다.
        let positions = [0, 1].map(|axis| {
            let position = self.position[axis];
            let [exact, snapped] = [areas[axis].exact_origin, areas[axis].origin]
                .map(|area| units(position.resolve(length(area) - tiles[axis], scale[axis])));
            // 크기를 바꾸는 축은 픽셀에 맞춘 상자에서 자리를 잰다.
            let is_round = self.repeat[axis] == RuntimeBackgroundRepeat::Round;
            [if is_round { snapped } else { exact }, snapped]
        });
        for axis in [0, 1] {
            let other = 1 - axis;
            let room = length(areas[axis].origin);
            if self.repeat[axis] != RuntimeBackgroundRepeat::Round || room <= 0.0 {
                continue;
            }
            let rounded = units(room / (room / tiles[axis]).round().max(1.0));
            // 크기를 정하지 않은 축은 바뀐 크기에 비율을 맞춘다.
            if self.size[other].is_none() && self.repeat[other] != RuntimeBackgroundRepeat::Round {
                tiles[other] = units(tiles[other] * rounded / tiles[axis]);
            }
            tiles[axis] = rounded;
        }
        let axes = [0, 1].map(|axis| {
            let near = [border.left(), border.top()][axis];
            let is_covered = near.width_css_px() == 0.0 || near.hides_background();
            self.place(axis, &areas[axis], tiles[axis], positions[axis], is_covered)
        });
        let [Some(mut across), Some(mut down)] = axes else {
            return None;
        };
        // 한 축이라도 되풀이하면 두 축을 모두 칸으로 나눈다.
        let is_single = across.is_single && down.is_single;
        for placed in [&mut across, &mut down] {
            // 반 픽셀보다 적게 걸친 끝은 칠하지 않는다. 한 장만 놓을 때는 걸친 만큼 옅게 칠한다.
            let end = f64::from(snap_to_pixel(placed.area[1]));
            let tile_end = placed.start + placed.tile;
            placed.area[1] = if is_single { end.min(tile_end) } else { end };
        }
        if across.area[0] >= across.area[1] || down.area[0] >= down.area[1] {
            return None;
        }
        Some(RuntimeBackgroundFill {
            area: [across.area[0], down.area[0], across.area[1], down.area[1]].map(whole),
            tiles: [&across, &down].map(|placed| placed.tile_axis(is_single)),
            brush: self.image.place([across.tile, down.tile], scale[0])?,
            ink: None,
            back: None,
        })
    }

    /// 칠할 자리가 테두리 상자에서 들어간 거리입니다. 단위는 기기의 픽셀입니다.
    pub(super) fn clip_insets(&self, scale: [f64; 2]) -> [f64; 4] {
        self.edges.insets(self.clip, scale)
    }

    fn place(
        &self,
        axis: usize,
        areas: &Areas,
        tile: f64,
        [position, snapped_position]: [f64; 2],
        is_covered: bool,
    ) -> Option<Placed> {
        let Areas {
            exact_clip,
            exact_origin,
            clip,
            origin,
        } = *areas;
        let room = length(origin);
        if tile <= 0.0 || length(clip) <= 0.0 {
            return None;
        }
        let offset = exact_origin[0] - exact_clip[0] + position;
        let count = (room / tile + CELL_SLACK).floor();
        let mut repeat = self.repeat[axis];
        if repeat == RuntimeBackgroundRepeat::Space && count <= 1.0 {
            repeat = RuntimeBackgroundRepeat::NoRepeat;
        }
        let mut space = 0.0;
        let mut area = clip;
        let mut painted = length(exact_clip);
        let start = match repeat {
            // 기준 상자의 길이가 없으면 크기를 바꾸지 못하고, 정한 자리도 쓰지 않는다.
            RuntimeBackgroundRepeat::Round if room <= 0.0 => clip[0],
            RuntimeBackgroundRepeat::Repeat | RuntimeBackgroundRepeat::Round => clip[0] + offset,
            RuntimeBackgroundRepeat::Space => {
                space = units((room - count * tile) / (count - 1.0));
                let origin = match self.edges.is_snapped(self.origin) {
                    true => origin[0],
                    false => exact_origin[0],
                };
                // 테두리가 없거나 배경을 가리면 칠할 자리도 테두리의 안쪽 끝에서 시작한다.
                let is_snapped = self.edges.is_snapped(self.clip)
                    || matches!(
                        self.clip,
                        RuntimeBackgroundBox::Border | RuntimeBackgroundBox::Text
                    ) && is_covered;
                match is_snapped {
                    true => origin,
                    false => clip[0] + origin - exact_clip[0],
                }
            }
            RuntimeBackgroundRepeat::NoRepeat => {
                let (start, end) = if offset > 0.0 {
                    let start = f64::from(snap_to_pixel(exact_clip[0] + offset));
                    (start, start + tile)
                } else {
                    // 보이는 끝은 픽셀에 맞춘 자리에서 다시 잰다.
                    (clip[0] + offset, origin[0] + snapped_position + tile)
                };
                area = [start.max(clip[0]), end.min(clip[1])];
                painted = 0.0;
                start
            }
        };
        if length(area) <= 0.0 {
            return None;
        }
        // 칠할 자리의 시작을 덮는 그림에서 시작한다.
        let step = tile + space;
        let start = start + ((area[0] - start) / step + CELL_SLACK).floor() * step;
        Some(Placed {
            area,
            start,
            tile,
            space,
            is_single: start + tile + CELL_SLACK >= area[0] + painted,
        })
    }
}

impl Placed {
    fn tile_axis(&self, is_single: bool) -> RuntimeBackgroundTile {
        if is_single {
            return RuntimeBackgroundTile {
                start: self.start,
                cells: 0.0,
                density: 1.0,
                cell_px: 1.0,
                filled: 0.0,
            };
        }
        // 그림이 칠할 자리와 반 픽셀 안에서 같으면 자리에 맞춘다.
        let room = self.area[1] - self.area[0];
        let is_fitted = (self.tile - room).abs() <= 0.5;
        let step = self.tile + self.space;
        let shown = if is_fitted { room } else { step };
        let cells = (shown - CELL_SLACK).ceil().max(1.0);
        let density = cells / shown;
        RuntimeBackgroundTile {
            start: self.start,
            cells,
            density,
            cell_px: step / cells,
            filled: self.tile * cells / step,
        }
    }
}

/// CSS 좌표를 오가며 생긴 오차로 픽셀 경계에서 벗어난 길이를 바로잡습니다.
fn whole(px: f64) -> f64 {
    const SLACK: f64 = 1.0 / 1024.0;
    let whole = px.round();
    if (px - whole).abs() < SLACK {
        whole
    } else {
        px
    }
}

/// 층을 모두 담는, 픽셀에 맞춘 사각형입니다. `bounds` 밖은 뺍니다.
fn bounding_rect(fills: &[RuntimeBackgroundFill], bounds: [i32; 4]) -> [i32; 4] {
    let edge = |index: usize, pick: fn(f64, f64) -> f64| {
        let edges = fills.iter().map(|fill| fill.area[index]);
        edges.reduce(pick).unwrap_or_default()
    };
    [
        (edge(0, f64::min).floor() as i32).max(bounds[0]),
        (edge(1, f64::min).floor() as i32).max(bounds[1]),
        (edge(2, f64::max).ceil() as i32).min(bounds[2]),
        (edge(3, f64::max).ceil() as i32).min(bounds[3]),
    ]
}
