use super::super::snapshot_tests::{PNG, document_with_images, set_image_src};
use super::*;
use spinon_core::{AttributeName, DocumentChangeBatch, DocumentOperation, HostDocument, OwnerId};

const REV: IntrinsicSizeRevision = IntrinsicSizeRevision::INITIAL;
const GRID: &str = include_str!("../../../../../tests/fixtures/css/c14/grid-image-percent.html");
const OTHER: &[u8] =
    include_bytes!("../../../../../tests/fixtures/resources/c18-4-async-b-fast.png");

fn url(bytes: &[u8]) -> String {
    let encoded = bytes
        .iter()
        .map(|byte| format!("%{byte:02X}"))
        .collect::<String>();
    format!("data:image/png,{encoded}")
}
fn fixture(count: usize, src: &str) -> (HostDocument, Vec<HostNodeHandle>) {
    let (mut doc, ids) = document_with_images(count);
    let mut batch = DocumentChangeBatch::new(OwnerId::new(92).unwrap(), doc.document_revision());
    for &node in &ids {
        batch.push(DocumentOperation::SetAttribute {
            node,
            name: AttributeName::new(None, "src").unwrap(),
            value: src.into(),
        });
    }
    doc.commit(batch).unwrap();
    (doc, ids)
}

fn measured(
    cache: &mut InlinePngCache,
    doc: &HostDocument,
    ids: &[HostNodeHandle],
    expected: usize,
) -> ImageResourceSnapshot {
    let mut calls = 0;
    let snapshot = cache
        .load(&doc.snapshot(), REV, ids.iter().copied(), |src, id| {
            calls += 1;
            decode(src, id)
        })
        .unwrap();
    assert_eq!(calls, expected);
    assert_eq!(snapshot.images().len(), ids.len());
    assert_eq!(snapshot.source(), source_revision(&doc.snapshot()));
    snapshot
}

#[test]
fn one_decode_per_exact_source_across_changes() {
    let urls = GRID
        .split("src=\"")
        .skip(1)
        .map(|s| s.split('"').next().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(urls.len(), 20);
    assert!(urls.iter().all(|&url| url == urls[0]));
    let (mut doc, ids) = fixture(urls.len(), urls[0]);
    let mut cache = InlinePngCache::default();
    let before = measured(&mut cache, &doc, &ids, 1);
    let original = &before.images()[&ids[0].id()];
    assert!(before.images().values().all(|v| Arc::ptr_eq(v, original)));
    let again = measured(&mut cache, &doc, &ids, 0);
    assert!(Arc::ptr_eq(&again.images()[&ids[0].id()], original));
    set_image_src(&mut doc, ids[0], &url(OTHER));
    let changed = measured(&mut cache, &doc, &ids, 1);
    assert_ne!(changed.source(), before.source());
    assert_eq!(changed.images()[&ids[0].id()].dimensions().height(), 4);
    let obsolete = Arc::downgrade(&changed.images()[&ids[0].id()]);
    drop(changed);
    assert!(obsolete.upgrade().is_some());
    set_image_src(&mut doc, ids[0], urls[0]);
    let restored = measured(&mut cache, &doc, &ids, 0);
    assert!(obsolete.upgrade().is_none());
    assert!(restored.images().values().all(|v| Arc::ptr_eq(v, original)));
    // 같은 PNG를 다른 표기로 요청하면 픽셀 내용은 같지만 원본은 구분한다.
    set_image_src(&mut doc, ids[0], &url(PNG));
    let alias = measured(&mut cache, &doc, &ids, 1);
    let image = &alias.images()[&ids[0].id()];
    assert_eq!(image, original);
    assert!(!Arc::ptr_eq(image, original));
    let (other, other_ids) = fixture(1, urls[0]);
    let next = measured(&mut cache, &other, &other_ids, 1);
    assert!(!Arc::ptr_eq(&next.images()[&other_ids[0].id()], original));
}

#[test]
fn failures_do_not_keep_cached_or_partially_decoded_images() {
    let src = url(PNG);
    let (mut doc, ids) = fixture(2, &src);
    let mut cache = InlinePngCache::default();
    let start = measured(&mut cache, &doc, &ids, 1);
    let weak = Arc::downgrade(&start.images()[&ids[0].id()]);
    drop(start);
    set_image_src(&mut doc, ids[1], "data:image/png;base64,AAAA");
    for _ in 0..2 {
        assert_eq!(
            cache
                .snapshot(&doc.snapshot(), REV, ids.iter().copied())
                .unwrap_err(),
            ImageSnapshotError::InvalidPng(ids[1].id())
        );
        assert!(cache.images.is_empty());
        assert!(weak.upgrade().is_none());
    }
    set_image_src(&mut doc, ids[1], &src);
    let fresh = measured(&mut cache, &doc, &ids, 1);
    assert!(Arc::ptr_eq(
        &fresh.images()[&ids[0].id()],
        &fresh.images()[&ids[1].id()]
    ));
    assert_eq!(
        cache
            .snapshot(&doc.snapshot(), REV, [ids[0], ids[0]])
            .unwrap_err(),
        ImageSnapshotError::DuplicateNode(ids[0].id())
    );
    assert!(cache.images.is_empty());
    measured(&mut cache, &doc, &ids, 1);
    measured(&mut cache, &doc, &[], 0);
    assert!(cache.images.is_empty());
    let last = measured(&mut cache, &doc, &ids, 1);
    let retained = Arc::downgrade(&last.images()[&ids[0].id()]);
    drop(cache);
    assert!(retained.upgrade().is_some());
    drop(last);
    assert!(retained.upgrade().is_none());
}

#[test]
fn source_limit_bounds_retention_without_rejecting_another_valid_image() {
    let mut long = url(PNG);
    long.push('#');
    long.push_str(&"a".repeat(MAX_SRC_CODE_UNITS - long.len()));
    let (mut doc, ids) = fixture(3, &url(OTHER));
    set_image_src(&mut doc, ids[0], &long);
    let mut cache = InlinePngCache::default();
    measured(&mut cache, &doc, &ids, 2);
    let second = measured(&mut cache, &doc, &ids, 1);
    assert_eq!(cache.images.len(), 1);
    assert_eq!(
        cache.images.keys().next().unwrap().len(),
        MAX_SRC_CODE_UNITS
    );
    assert!(Arc::ptr_eq(
        &second.images()[&ids[1].id()],
        &second.images()[&ids[2].id()]
    ));
    long.push('b');
    let id = ids[0].id();
    set_image_src(&mut doc, ids[0], &long);
    assert_eq!(
        cache.snapshot(&doc.snapshot(), REV, ids).unwrap_err(),
        ImageSnapshotError::InvalidRequest(id)
    );
    assert!(cache.images.is_empty());
}

#[test]
fn sharing_cannot_bypass_per_element_snapshot_budgets() {
    let mut encoded = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut encoded, 256, 256);
        encoder.set_color(png::ColorType::Grayscale);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&vec![1; 256 * 256]).unwrap();
    }
    let source = url(&encoded);
    let (doc, ids) = fixture(257, &source);
    let mut cache = InlinePngCache::default();
    let limit = measured(&mut cache, &doc, &ids[..256], 1);
    assert_eq!(
        limit.images().values().map(|i| i.byte_len()).sum::<usize>(),
        64 * 1024 * 1024
    );
    assert_eq!(
        cache.snapshot(&doc.snapshot(), REV, ids).unwrap_err(),
        ImageSnapshotError::SnapshotImageBytesExceeded {
            maximum: 64 * 1024 * 1024
        }
    );
    assert!(cache.images.is_empty());
    let (doc, ids) = fixture(4097, &url(PNG));
    measured(&mut cache, &doc, &ids[..4096], 1);
    assert_eq!(
        cache.snapshot(&doc.snapshot(), REV, ids).unwrap_err(),
        ImageSnapshotError::TooManyImages { maximum: 4096 }
    );
    assert!(cache.images.is_empty());
}

