#![cfg(target_os = "macos")]

use spinon_core::{
    EnvironmentRevision, HostDocument, IntrinsicSizeRevision, NodeId, StyleRevision,
};
use spinon_render::{
    CssAxisClip, CssClip, CssRect, CssSize, OpaqueCssSrgb, RuntimeImageObjectPosition,
    RuntimeImageObjectStyle, RuntimeImageResourceKey, RuntimePaint, RuntimeRenderBox,
    RuntimeRenderImage, RuntimeRenderKey, RuntimeRenderSnapshot,
};
use spinon_render_wgpu::readback_runtime_scene_samples;
use std::sync::Arc;

const PALETTE: [[u8; 4]; 4] = [
    [37, 44, 81, 255],
    [255, 185, 56, 255],
    [33, 205, 176, 255],
    [243, 95, 108, 255],
];

struct Case {
    size: [u32; 2],
    offset: [f32; 2],
    clip: Option<[u32; 4]>,
}

fn render(cases: &[Case], mode: &str) -> Vec<Vec<[u8; 4]>> {
    let doc = HostDocument::new().unwrap().snapshot();
    let source = RuntimeImageResourceKey::new(
        doc.generation(),
        doc.document_revision(),
        doc.render_tree_revision(),
        IntrinsicSizeRevision::INITIAL,
    );
    let key = RuntimeRenderKey::new(
        doc.generation(),
        doc.document_revision(),
        doc.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    )
    .with_intrinsic_size_revision(IntrinsicSizeRevision::INITIAL);
    let style = RuntimeImageObjectStyle::with_position(
        "cover",
        RuntimeImageObjectPosition::new(50., 50.).unwrap(),
        mode,
    )
    .unwrap();
    let rgba: Arc<[u8]> = (0..64).flat_map(|i| PALETTE[(i % 8 + i / 8) % 4]).collect();
    let mut boxes = Vec::new();
    let mut images = Vec::new();
    let mut samples = Vec::new();
    let mut counts = Vec::new();
    for (index, case) in cases.iter().enumerate() {
        let node = NodeId::new(index as u64 + 1).unwrap();
        let left = index as u32 * 80;
        let [w, h] = case.size;
        let frame = CssRect::new(left as f32, 0., w as f32, h as f32).unwrap();
        let [x0, y0, x1, y1] = case.clip.unwrap_or([0, 0, w, h]);
        let clip = CssClip::unconstrained()
            .with_x(CssAxisClip::new((left + x0) as f32, (left + x1) as f32).unwrap())
            .with_y(CssAxisClip::new(y0 as f32, y1 as f32).unwrap());
        let paint = RuntimePaint::Opaque(OpaqueCssSrgb::new(248, 248, 248));
        boxes.push(RuntimeRenderBox::new(node, frame, paint, index as u32).with_clip(clip));
        images.push(
            RuntimeRenderImage::new_with_object_style(
                node,
                source,
                8,
                8,
                rgba.clone(),
                style,
                StyleRevision::INITIAL,
            )
            .unwrap()
            .with_resolved_object_position(frame, |_| Some(case.offset))
            .unwrap(),
        );
        for y in y0..y1 {
            for x in x0..x1 {
                samples.push((left + x, y));
            }
        }
        counts.push(((x1 - x0) * (y1 - y0)) as usize);
    }
    let width = cases.len() as u32 * 80;
    let scene = RuntimeRenderSnapshot::new(key, CssSize::new(width as f32, 80.).unwrap(), boxes)
        .unwrap()
        .with_images(images)
        .unwrap();
    let pixels = readback_runtime_scene_samples(&scene, width, 80, &samples).unwrap();
    assert_eq!(pixels.len(), samples.len());
    let mut iter = pixels.into_iter();
    counts
        .into_iter()
        .map(|len| iter.by_ref().take(len).collect())
        .collect()
}

