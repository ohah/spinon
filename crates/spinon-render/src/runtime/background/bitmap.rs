use std::{collections::BTreeMap, sync::Arc};

use super::{RuntimeBackgroundLayer, RuntimeGradient, RuntimePlacedGradient, units};

/// 디코드가 끝난 PNG입니다. 각 행을 빈틈없이 이은 RGBA8 원본을 공유합니다.
#[derive(Clone, Debug, PartialEq)]
pub struct RuntimeBackgroundBitmap {
    dimensions: [u32; 2],
    rgba: Arc<[u8]>,
}

impl RuntimeBackgroundBitmap {
    pub fn new(dimensions: [u32; 2], rgba: Arc<[u8]>) -> Option<Self> {
        let [width, height] = dimensions.map(|v| v as usize);
        (width > 0 && height > 0 && width.checked_mul(height)?.checked_mul(4)? == rgba.len())
            .then_some(Self { dimensions, rgba })
    }

    pub fn dimensions(&self) -> [u32; 2] {
        self.dimensions
    }
    pub fn rgba(&self) -> &[u8] {
        &self.rgba
    }

    // 투명한 픽셀의 RGB가 가장자리에 섞이지 않도록 불투명도를 먼저 곱한다.
    fn sample(
        &self,
        size: [f64; 2],
        point: [f64; 2],
        fill: &super::RuntimeBackgroundFill,
    ) -> [f64; 4] {
        let [xs, ys] = [0, 1].map(|axis| {
            let count = f64::from(self.dimensions[axis]);
            let scale = count / size[axis];
            let tile = fill.tiles[axis];
            let mut at = point[axis] * scale - 0.5;
            // 한 장의 일부를 그릴 때는 잘린 원본의 경계 안에서만 보간한다.
            // 한 픽셀보다 좁게 남은 축은 그 조각의 중심을 쓴다.
            if tile.cells == 0. {
                let near = ((fill.area[axis] - tile.start) * scale).max(0.);
                let far = ((fill.area[axis + 2] - tile.start) * scale).min(count) - 1.;
                let mid = (near + far) / 2.;
                at = at.clamp(near.min(mid), far.max(mid));
            }
            let at = at.clamp(0., count - 1.);
            let next = (at.floor() + 1.).min(count - 1.) as usize;
            [(at.floor() as usize, 1. - at.fract()), (next, at.fract())]
        });
        let mut color = [0.; 4];
        for (y, wy) in ys {
            for (x, wx) in xs {
                let i = (y * self.dimensions[0] as usize + x) * 4;
                let weight = wx * wy * f64::from(self.rgba[i + 3]) / 255.;
                for (channel, byte) in color[..3].iter_mut().zip(&self.rgba[i..i + 3]) {
                    *channel += weight * f64::from(*byte) / 255.;
                }
                color[3] += weight;
            }
        }
        color
    }
}

/// 계산값을 옮길 때는 그래프 주소만 두고, 문서의 검증된 픽셀을 연결한 뒤 배치합니다.
#[derive(Clone, Debug, PartialEq)]
pub enum RuntimeBackgroundImage {
    Gradient(RuntimeGradient),
    GraphPng {
        url: String,
        cover: Option<bool>,
    },
    Bitmap {
        image: RuntimeBackgroundBitmap,
        cover: Option<bool>,
    },
}

/// 실제 그릴 크기를 확정한 배경 한 층입니다.
#[derive(Clone, Debug, PartialEq)]
pub enum RuntimeBackgroundBrush {
    Gradient(RuntimePlacedGradient),
    Bitmap {
        image: RuntimeBackgroundBitmap,
        size: [f64; 2],
    },
}

impl RuntimeBackgroundBrush {
    pub(super) fn scaled(self, by: f64) -> Self {
        match self {
            Self::Gradient(value) => Self::Gradient(value.scaled(by)),
            Self::Bitmap { image, size } => Self::Bitmap {
                image,
                size: size.map(|v| v * by),
            },
        }
    }

    pub(super) fn color_at(
        &self,
        point: [f64; 2],
        fill: &super::RuntimeBackgroundFill,
    ) -> [f64; 4] {
        match self {
            Self::Gradient(value) => value.color_at(point),
            Self::Bitmap { image, size } => image.sample(*size, point, fill),
        }
    }
}

impl RuntimeBackgroundLayer {
    /// 주소가 없는 경우 이전 문서의 픽셀로 대신하지 않습니다.
    pub fn bind_bitmap(
        &mut self,
        images: &BTreeMap<String, RuntimeBackgroundBitmap>,
    ) -> Result<(), String> {
        if let RuntimeBackgroundImage::GraphPng { url, cover } = &self.image {
            let image = images
                .get(url)
                .ok_or_else(|| "배경의 PNG가 그래프에 없습니다".to_owned())?;
            self.image = RuntimeBackgroundImage::Bitmap {
                image: image.clone(),
                cover: *cover,
            };
        }
        Ok(())
    }

    pub(super) fn tile_size(&self, room: [f64; 2], scale: [f64; 2]) -> [f64; 2] {
        let mut tiles =
            [0, 1].map(|i| self.size[i].map_or(room[i], |s| units(s.resolve(room[i], scale[i]))));
        if let RuntimeBackgroundImage::Bitmap { image, cover } = &self.image {
            let natural = [0, 1].map(|i| f64::from(image.dimensions[i]) * scale[i]);
            let [x, y] = [0, 1].map(|i| tiles[i] / natural[i]);
            let factor = match (cover, self.size) {
                (Some(true), _) => x.max(y),
                (Some(false), _) => x.min(y),
                (_, [None, None]) => 1.,
                (_, [Some(_), None]) => x,
                (_, [None, Some(_)]) => y,
                (_, [Some(_), Some(_)]) => return tiles,
            };
            tiles = natural.map(|v| units(v * factor));
        }
        tiles
    }
}

impl RuntimeBackgroundImage {
    pub(super) fn place(&self, size: [f64; 2], scale: f64) -> Option<RuntimeBackgroundBrush> {
        match self {
            Self::Gradient(gradient) => Some(RuntimeBackgroundBrush::Gradient(
                gradient.place(size, scale),
            )),
            Self::Bitmap { image, .. } => Some(RuntimeBackgroundBrush::Bitmap {
                image: image.clone(),
                size,
            }),
            Self::GraphPng { .. } => None,
        }
    }
}
