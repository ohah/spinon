use super::ImageCacheKey;
use spinon_core::{HostDocument, IntrinsicSizeRevision, NodeId};
use spinon_render::{
    RuntimeImageObjectStyle, RuntimeImageResourceKey, RuntimeImageSampling, RuntimeRenderImage,
};
use std::sync::Arc;

#[test]
fn texture_identity_includes_source_node_content_and_dimensions() {
    let document = HostDocument::new().unwrap().snapshot();
    let source = RuntimeImageResourceKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        IntrinsicSizeRevision::INITIAL,
    );
    let pixels: Arc<[u8]> = Arc::from([1_u8, 2, 3, 255]);
    let image =
        RuntimeRenderImage::new(NodeId::new(1).unwrap(), source, 1, 1, pixels.clone()).unwrap();
    let base = ImageCacheKey::new(&image);
    let changed_pixels =
        RuntimeRenderImage::new(image.node_id(), source, 1, 1, Arc::from([3_u8, 2, 1, 255]))
            .unwrap();
    assert_ne!(base, ImageCacheKey::new(&changed_pixels));
    let changed_dimensions = RuntimeRenderImage::new(
        image.node_id(),
        source,
        2,
        1,
        Arc::from([1_u8, 2, 3, 255, 4, 5, 6, 255]),
    )
    .unwrap();
    assert_ne!(base, ImageCacheKey::new(&changed_dimensions));
    let rotated = RuntimeRenderImage::new(
        image.node_id(),
        source,
        1,
        2,
        Arc::from(changed_dimensions.rgba8()),
    )
    .unwrap();
    assert!(
        ImageCacheKey::new(&rotated).texture() != ImageCacheKey::new(&changed_dimensions).texture()
    );
    let other_source = RuntimeImageResourceKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        IntrinsicSizeRevision::INITIAL.checked_next().unwrap(),
    );
    let changed_source =
        RuntimeRenderImage::new(image.node_id(), other_source, 1, 1, pixels.clone()).unwrap();
    assert_ne!(base, ImageCacheKey::new(&changed_source));
    assert!(base.texture() == ImageCacheKey::new(&changed_source).texture());
    let other_generation = HostDocument::new().unwrap().snapshot().generation();
    let changed_generation = RuntimeRenderImage::new(
        image.node_id(),
        RuntimeImageResourceKey::new(
            other_generation,
            document.document_revision(),
            document.render_tree_revision(),
            IntrinsicSizeRevision::INITIAL,
        ),
        1,
        1,
        pixels.clone(),
    )
    .unwrap();
    assert_ne!(base, ImageCacheKey::new(&changed_generation));
    assert_eq!(
        base.source.document_revision(),
        document.document_revision()
    );
    let linear = RuntimeRenderImage::new_with_object_style(
        image.node_id(),
        source,
        1,
        1,
        pixels.clone(),
        RuntimeImageObjectStyle::parse("fill", "50% 50%", "auto").unwrap(),
        spinon_core::StyleRevision::INITIAL,
    )
    .unwrap();
    assert_eq!(linear.sampling(), RuntimeImageSampling::LinearEncoded);
    let filtered = ImageCacheKey::new(&linear);
    assert_ne!(base, filtered);
    // 같은 노드와 디코드 버퍼라도 자동 보간용 텍스처를 그대로 쓸 수 없다.
    for mode in ["pixelated", "crisp-edges"] {
        let style = RuntimeImageObjectStyle::with_position(
            "fill",
            spinon_render::RuntimeImageObjectPosition::new(50., 50.).unwrap(),
            mode,
        )
        .unwrap();
        let sharp = RuntimeRenderImage::new_with_object_style(
            image.node_id(),
            source,
            1,
            1,
            pixels.clone(),
            style,
            spinon_core::StyleRevision::INITIAL,
        )
        .unwrap();
        let key = ImageCacheKey::new(&sharp);
        assert_eq!(base, key);
        assert_ne!(filtered, key);
    }
}

