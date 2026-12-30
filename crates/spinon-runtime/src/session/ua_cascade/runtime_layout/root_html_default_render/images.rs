use std::collections::{BTreeMap, BTreeSet};

use spinon_core::{
    HostDocumentSnapshot, HostNodeHandle, HostNodeKind, HostParent, IntrinsicSizeRevision, NodeId,
};
use spinon_image::{ImageResourceSnapshot, ImageSnapshotError};
use spinon_render::{
    CssRect, RuntimeImageObjectPosition, RuntimeImageObjectStyle, RuntimeImageResourceKey,
    RuntimeRenderImage, RuntimeRenderSnapshot,
};
use spinon_style::{ComputedElementStyle, ComputedObjectPosition};
use spinon_style_to_layout::StyleLayoutOutput;

use super::{RuntimeLayoutFailure, layout_failure, property, unsupported_style};

struct ImageStyle {
    object: RuntimeImageObjectStyle,
    pending_position: Option<ComputedObjectPosition>,
}

pub(super) struct InlineImages {
    pub(super) resources: ImageResourceSnapshot,
    objects: BTreeMap<NodeId, Option<ImageStyle>>,
}

impl InlineImages {
    pub(super) fn prepare(
        snapshot: &HostDocumentSnapshot,
        handles: &BTreeMap<NodeId, HostNodeHandle>,
        visible: &BTreeSet<NodeId>,
        styles: &BTreeMap<NodeId, &ComputedElementStyle>,
        cache: &mut spinon_image::InlinePngCache,
    ) -> Result<Option<Self>, RuntimeLayoutFailure> {
        let mut objects = BTreeMap::new();
        for &id in visible {
            let handle = handles[&id];
            let Some(HostNodeKind::Element(element)) =
                snapshot.node(handle).map(|node| node.kind())
            else {
                continue;
            };
            if element.local_name() != "img" {
                continue;
            }
            let style = styles[&id];
            let parent_display = match snapshot.parent(handle) {
                Some(HostParent::Node(parent)) => property(styles[&parent.id()], "display")?,
                _ => "",
            };
            if property(style, "display")? != "block"
                || !matches!(parent_display, "block" | "flex" | "grid")
                    && !(parent_display == "inline" && style.is_atomic_inline)
                || snapshot
                    .children(handle)
                    .is_some_and(|mut c| c.next().is_some())
                || element.attributes().keys().any(|name| {
                    name.namespace().is_none()
                        && matches!(
                            name.local_name(),
                            "srcset"
                                | "sizes"
                                | "loading"
                                // 스타일 대신 자리와 여백을 정하던 오래된 속성이다.
                                | "align"
                                | "border"
                                | "hspace"
                                | "vspace"
                        )
                })
            {
                return Err(layout_failure(
                    "unsupported_root_html_image",
                    Some(id.get()),
                    None,
                ));
            }
            let position = style
                .object_position
                .as_ref()
                .ok_or_else(|| unsupported_style(id, "object-position", "계산값 누락"))?;
            // 백분율만 있으면 기존 렌더 경로에서 처리한다. 길이와 혼합식은
            // 콘텐츠 크기를 알게 될 때까지 원점 기준 이동량 계산을 미룬다.
            let percentages = position.percentages();
            let [x, y] = percentages.unwrap_or([0., 0.]);
            let origin = RuntimeImageObjectPosition::new(x, y)
                .map_err(|message| unsupported_style(id, "object-position", &message))?;
            let object = RuntimeImageObjectStyle::with_position(
                property(style, "object-fit")?,
                origin,
                property(style, "image-rendering")?,
            )
            .map_err(|message| unsupported_style(id, "img", &message))?;
            let paint = match property(style, "visibility")? {
                "visible" => Some(ImageStyle {
                    object,
                    pending_position: percentages.is_none().then(|| position.clone()),
                }),
                "hidden" => None,
                other => return Err(unsupported_style(id, "visibility", other)),
            };
            objects.insert(id, paint);
        }
        // 데이터 URL은 문서에 속합니다. 같은 문서 안에서 별도 로딩 완료가 없습니다.
        let resources = cache
            .snapshot(
                snapshot,
                IntrinsicSizeRevision::INITIAL,
                objects.keys().map(|id| handles[id]),
            )
            .map_err(|error| {
                let (code, node) = match error {
                    ImageSnapshotError::InvalidRequest(id) => {
                        ("invalid_root_html_image_request", Some(id.get()))
                    }
                    ImageSnapshotError::UnsupportedSource(id) => {
                        ("unsupported_root_html_image_source", Some(id.get()))
                    }
                    ImageSnapshotError::InvalidPng(id) => ("invalid_root_html_png", Some(id.get())),
                    _ => ("root_html_image_snapshot_failed", None),
                };
                layout_failure(code, node, Some(error.to_string()))
            })?;
        Ok((!objects.is_empty()).then_some(Self { resources, objects }))
    }

