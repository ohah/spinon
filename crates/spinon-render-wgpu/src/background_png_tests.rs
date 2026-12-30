use super::*;
use spinon_render::{RuntimeBackgroundBitmap, RuntimeBackgroundImage};

#[test]
fn background_png_sampling_matches_cpu() {
    let document = HostDocument::new().unwrap().snapshot();
    let key = RuntimeRenderKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let image = RuntimeBackgroundBitmap::new(
        [2, 2],
        vec![
            255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 0, 128,
        ]
        .into(),
    )
    .unwrap();
    let samples = all_pixels([8, 6]);
    for name in [
        "offset", "repeat", "scaled", "cover", "center", "bottom", "contain", "layers", "twice",
    ] {
        let cover = match name {
            "cover" | "center" | "bottom" => Some(true),
            "contain" => Some(false),
            _ => None,
        };
        let tile = RuntimeBackgroundLayer {
            image: RuntimeBackgroundImage::Bitmap {
                image: image.clone(),
                cover,
            },
            position: if name == "offset" {
                [length(0., 1.); 2]
            } else if name == "center" || name == "bottom" {
                [
                    length(0., 0.),
                    length(if name == "center" { 0.5 } else { 1. }, 0.),
                ]
            } else {
                Default::default()
            },
            size: if name == "scaled" {
                [Some(length(0., 4.)), None]
            } else {
                [None; 2]
            },
            repeat: if name == "repeat" {
                Default::default()
            } else {
                [RuntimeBackgroundRepeat::NoRepeat; 2]
            },
            origin: RuntimeBackgroundBox::Padding,
            clip: RuntimeBackgroundBox::Border,
            edges: Default::default(),
        };
        let mut layers = vec![tile.clone()];
        if name == "layers" {
            let blue = (Some([0., 0., 1., 1.]), None);
            layers.push(layer(gradient(
                RuntimeGradientShape::Linear(RuntimeGradientDirection::Degrees(90.)),
                &[blue, blue],
                false,
            )));
        }
        if name == "twice" {
            layers.push(RuntimeBackgroundLayer {
                position: [length(0., 2.); 2],
                ..tile
            });
        }
        let item = RuntimeRenderBox::new(
            NodeId::new(1).unwrap(),
            CssRect::new(0., 0., 8., 6.).unwrap(),
            RuntimePaint::Color(color([1.; 4])),
            0,
        )
        .with_backgrounds(0..layers.len() as u32);
        let scene = RuntimeRenderSnapshot::new(key, CssSize::new(8., 6.).unwrap(), vec![item])
            .unwrap()
            .with_backgrounds(layers)
            .unwrap();
        let mut cpu = vec![[255_u8; 3]; 48];
        for paint in scene.background_paints(&scene.boxes()[0], [0, 0, 8, 6], [1.; 2]) {
            for rect in &paint.rects {
                let [left, top, right, bottom] = rect.edges;
                for y in top..bottom {
                    for x in left..right {
                        let pixel = &mut cpu[(y * 8 + x) as usize];
                        let over = paint.color_at([x, y]);
                        for (dest, src) in pixel.iter_mut().zip(over) {
                            *dest = (f64::from(*dest) * (1. - over[3]) + 255. * src).round() as u8;
                        }
                    }
                }
            }
        }
        let gpu = readback_runtime_scene_samples(&scene, 8, 6, &samples).unwrap();
        println!("gpu-{name} {gpu:?}");
        println!("cpu-{name} {cpu:?}");
        for ((at, read), want) in samples.iter().zip(&gpu).zip(&cpu) {
            assert!(
                read.iter().zip(want).all(|(a, b)| a.abs_diff(*b) <= 1),
                "{name} {at:?} {read:?} {want:?}"
            );
        }
        let red = if name == "offset" { 9 } else { 0 };
        match name {
            "cover" => assert_eq!(cpu[40], [128, 0, 128]),
            "center" => assert_eq!(cpu[0], [191, 0, 64]),
            "bottom" => assert_eq!(cpu[0], [128, 0, 128]),
            _ => assert_eq!(cpu[red], [255, 0, 0], "{name}"),
        }
    }
}