#[cfg(target_os = "macos")]
#[test]
fn repeated_images_share_upload_but_keep_commands_and_resource_lifetimes() {
    use super::RuntimeImageRenderer;
    use spinon_core::{
        DocumentChangeBatch, DocumentOperation, EnvironmentRevision, OwnerId, StyleRevision,
    };
    use spinon_render::{
        CssRect, CssSize, RuntimePaint, RuntimeRenderBox, RuntimeRenderKey, RuntimeRenderSnapshot,
    };

    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::METAL,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let renderer = || RuntimeImageRenderer::new(&device, wgpu::TextureFormat::Rgba8Unorm).unwrap();
    let mut doc = HostDocument::new().unwrap();
    let mut first = renderer();
    let make = |doc: &HostDocument, variant: bool| {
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
        );
        let mut boxes = vec![];
        let mut images = vec![];
        for j in 0..18 {
            let node = NodeId::new(j + 1).unwrap();
            let x = j as f32 + doc.document_revision().get() as f32;
            boxes.push(RuntimeRenderBox::new(
                node,
                CssRect::new(x, 0., 1., 1.).unwrap(),
                RuntimePaint::None,
                j as u32,
            ));
            let pixels = Arc::from([4u8, 5, if variant && j == 1 { 7 } else { 6 }, 255]);
            let image = if variant && j == 2 {
                RuntimeRenderImage::new_with_object_style(
                    node,
                    source,
                    1,
                    1,
                    pixels,
                    RuntimeImageObjectStyle::parse("fill", "50% 50%", "auto").unwrap(),
                    StyleRevision::INITIAL,
                )
            } else {
                RuntimeRenderImage::new(node, source, 1, 1, pixels)
            };
            images.push(image.unwrap());
        }
        RuntimeRenderSnapshot::new(key, CssSize::new(20., 2.).unwrap(), boxes)
            .unwrap()
            .with_images(images)
            .unwrap()
    };
    let prepare = |r: &mut RuntimeImageRenderer, doc: &HostDocument, variant| {
        let scene = make(doc, variant);
        let prepared = r.prepare(&device, &queue, Some(&scene), 20, 2).unwrap();
        assert_eq!(prepared.keys.len(), 18);
        assert_eq!(r.cache.len(), 18);
        let mut textures = vec![];
        for (i, key) in prepared.keys.iter().enumerate() {
            assert_eq!(key.node_id, i as u64 + 1);
            assert_eq!(key.source.document_revision(), doc.document_revision());
            assert!(!prepared.range(i).unwrap().is_empty());
            let texture = r.cache[key]._texture.clone();
            if !textures.contains(&texture) {
                textures.push(texture);
            }
        }
        eprintln!("repeated: 18 images, {} textures", textures.len());
        textures
    };
    let before = prepare(&mut first, &doc, false);
    assert_eq!(before.len(), 1);
    let mut batch = DocumentChangeBatch::new(OwnerId::new(1).unwrap(), doc.document_revision());
    batch.push(DocumentOperation::CreateElement {
        node: doc.reserve_node_handle().unwrap(),
        namespace: "http://www.w3.org/1999/xhtml".into(),
        local_name: "div".into(),
    });
    doc.commit(batch).unwrap();
    assert_eq!(doc.document_revision().get(), 1);
    assert_eq!(prepare(&mut first, &doc, false), before);
    assert!(
        first
            .prepare(&device, &queue, Some(&make(&doc, true)), 0, 2)
            .is_err()
    );
    assert_eq!(prepare(&mut first, &doc, false), before);
    let changed = prepare(&mut first, &doc, true);
    assert_eq!(changed.len(), 3);
    assert_eq!(changed[0], before[0]);
    assert_eq!(prepare(&mut first, &doc, false), before);
    assert_ne!(prepare(&mut renderer(), &doc, false), before);
    first.prepare(&device, &queue, None, 20, 2).unwrap();
    assert!(first.cache.is_empty());
    let after = prepare(&mut first, &doc, false);
    assert_ne!(after, before);
    assert_ne!(
        prepare(&mut first, &HostDocument::new().unwrap(), false),
        after
    );
}
