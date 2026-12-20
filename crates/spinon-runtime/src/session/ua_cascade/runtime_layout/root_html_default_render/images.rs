use std::collections::{BTreeMap, BTreeSet};

use spinon_core::{
    HostDocumentSnapshot, HostNodeHandle, HostNodeKind, HostParent, IntrinsicSizeRevision, NodeId,
};
use spinon_image::{ImageResourceSnapshot, ImageSnapshotError};
use spinon_render::{
    CssRect, RuntimeImageObjectStyle, RuntimeImageResourceKey, RuntimeRenderImage,
    RuntimeRenderSnapshot,
};
use spinon_style::ComputedElementStyle;
use spinon_style_to_layout::StyleLayoutOutput;

use super::{RuntimeLayoutFailure, layout_failure, property, unsupported_style};

pub(super) struct InlineImages {
    pub(super) resources: ImageResourceSnapshot,
    objects: BTreeMap<NodeId, Option<RuntimeImageObjectStyle>>,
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
                || snapshot
                    .children(handle)
                    .is_some_and(|mut c| c.next().is_some())
                || element.attributes().keys().any(|name| {
                    name.namespace().is_none()
                        && matches!(name.local_name(), "srcset" | "sizes" | "loading")
                })
            {
                return Err(layout_failure(
                    "unsupported_root_html_image",
                    Some(id.get()),
                    None,
                ));
            }
            let object = RuntimeImageObjectStyle::parse(
                property(style, "object-fit")?,
                property(style, "object-position")?,
                property(style, "image-rendering")?,
            )
            .map_err(|message| unsupported_style(id, "img", &message))?;
            let paint = match property(style, "visibility")? {
                "visible" => Some(object),
                "hidden" => None,
                other => return Err(unsupported_style(id, "visibility", other)),
            };
            objects.insert(id, paint);
        }
        if objects.is_empty() {
            cache.clear();
            return Ok(None);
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
        Ok(Some(Self { resources, objects }))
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
            let Some(object) = self.objects[&node] else {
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
                object,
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
                images.push(image);
            }
        }
        scene.with_images(images).map_err(|err| {
            layout_failure("root_html_image_attach_failed", None, Some(err.to_string()))
        })
    }
}