#[test]
fn same_url_is_bound_to_one_graph_after_clear_or_failure() {
    let key = format!("spinon:///images/{}.png", "1".repeat(64));
    let (mut doc, nodes) = fixture(2, &key);
    let sources = Arc::new(OnceLock::new());
    let mut first = InlinePngCache::with_graph(Arc::clone(&sources));
    let load = |cache: &mut InlinePngCache, doc: &HostDocument| {
        cache.snapshot(&doc.snapshot(), REV, nodes.iter().copied())
    };
    assert!(matches!(
        load(&mut first, &doc),
        Err(ImageSnapshotError::UnsupportedSource(_))
    ));
    let bind = |bytes: &[u8]| GraphPngSources::from([(key.clone(), Arc::new(bytes.to_vec()))]);
    sources.set(bind(PNG)).unwrap();
    let images = load(&mut first, &doc).unwrap();
    let original = &images.images()[&nodes[0].id()];
    assert!(Arc::ptr_eq(original, &images.images()[&nodes[1].id()]));
    assert!(sources.set(bind(OTHER)).is_err());
    let mut second = InlinePngCache::with_graph(Arc::new(OnceLock::from(bind(OTHER))));
    let alternate = load(&mut second, &doc).unwrap();
    assert_ne!(alternate.images()[&nodes[0].id()], *original);
    first.clear();
    set_image_src(&mut doc, nodes[1], &format!("{key}#x"));
    assert!(load(&mut first, &doc).is_err());
    set_image_src(&mut doc, nodes[1], &key);
    assert_eq!(
        load(&mut first, &doc).unwrap().images()[&nodes[0].id()],
        *original
    );
    let mut bad = InlinePngCache::with_graph(Arc::new(OnceLock::from(bind(&[0, 1]))));
    assert!(matches!(
        load(&mut bad, &doc),
        Err(ImageSnapshotError::InvalidPng(_))
    ));
}

#[test]
fn background_pixels_share_the_inline_decode_but_pay_for_each_layer() {
    let key = format!("spinon:///images/{}.png", "a".repeat(64));
    let (doc, nodes) = fixture(1, &key);
    let sources = GraphPngSources::from([(key.clone(), Arc::new(PNG.to_vec()))]);
    let mut cache = InlinePngCache::with_graph(Arc::new(OnceLock::from(sources)));
    let inline = cache
        .snapshot(&doc.snapshot(), REV, nodes.iter().copied())
        .unwrap();
    let id = nodes[0].id();
    let request = (id, key.as_str());
    let pixels = cache
        .background_snapshot(Some(&inline), [request, request])
        .unwrap();
    assert!(Arc::ptr_eq(&pixels[&key], &inline.images()[&id]));
    let _ = cache.snapshot(&doc.snapshot(), REV, []).unwrap();
    let second = cache.background_snapshot(None, [request]).unwrap();
    assert!(Arc::ptr_eq(&pixels[&key], &second[&key]));
    assert!(matches!(
        cache.background_snapshot(Some(&inline), std::iter::repeat_n(request, 4096)),
        Err(ImageSnapshotError::TooManyImages { .. })
            | Err(ImageSnapshotError::SnapshotImageBytesExceeded { .. })
    ));
    assert!(cache.backgrounds.is_empty());
    assert!(matches!(
        cache.background_snapshot(None, [(id, "spinon:///images/missing.png")]),
        Err(ImageSnapshotError::UnsupportedSource(_))
    ));
}