fn color(x: f64, y: f64) -> [u8; 4] {
    let x = (x / 10. - 0.5).clamp(0., 7.);
    let y = (y / 10. - 0.5).clamp(0., 7.);
    let p = x.floor() as usize + y.floor() as usize;
    let (a, b) = (x.fract(), y.fract());
    std::array::from_fn(|i| {
        let at = |n: usize| f64::from(PALETTE[(p + n) % 4][i]);
        ((1. - a) * (1. - b) * at(0) + (a + b - 2. * a * b) * at(1) + a * b * at(2)).round() as u8
    })
}

fn close(pixel: [u8; 4], expected: [u8; 4], x: usize, y: usize) {
    assert!(
        pixel.iter().zip(expected).all(|(a, b)| a.abs_diff(b) <= 2),
        "위치 ({x},{y}) 측정 {pixel:?}, 예상 {expected:?}"
    );
}

#[test]
fn auto_limits_both_axes_per_object_before_ancestor_clip() {
    let cases = [
        Case {
            size: [80, 56],
            offset: [-8., -32.],
            clip: None,
        },
        Case {
            size: [80, 56],
            offset: [8., 8.],
            clip: None,
        },
        Case {
            size: [80, 56],
            offset: [-8., -32.],
            clip: Some([9, 11, 59, 43]),
        },
        Case {
            size: [80, 80],
            offset: [0., 0.],
            clip: Some([8, 12, 76, 64]),
        },
    ];
    let images = render(&cases, "auto");
    for y in 0..56 {
        for x in 0..80 {
            let u = x as f64 + 0.5;
            let v = y as f64 + 0.5;
            let bg = [248, 248, 248, 255];
            let first = if x < 72 && y < 48 {
                color((u + 8.).max(13.), (v + 32.).max(37.))
            } else {
                bg
            };
            let second = if x >= 8 && y >= 8 {
                color((u - 8.).min(67.), (v - 8.).min(43.))
            } else {
                bg
            };
            close(images[0][80 * y + x], first, x, y);
            close(images[1][80 * y + x], second, x, y);
        }
    }
    for (index, pixel) in images[2].iter().enumerate() {
        let (x, y) = (index % 50 + 9, index / 50 + 11);
        close(*pixel, images[0][80 * y + x], x, y);
    }
    for (index, pixel) in images[3].iter().enumerate() {
        let (x, y) = (index % 68 + 8, index / 68 + 12);
        close(*pixel, color(x as f64 + 0.5, y as f64 + 0.5), x, y);
    }
}

#[test]
fn sub_texel_crop_uses_the_far_edge_on_either_axis() {
    let cases = [
        Case {
            size: [80, 4],
            offset: [0., -19.],
            clip: None,
        },
        Case {
            size: [4, 80],
            offset: [-19., 0.],
            clip: None,
        },
        Case {
            size: [80, 4],
            offset: [0., 0.],
            clip: None,
        },
        Case {
            size: [80, 10],
            offset: [0., -19.],
            clip: None,
        },
    ];
    let images = render(&cases, "auto");
    for x in 0..80 {
        let at = x as f64 + 0.5;
        for y in 0..4 {
            close(images[0][80 * y + x], color(at, 18.), x, y);
            close(images[1][4 * x + y], color(18., at), y, x);
            close(images[2][80 * y + x], color(at, 5.), x, y);
        }
        for y in 0..10 {
            close(images[3][80 * y + x], color(at, 24.), x, y);
        }
    }
}

#[test]
fn nearest_crop_keeps_the_unadjusted_source() {
    let cases = [Case {
        size: [80, 56],
        offset: [-8., -32.],
        clip: None,
    }];
    for mode in ["pixelated", "crisp-edges"] {
        let images = render(&cases, mode);
        for y in 0..48 {
            for x in 0..72 {
                assert_eq!(
                    images[0][80 * y + x],
                    PALETTE[((x + 8) / 10 + (y + 32) / 10) % 4]
                );
            }
        }
    }
}
