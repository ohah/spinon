#![cfg(target_os = "macos")]

use spinon_core::{
    EnvironmentRevision, HostDocument, IntrinsicSizeRevision, NodeId, StyleRevision,
};
use spinon_render::{
    CssRect, CssSize, OpaqueCssSrgb, RuntimeImageObjectPosition, RuntimeImageObjectStyle,
    RuntimeImageResourceKey, RuntimePaint, RuntimeRenderBox, RuntimeRenderImage, RuntimeRenderKey,
    RuntimeRenderSnapshot,
};
use spinon_render_wgpu::readback_runtime_scene_samples;
use std::sync::Arc;

type Tile = [[u8; 4]; 4];

const BACKGROUNDS: [[u8; 3]; 2] = [[248, 248, 248], [11, 43, 79]];
const TILE: Tile = [
    [0, 0, 0, 0],
    [255, 185, 56, 128],
    [33, 205, 176, 255],
    [243, 95, 108, 255],
];

fn render(tiles: &[Tile], size: u32, mode: &str) -> Vec<Vec<[u8; 4]>> {
    let document = HostDocument::new().unwrap().snapshot();
    let source = RuntimeImageResourceKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        IntrinsicSizeRevision::INITIAL,
    );
    let key = RuntimeRenderKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    )
    .with_intrinsic_size_revision(IntrinsicSizeRevision::INITIAL);
    let style = RuntimeImageObjectStyle::with_position(
        "fill",
        RuntimeImageObjectPosition::new(50., 50.).unwrap(),
        mode,
    )
    .unwrap();
    let mut boxes = Vec::new();
    let mut images = Vec::new();
    let mut samples = Vec::new();
    for tile in tiles {
        for [r, g, b] in BACKGROUNDS {
            let index = boxes.len() as u32;
            let node = NodeId::new(u64::from(index) + 1).unwrap();
            let left = index * size;
            boxes.push(RuntimeRenderBox::new(
                node,
                CssRect::new(left as f32, 0., size as f32, size as f32).unwrap(),
                RuntimePaint::Opaque(OpaqueCssSrgb::new(r, g, b)),
                index,
            ));
            images.push(
                RuntimeRenderImage::new_with_object_style(
                    node,
                    source,
                    2,
                    2,
                    Arc::from(tile.as_flattened()),
                    style,
                    StyleRevision::INITIAL,
                )
                .unwrap(),
            );
            for y in 0..size {
                for x in 0..size {
                    samples.push((left + x, y));
                }
            }
        }
    }
    let width = size * boxes.len() as u32;
    let scene =
        RuntimeRenderSnapshot::new(key, CssSize::new(width as f32, size as f32).unwrap(), boxes)
            .unwrap()
            .with_images(images)
            .unwrap();
    let pixels = readback_runtime_scene_samples(&scene, width, size, &samples).unwrap();
    assert_eq!(pixels.len(), samples.len());
    pixels
        .chunks_exact((size * size) as usize)
        .map(<[_]>::to_vec)
        .collect()
}

// 불투명 배경 위에서 각 원본 픽셀을 먼저 합성한 뒤, 결과를 보간해도 같은 값이어야 한다.
fn expected(tile: Tile, background: [u8; 3], u: f64, v: f64) -> [u8; 4] {
    let weights = [(1. - u) * (1. - v), u * (1. - v), (1. - u) * v, u * v];
    let mut result = [255; 4];
    for i in 0..3 {
        let channel: f64 = tile
            .iter()
            .zip(weights)
            .map(|(pixel, weight)| {
                let alpha = f64::from(pixel[3]) / 255.;
                weight * (alpha * f64::from(pixel[i]) + (1. - alpha) * f64::from(background[i]))
            })
            .sum();
        result[i] = channel.round() as u8;
    }
    result
}

#[test]
fn auto_interpolates_translucent_texels_over_light_and_dark_backgrounds() {
    let mut hidden = TILE;
    hidden[0] = [255, 0, 255, 0];
    let tiles = [
        TILE,
        hidden,
        [[255, 255, 255, 0]; 4],
        [
            [0, 127, 255, 255],
            [64, 0, 32, 255],
            [100, 255, 0, 255],
            [255, 0, 100, 255],
        ],
        [
            [255, 10, 25, 1],
            [10, 127, 255, 254],
            [254, 0, 12, 40],
            [0, 190, 234, 217],
        ],
        [[239, 81, 220, 1]; 4],
    ];
    for size in [1, 2, 17] {
        let actual = render(&tiles, size, "auto");
        for (case, pixels) in actual.iter().enumerate() {
            for (index, got) in pixels.iter().enumerate() {
                let coord =
                    |n: u32| ((2. * f64::from(n) + 1.) / f64::from(size) - 0.5).clamp(0., 1.);
                let pick = expected(
                    tiles[case / 2],
                    BACKGROUNDS[case % 2],
                    coord(index as u32 % size),
                    coord(index as u32 / size),
                );
                assert_eq!(got[3], 255);
                assert!(
                    got.iter().zip(pick).all(|(&a, b)| a.abs_diff(b) <= 2),
                    "배율 검사 {size}×{size}, 사례 {case}, 위치 {index}, 결과 {got:?}, 예상 {pick:?}"
                );
            }
        }
        assert_eq!(actual[0], actual[2]);
        assert_eq!(actual[1], actual[3]);
    }
}

#[test]
fn nearest_keeps_each_source_pixel_separate() {
    for mode in ["pixelated", "crisp-edges"] {
        for (pixels, bg) in render(&[TILE], 8, mode).iter().zip(BACKGROUNDS) {
            for (index, got) in pixels.iter().enumerate() {
                let pick = expected(TILE, bg, f64::from(index % 8 >= 4), f64::from(index >= 32));
                assert!(
                    got.iter().zip(pick).all(|(&a, b)| a.abs_diff(b) <= 2),
                    "{mode} 위치 {index}, 결과 {got:?}, 예상 {pick:?}"
                );
            }
        }
    }
}