    pub(super) fn attach(
        &self,
        snapshot: &HostDocumentSnapshot,
        output: &StyleLayoutOutput,
        scene: RuntimeRenderSnapshot,
    ) -> Result<RuntimeRenderSnapshot, RuntimeLayoutFailure> {
        let revision = output.layout.revision;
        if self.resources.source() != revision.source()
            || self.resources.revision() != revision.intrinsic_size()
            || scene.key().intrinsic_size_revision() != self.resources.revision()
        {
            return Err(layout_failure(
                "root_html_image_revision_mismatch",
                None,
                None,
            ));
        }
        let source = RuntimeImageResourceKey::new(
            snapshot.generation(),
            snapshot.document_revision(),
            snapshot.render_tree_revision(),
            self.resources.revision(),
        );
        let mut images = Vec::new();
        for (&node, decoded) in self.resources.images() {
            let failure =
                || layout_failure("root_html_image_frame_missing", Some(node.get()), None);
            let frame = output.layout.frames.get(&node).ok_or_else(failure)?;
            let edges = output
                .layout
                .used_box_edges
                .get(&node)
                .ok_or_else(failure)?;
            // 크기가 0인 상자는 줄 배치에는 참여하지만 그리기 목록에는 없습니다.
            if frame.width == 0. || frame.height == 0. {
                continue;
            }
            let Some(style) = &self.objects[&node] else {
                continue;
            };
            let dimensions = decoded.dimensions();
            let invalid = |err: spinon_render::RuntimeRenderError| {
                layout_failure(
                    "root_html_image_invalid",
                    Some(node.get()),
                    Some(err.to_string()),
                )
            };
            let image = RuntimeRenderImage::new_with_object_style(
                node,
                source,
                dimensions.width(),
                dimensions.height(),
                decoded.shared_rgba8(),
                style.object,
                output.computed_styles.style_revision,
            )
            .and_then(|image| {
                image.with_content_insets_css_px(
                    edges.border.top + edges.padding.top,
                    edges.border.right + edges.padding.right,
                    edges.border.bottom + edges.padding.bottom,
                    edges.border.left + edges.padding.left,
                )
            })
            .map_err(invalid)?;
            let bounds =
                CssRect::new(frame.x, frame.y, frame.width, frame.height).map_err(|_| failure())?;
            let content = image.content_rect_css_px(bounds).map_err(invalid)?;
            if content.width() > 0. && content.height() > 0. {
                images.push(match &style.pending_position {
                    Some(position) => image
                        .with_resolved_object_position(bounds, |space| {
                            position.resolve_css_px(space)
                        })
                        .map_err(invalid)?,
                    None => image,
                });
            }
        }
        scene.with_images(images).map_err(|err| {
            layout_failure("root_html_image_attach_failed", None, Some(err.to_string()))
        })
    }
}

pub(super) fn backgrounds(
    visible: &BTreeSet<NodeId>,
    styles: &BTreeMap<NodeId, &ComputedElementStyle>,
    inline: Option<&InlineImages>,
    cache: &mut spinon_image::InlinePngCache,
) -> Result<BTreeMap<String, spinon_render::RuntimeBackgroundBitmap>, RuntimeLayoutFailure> {
    let requests = visible.iter().flat_map(|id| {
        styles[id]
            .backgrounds
            .layers
            .iter()
            .filter_map(move |layer| match &layer.image {
                spinon_style::ComputedBackgroundImage::Png { url, .. } => Some((*id, url.as_str())),
                _ => None,
            })
    });
    let pixels = cache
        .background_snapshot(inline.map(|images| &images.resources), requests)
        .map_err(|error| {
            layout_failure(
                "invalid_root_html_background_png",
                None,
                Some(error.to_string()),
            )
        })?;
    pixels
        .into_iter()
        .map(|(key, image)| {
            let dims = image.dimensions();
            let bitmap = spinon_render::RuntimeBackgroundBitmap::new(
                [dims.width(), dims.height()],
                image.shared_rgba8(),
            )
            .ok_or_else(|| layout_failure("invalid_root_html_background_size", None, None))?;
            Ok((key, bitmap))
        })
        .collect()
}
