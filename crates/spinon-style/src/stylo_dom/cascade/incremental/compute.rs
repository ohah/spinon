use spinon_core::{GeneratedPlace, NodeId, StyleRevision, TextOrientation, WritingMode};
use style::{
    properties::{LonghandId, PropertyDeclarationId},
    shared_lock::StylesheetGuards,
    stylist::Stylist,
};
use url::Url;

use super::super::{
    CascadeDiagnostic, ComputedGeneratedBox, ComputedStyleProfile, ComputedStyleSnapshot,
    CssCascadeError, CssViewport, FLEX_ALIGNMENT_AUTHOR_PROPERTIES, FLEX_LAYOUT_AUTHOR_PROPERTIES,
    UA_STYLESHEET_ID, UA_STYLESHEET_URL,
    device::{
        LayoutThreadState, acquire_stylo_preferences, initialize_stylo_preferences, make_device,
    },
    initial_only::{DrawnDeclarations, InitialOnly},
    margin::FLEX_MARGIN_AUTHOR_PROPERTIES,
    runtime_grid::{
        runtime_block_flex_grid_author_properties,
        runtime_block_flex_grid_auto_placement_author_properties,
        runtime_block_flex_grid_dense_auto_placement_author_properties,
        runtime_block_flex_grid_placement_author_properties,
        runtime_block_flex_grid_template_author_properties,
        runtime_block_flex_grid_track_sizing_author_properties,
    },
    runtime_layout::RUNTIME_FLEX_LAYOUT_AUTHOR_PROPERTIES,
    runtime_overflow::runtime_block_flex_overflow_clip_author_properties,
    runtime_paint::RUNTIME_BLOCK_IMAGE_AUTHOR_PROPERTIES,
    runtime_paint::RUNTIME_BLOCK_PAINT_AUTHOR_PROPERTIES,
    runtime_paint::RUNTIME_ROOT_HTML_BLOCK_PAINT_AUTHOR_PROPERTIES,
    runtime_paint::RUNTIME_ROOT_HTML_TEXT_PAINT_AUTHOR_PROPERTIES,
    runtime_scroll_gesture::runtime_block_flex_scroll_gesture_author_properties,
    runtime_stacking::runtime_block_flex_stacking_author_properties,
    s04,
    transitions::TransitionUpdate,
};
use super::{
    RuntimeCascadeReuseStats, StyloDocumentView, computed_font_size_css_px,
    element::{
        ComputedElementSourceOverrides, compute_element_style, compute_element_style_with_math,
        computed_element_output,
    },
    generated, is_runtime_layout_profile,
    native_button::{has_control_look, native_button},
    reuse::make_reuse_plan,
    validate_synthetic_document_box,
};
use crate::{
    CssOrigin, StylesheetRegistry, StylesheetSource, UA_STYLESHEET,
    container_relative_units::first_container_relative_unit,
    font_relative_units::first_font_metric_unit, s04_color_syntax::first_invalid_background_color,
    stylesheet_registry::RootHtmlConditions,
};

pub(in crate::stylo_dom::cascade) struct CascadeComputeRequest<'a> {
    pub view: &'a StyloDocumentView,
    pub additional_user_agent_stylesheets: &'a [StylesheetSource],
    pub author_stylesheets: &'a [StylesheetSource],
    pub viewport: CssViewport,
    pub style_revision: StyleRevision,
    pub properties: &'a [(&'a str, LonghandId)],
    pub profile: ComputedStyleProfile,
    pub author_properties_override: Option<&'a [&'a str]>,
    pub allow_visibility_collapse: bool,
    pub reuse: Option<(&'a ComputedStyleSnapshot, &'a [NodeId])>,
    /// 직전 화면에서 이어지는 전환입니다. 전체를 다시 계산할 때만 넘깁니다.
    pub transitions: Option<TransitionUpdate<'a>>,
}

pub(in crate::stylo_dom::cascade) fn compute_cascade_with_reuse(
    request: CascadeComputeRequest<'_>,
) -> Result<Option<(ComputedStyleSnapshot, RuntimeCascadeReuseStats)>, CssCascadeError> {
    let CascadeComputeRequest {
        view,
        additional_user_agent_stylesheets,
        author_stylesheets,
        viewport,
        style_revision,
        properties,
        profile,
        author_properties_override,
        allow_visibility_collapse,
        reuse,
        mut transitions,
    } = request;
    if profile == ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1 && reuse.is_some() {
        return Ok(None);
    }
    let _preferences = acquire_stylo_preferences(profile);
    initialize_stylo_preferences();
    let reuse_plan = match reuse {
        Some((previous, dirty_roots)) => {
            let Some(plan) = make_reuse_plan(view, previous, dirty_roots) else {
                return Ok(None);
            };
            Some(plan)
        }
        None => None,
    };
    if !viewport.is_valid() {
        return Err(CssCascadeError::InvalidViewport);
    }
    if !viewport.media_environment.is_valid() {
        return Err(CssCascadeError::InvalidMediaEnvironment);
    }

    let mut registry = StylesheetRegistry::with_shared_lock(view.shared_lock().clone());
    if profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 {
        let device = make_device(view.quirks_mode(), viewport);
        registry = registry.for_root_html(RootHtmlConditions {
            media: viewport.media_environment,
            drawn: DrawnDeclarations {
                initial: device.default_computed_values_arc().clone(),
                allowed: RUNTIME_ROOT_HTML_TEXT_PAINT_AUTHOR_PROPERTIES,
            },
        });
    }
    registry.append_with_stylo_preferences_held(StylesheetSource {
        id: UA_STYLESHEET_ID.to_owned(),
        base_url: Url::parse(UA_STYLESHEET_URL)
            .expect("내장 UA stylesheet URL은 절대 URL이어야 합니다")
            .to_string(),
        origin: CssOrigin::UserAgent,
        css: UA_STYLESHEET.to_owned(),
    })?;
    for source in additional_user_agent_stylesheets {
        if source.origin != CssOrigin::UserAgent {
            return Err(CssCascadeError::InvalidStylesheetOrigin {
                id: source.id.clone(),
            });
        }
        registry.append_with_stylo_preferences_held(source.clone())?;
    }
    for source in author_stylesheets {
        if source.origin != CssOrigin::Author {
            return Err(CssCascadeError::InvalidStylesheetOrigin {
                id: source.id.clone(),
            });
        }
        registry.append_with_stylo_preferences_held(source.clone())?;
    }
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    if profile == ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1 {
        for source in author_stylesheets {
            if let Err(feature) = crate::c11_4_hyphens_css::normalize_css_hyphens(&source.css, true)
            {
                return Err(CssCascadeError::UnsupportedAuthorCss {
                    stylesheet_id: source.id.clone(),
                    feature,
                });
            }
        }
        for (node, source) in view.inline_style_sources() {
            if let Err(property) = crate::c11_4_hyphens_css::normalize_css_hyphens(source, false) {
                return Err(CssCascadeError::UnsupportedInlineAuthorProperty { node, property });
            }
        }
    }
    let stylesheet_border_sources = registry.raw_style_declaration_sources();
    if is_runtime_layout_profile(profile) {
        for source in author_stylesheets {
            match first_container_relative_unit(&source.css) {
                Ok(Some(unit)) if profile != ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 => {
                    return Err(CssCascadeError::UnsupportedContainerRelativeUnit {
                        source_id: source.id.clone(),
                        node: None,
                        unit,
                    });
                }
                Ok(_) => {}
                Err(()) => {
                    return Err(CssCascadeError::InvalidContainerRelativeUnitInput {
                        source_id: source.id.clone(),
                        node: None,
                    });
                }
            }
            // 폼 컨트롤의 안쪽만 가리키는 규칙은 화면과 관계없다.
            let css = crate::control_parts_css::for_engine(source.css.clone());
            match first_font_metric_unit(&css) {
                Ok(Some(unit)) => {
                    return Err(CssCascadeError::UnsupportedFontMetricUnit {
                        source_id: source.id.clone(),
                        node: None,
                        unit,
                    });
                }
                Ok(None) => {}
                Err(()) => {
                    return Err(CssCascadeError::InvalidFontMetricInput {
                        source_id: source.id.clone(),
                        node: None,
                    });
                }
            }
        }
        for (node, css) in view.inline_style_sources() {
            let source_id = format!("inline:{node}");
            match first_container_relative_unit(css) {
                Ok(Some(unit)) if profile != ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 => {
                    return Err(CssCascadeError::UnsupportedContainerRelativeUnit {
                        source_id,
                        node: Some(node),
                        unit,
                    });
                }
                Ok(_) => {}
                Err(()) => {
                    return Err(CssCascadeError::InvalidContainerRelativeUnitInput {
                        source_id,
                        node: Some(node),
                    });
                }
            }
            match first_font_metric_unit(css) {
                Ok(Some(unit)) => {
                    return Err(CssCascadeError::UnsupportedFontMetricUnit {
                        source_id,
                        node: Some(node),
                        unit,
                    });
                }
                Ok(None) => {}
                Err(()) => {
                    return Err(CssCascadeError::InvalidFontMetricInput {
                        source_id,
                        node: Some(node),
                    });
                }
            }
        }
    }
    let runtime_stacking_author_properties = runtime_block_flex_stacking_author_properties();
    let runtime_overflow_clip_author_properties =
        runtime_block_flex_overflow_clip_author_properties();
    let runtime_scroll_gesture_author_properties =
        runtime_block_flex_scroll_gesture_author_properties();
    let runtime_grid_author_properties = runtime_block_flex_grid_author_properties();
    let runtime_grid_placement_author_properties =
        runtime_block_flex_grid_placement_author_properties();
    let runtime_grid_auto_placement_author_properties =
        runtime_block_flex_grid_auto_placement_author_properties();
    let runtime_grid_dense_auto_placement_author_properties =
        runtime_block_flex_grid_dense_auto_placement_author_properties();
    let runtime_grid_template_author_properties =
        runtime_block_flex_grid_template_author_properties();
    let runtime_grid_track_sizing_author_properties =
        runtime_block_flex_grid_track_sizing_author_properties();
    let mut runtime_root_html_author_properties = RUNTIME_FLEX_LAYOUT_AUTHOR_PROPERTIES.to_vec();
    runtime_root_html_author_properties.push("color-scheme");
    runtime_root_html_author_properties.push("background-color");
    let profile_author_properties: Option<&[&str]> = match profile {
        ComputedStyleProfile::BasicCascadeV1 => None,
        ComputedStyleProfile::SupportedElementsUaV1 => None,
        ComputedStyleProfile::FlexLayoutV1 => Some(FLEX_LAYOUT_AUTHOR_PROPERTIES),
        ComputedStyleProfile::FlexMarginV1 | ComputedStyleProfile::FlexMediaEnvironmentV1 => {
            Some(FLEX_MARGIN_AUTHOR_PROPERTIES)
        }
        ComputedStyleProfile::FlexAlignmentV1
        | ComputedStyleProfile::FlexAlignmentCascadeLayersV1 => {
            Some(FLEX_ALIGNMENT_AUTHOR_PROPERTIES)
        }
        ComputedStyleProfile::S04FlexPaintV1 => Some(s04::S04_FLEX_PAINT_AUTHOR_PROPERTIES),
        ComputedStyleProfile::RuntimeFlexCustomPropertiesMediaEnvironmentV1 => {
            Some(runtime_root_html_author_properties.as_slice())
        }
        ComputedStyleProfile::RuntimeFlexLayoutV1
        | ComputedStyleProfile::RuntimeFlexCustomPropertiesV1
        | ComputedStyleProfile::RuntimeFlexCustomPropertiesPaintV1
        | ComputedStyleProfile::RuntimeFlexRegisteredPropertiesV1
        | ComputedStyleProfile::RuntimeFlexRegisteredPropertiesPaintV1 => {
            Some(RUNTIME_FLEX_LAYOUT_AUTHOR_PROPERTIES)
        }
        ComputedStyleProfile::RuntimeBlockPaintV1 | ComputedStyleProfile::C19ComputedColorV1 => {
            Some(RUNTIME_BLOCK_PAINT_AUTHOR_PROPERTIES)
        }
        ComputedStyleProfile::RuntimeRootHtmlBlockPaintV1 => {
            Some(RUNTIME_ROOT_HTML_BLOCK_PAINT_AUTHOR_PROPERTIES)
        }
        ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 => {
            Some(RUNTIME_ROOT_HTML_TEXT_PAINT_AUTHOR_PROPERTIES)
        }
        ComputedStyleProfile::RuntimeBlockImageV1 => Some(RUNTIME_BLOCK_IMAGE_AUTHOR_PROPERTIES),
        ComputedStyleProfile::RuntimeBlockFormattingV1 => {
            Some(super::runtime_paint::RUNTIME_BLOCK_FORMATTING_AUTHOR_PROPERTIES)
        }
        ComputedStyleProfile::RuntimeBlockPositioningV1 => {
            Some(super::runtime_paint::RUNTIME_BLOCK_POSITIONING_AUTHOR_PROPERTIES)
        }
        ComputedStyleProfile::RuntimeBlockFlexStackingV1 => {
            Some(runtime_stacking_author_properties.as_slice())
        }
        ComputedStyleProfile::RuntimeBlockFlexOverflowClipV1
        | ComputedStyleProfile::C19BoxPaintOpacityV1 => {
            Some(runtime_overflow_clip_author_properties.as_slice())
        }
        ComputedStyleProfile::RuntimeBlockFlexScrollGestureV1 => {
            Some(runtime_scroll_gesture_author_properties.as_slice())
        }
        ComputedStyleProfile::RuntimeBlockFlexGridV1 => {
            Some(runtime_grid_author_properties.as_slice())
        }
        ComputedStyleProfile::RuntimeBlockFlexGridPlacementV1 => {
            Some(runtime_grid_placement_author_properties.as_slice())
        }
        ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementV1 => {
            Some(runtime_grid_auto_placement_author_properties.as_slice())
        }
        ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementDenseV1 => {
            Some(runtime_grid_dense_auto_placement_author_properties.as_slice())
        }
        ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1 => {
            Some(runtime_grid_template_author_properties.as_slice())
        }
        ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1 => {
            Some(runtime_grid_track_sizing_author_properties.as_slice())
        }
        ComputedStyleProfile::RuntimeFlexPaintV1 => None,
    };
    let allowed_author_properties = author_properties_override.or(profile_author_properties);
    let unsupported_author_feature = match profile {
        ComputedStyleProfile::FlexAlignmentCascadeLayersV1 => allowed_author_properties
            .and_then(|allowed| registry.first_unsupported_author_feature_with_layers(allowed)),
        ComputedStyleProfile::FlexMediaEnvironmentV1 => allowed_author_properties
            .and_then(|allowed| registry.first_unsupported_author_feature_with_media(allowed)),
        ComputedStyleProfile::RuntimeFlexCustomPropertiesV1
        | ComputedStyleProfile::RuntimeFlexCustomPropertiesMediaEnvironmentV1
        | ComputedStyleProfile::RuntimeFlexCustomPropertiesPaintV1 => allowed_author_properties
            .and_then(|allowed| {
                if profile == ComputedStyleProfile::RuntimeFlexCustomPropertiesMediaEnvironmentV1 {
                    registry.first_unsupported_runtime_author_feature_with_media(allowed)
                } else {
                    registry.first_unsupported_runtime_author_feature(
                        allowed,
                        profile == ComputedStyleProfile::RuntimeFlexCustomPropertiesPaintV1,
                        true,
                        profile == ComputedStyleProfile::RuntimeFlexCustomPropertiesPaintV1,
                    )
                }
            }),
        ComputedStyleProfile::RuntimeRootHtmlBlockPaintV1 => {
            allowed_author_properties.and_then(|allowed| {
                registry.first_unsupported_runtime_author_feature_with_media(allowed)
            })
        }
        ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 => {
            allowed_author_properties.and_then(|allowed| {
                registry.first_unsupported_runtime_root_html_text_paint_author_feature_with_media(
                    allowed,
                )
            })
        }
        ComputedStyleProfile::RuntimeFlexRegisteredPropertiesV1
        | ComputedStyleProfile::RuntimeFlexRegisteredPropertiesPaintV1 => allowed_author_properties
            .and_then(|allowed| {
                registry.first_unsupported_runtime_registered_properties_author_feature(
                    allowed,
                    profile == ComputedStyleProfile::RuntimeFlexRegisteredPropertiesPaintV1,
                )
            }),
        ComputedStyleProfile::RuntimeBlockPositioningV1 => {
            allowed_author_properties.and_then(|allowed| {
                registry.first_unsupported_runtime_author_feature(allowed, true, true, true)
            })
        }
        ComputedStyleProfile::RuntimeBlockFlexStackingV1 => {
            allowed_author_properties.and_then(|allowed| {
                registry.first_unsupported_runtime_layered_registered_properties_author_feature(
                    allowed, true, true,
                )
            })
        }
        ComputedStyleProfile::RuntimeBlockFlexOverflowClipV1
        | ComputedStyleProfile::C19BoxPaintOpacityV1
        | ComputedStyleProfile::RuntimeBlockFlexScrollGestureV1 => allowed_author_properties
            .and_then(|allowed| {
                registry.first_unsupported_runtime_layered_registered_properties_author_feature(
                    allowed, true, false,
                )
            }),
        ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1 => allowed_author_properties
            .and_then(|allowed| {
                #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                {
                    registry.first_unsupported_runtime_hyphens_author_feature(allowed)
                }
                #[cfg(not(feature = "c11-4-grid-track-sizing-fixture-test"))]
                {
                    registry.first_unsupported_runtime_author_feature(allowed, false, false, false)
                }
            }),
        ComputedStyleProfile::RuntimeBlockImageV1 => allowed_author_properties
            .and_then(|allowed| registry.first_unsupported_author_feature(allowed))
            .or_else(|| registry.first_unsupported_runtime_block_image_value()),
        _ => allowed_author_properties.and_then(|allowed| {
            if allow_visibility_collapse {
                registry.first_unsupported_author_feature_with_visibility_collapse(allowed)
            } else {
                registry.first_unsupported_author_feature(allowed)
            }
        }),
    };
    if let Some((stylesheet_id, feature)) = unsupported_author_feature {
        return Err(CssCascadeError::UnsupportedAuthorCss {
            stylesheet_id,
            feature,
        });
    }
    if profile == ComputedStyleProfile::RuntimeFlexCustomPropertiesMediaEnvironmentV1
        && let Some((stylesheet_id, feature)) =
            registry.first_unsupported_runtime_root_html_system_color()
    {
        return Err(CssCascadeError::UnsupportedAuthorCss {
            stylesheet_id,
            feature,
        });
    }
    let root_html_author_diagnostic = if profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
    {
        registry.check_font_defaults(view.inline_style_sources().map(|(_, css)| css));
        registry.first_runtime_root_html_text_paint_author_diagnostic()
    } else {
        registry.first_runtime_author_diagnostic()
    };
    if (profile == ComputedStyleProfile::RuntimeRootHtmlBlockPaintV1
        || profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1)
        && let Some((stylesheet_id, diagnostic)) = root_html_author_diagnostic
    {
        return Err(CssCascadeError::AuthorStylesheetDiagnostic {
            stylesheet_id,
            line: diagnostic.line,
            column: diagnostic.column,
            message: diagnostic.message,
        });
    }
    if matches!(
        profile,
        ComputedStyleProfile::RuntimeFlexCustomPropertiesV1
            | ComputedStyleProfile::RuntimeFlexCustomPropertiesMediaEnvironmentV1
            | ComputedStyleProfile::RuntimeFlexCustomPropertiesPaintV1
    ) && let Some((stylesheet_id, diagnostic)) = registry.first_runtime_author_diagnostic()
    {
        return Err(CssCascadeError::AuthorStylesheetDiagnostic {
            stylesheet_id,
            line: diagnostic.line,
            column: diagnostic.column,
            message: diagnostic.message,
        });
    }
    if matches!(
        profile,
        ComputedStyleProfile::RuntimeFlexRegisteredPropertiesV1
            | ComputedStyleProfile::RuntimeFlexRegisteredPropertiesPaintV1
            | ComputedStyleProfile::RuntimeBlockFlexStackingV1
            | ComputedStyleProfile::RuntimeBlockFlexOverflowClipV1
            | ComputedStyleProfile::C19BoxPaintOpacityV1
            | ComputedStyleProfile::RuntimeBlockFlexScrollGestureV1
    ) && let Some((stylesheet_id, diagnostic)) =
        registry.first_runtime_registered_property_author_diagnostic()
    {
        return Err(CssCascadeError::AuthorStylesheetDiagnostic {
            stylesheet_id,
            line: diagnostic.line,
            column: diagnostic.column,
            message: diagnostic.message,
        });
    }
    if profile == ComputedStyleProfile::S04FlexPaintV1 {
        for source in author_stylesheets {
            if let Some(feature) = first_invalid_background_color(&source.css) {
                return Err(CssCascadeError::UnsupportedAuthorCss {
                    stylesheet_id: source.id.clone(),
                    feature,
                });
            }
        }
    }

    let device = make_device(view.quirks_mode(), viewport);
    let mut stylist = Stylist::new(device, view.quirks_mode());
    super::webkit_box::register_properties(&mut stylist);
    #[cfg(feature = "cli-document-inspect")]
    let inspector = super::inspect::Rules::read(&registry, stylist.device(), view.quirks_mode());
    let mut elements = Vec::new();
    let mut writing_styles = Vec::new();
    let mut diagnostics = Vec::new();
    for stylesheet in registry.iter() {
        diagnostics.extend(
            stylesheet
                .diagnostics()
                .iter()
                .filter(|diagnostic| {
                    let ignored = profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                        && crate::stylesheet_registry::ignored_author_diagnostic(
                            &diagnostic.message,
                        );
                    !ignored
                        && (!matches!(
                            profile,
                            ComputedStyleProfile::RuntimeFlexRegisteredPropertiesV1
                                | ComputedStyleProfile::RuntimeFlexRegisteredPropertiesPaintV1
                        ) || !diagnostic
                            .message
                            .starts_with("Unsupported @property descriptor declaration:"))
                })
                .cloned()
                .map(|diagnostic| CascadeDiagnostic {
                    source_id: stylesheet.id().to_owned(),
                    node_id: None,
                    diagnostic,
                }),
        );
    }

    let guard = view.shared_lock().read();
    for (_, stylesheet) in registry.iter_stylo_sheets() {
        stylist.append_stylesheet(stylesheet.clone(), &guard);
    }
    let guards = StylesheetGuards::same(&guard);
    stylist.flush(&guards);
    let initial_only = (profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1).then(|| {
        InitialOnly::collect(
            &registry,
            view,
            RUNTIME_ROOT_HTML_TEXT_PAINT_AUTHOR_PROPERTIES,
            stylist.device().default_computed_values(),
            &guard,
        )
    });

    let _layout_state = LayoutThreadState::enter();
    let mut reuse_stats = RuntimeCascadeReuseStats::default();
    let mut document_root_font_size_css_px = stylist.device().root_font_size().px();
    let mut mount_parent_style = None;
    let mut mount_parent_word_break_is_break_word = false;
    let needs_synthetic_document_cascade =
        is_runtime_layout_profile(profile) || profile == ComputedStyleProfile::C19ComputedColorV1;
    if needs_synthetic_document_cascade && view.has_synthetic_html_document() {
        let html = view.root_element();
        let (html_style, html_word_break_is_break_word) = compute_element_style(
            &stylist,
            html,
            &guards,
            None,
            false,
            viewport,
            &stylesheet_border_sources,
        );
        if is_runtime_layout_profile(profile) {
            validate_synthetic_document_box(
                &html_style,
                "html",
                profile == ComputedStyleProfile::RuntimeFlexCustomPropertiesMediaEnvironmentV1,
            )?;
        }
        document_root_font_size_css_px = computed_font_size_css_px(&html_style);
        if !document_root_font_size_css_px.is_finite() || document_root_font_size_css_px < 0.0 {
            return Err(CssCascadeError::InvalidComputedFontSize { node: None });
        }
        stylist.device().set_root_style(&html_style);
        stylist
            .device()
            .set_root_font_size(document_root_font_size_css_px);
        let body = view
            .synthetic_body_element()
            .expect("합성 HTML 문서에는 body wrapper가 있어야 합니다");
        let (body_style, body_word_break_is_break_word) = compute_element_style(
            &stylist,
            body,
            &guards,
            Some(&html_style),
            html_word_break_is_break_word,
            viewport,
            &stylesheet_border_sources,
        );
        if is_runtime_layout_profile(profile) {
            validate_synthetic_document_box(
                &body_style,
                "body",
                profile == ComputedStyleProfile::RuntimeFlexCustomPropertiesMediaEnvironmentV1,
            )?;
        }
        mount_parent_style = Some(body_style);
        mount_parent_word_break_is_break_word = body_word_break_is_break_word;
    }
    use crate::stylo_dom::containers::{Containers, QuerySize};
    let mut containers = Containers::default();
    let initial_block = if view.root_matches_root_pseudo() {
        QuerySize::new(
            Some(app_units::Au::from_f32_px(viewport.width_css_px)),
            Some(app_units::Au::from_f32_px(viewport.height_css_px)),
        )
    } else {
        QuerySize::default()
    };
    let mut pending = vec![(
        view.root_handle(),
        mount_parent_style,
        mount_parent_word_break_is_break_word,
        false,
        initial_block,
    )];
    while let Some((
        handle,
        parent_style,
        parent_word_break_is_break_word,
        ancestor_hidden,
        parent_size,
    )) = pending.pop()
    {
        let mut block_size = QuerySize::default();
        let mut subtree_hidden = ancestor_hidden;
        let mut subtree_word_break_is_break_word = parent_word_break_is_break_word;
        let computed = if let Some(element) = view.element(handle) {
            for diagnostic in &element.data().inline_style_diagnostics {
                if profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                    && crate::stylesheet_registry::ignored_inline_diagnostic(&diagnostic.message)
                {
                    continue;
                }
                diagnostics.push(CascadeDiagnostic {
                    source_id: format!("inline:{}", handle.id()),
                    node_id: Some(handle.id()),
                    diagnostic: diagnostic.clone(),
                });
            }
            let node_id = handle.id();
            let should_compute = reuse_plan.as_ref().is_none_or(|plan| {
                plan.dirty_nodes.contains(&node_id) || plan.context_nodes.contains(&node_id)
            });
            if should_compute {
                let (computed, source_math, source_border_widths, word_break_is_break_word) =
                    compute_element_style_with_math(
                        &stylist,
                        element,
                        None,
                        &guards,
                        parent_style.as_deref(),
                        parent_word_break_is_break_word,
                        viewport,
                        &stylesheet_border_sources,
                        profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1,
                        &mut |computed| {
                            let transitions = transitions.as_mut().filter(|_| !ancestor_hidden)?;
                            transitions.sample(&stylist, &guards, node_id, computed)
                        },
                    );
                subtree_word_break_is_break_word = word_break_is_break_word;
                if profile == ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1 {
                    let (writing_mode, text_orientation) =
                        computed_writing_style(&computed, node_id)?;
                    writing_styles.push((node_id, writing_mode, text_orientation));
                }
                if handle == view.root_handle() && view.root_matches_root_pseudo() {
                    document_root_font_size_css_px = computed_font_size_css_px(&computed);
                    if !document_root_font_size_css_px.is_finite()
                        || document_root_font_size_css_px < 0.0
                    {
                        return Err(CssCascadeError::InvalidComputedFontSize {
                            node: Some(node_id),
                        });
                    }
                    stylist.device().set_root_style(&computed);
                    stylist
                        .device()
                        .set_root_font_size(document_root_font_size_css_px);
                }
                if reuse_plan
                    .as_ref()
                    .is_some_and(|plan| plan.context_nodes.contains(&node_id))
                {
                    let mut output = reuse_plan
                        .as_ref()
                        .and_then(|plan| plan.old_styles.get(&node_id))
                        .expect("context ancestor style output must exist")
                        .clone();
                    subtree_hidden = ancestor_hidden
                        || output
                            .properties
                            .get("display")
                            .is_some_and(|value| value == "none");
                    if !subtree_hidden
                        && profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                    {
                        block_size = containers.enter(
                            element,
                            &mut output,
                            &computed,
                            parent_style.as_deref(),
                            parent_size,
                        )?;
                    }
                    elements.push(output);
                    reuse_stats.reused_style_elements += 1;
                    reuse_stats.context_style_elements += 1;
                } else {
                    let device_pixel_css_px = match profile {
                        ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 => {
                            1.0 / f64::from(viewport.device_scale_factor)
                        }
                        _ => 1.0,
                    };
                    let mut output = computed_element_output(
                        properties,
                        profile,
                        &computed,
                        node_id,
                        ancestor_hidden,
                        ComputedElementSourceOverrides {
                            is_html_image: element.is_html_image(),
                            math_values: source_math,
                            border_widths: source_border_widths,
                            device_pixel_css_px,
                            word_break_is_break_word,
                            has_control_look: profile
                                == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                                && has_control_look(element, &computed),
                        },
                    )?;
                    if profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 {
                        output.native_button = native_button(element, &computed, &guards);
                        #[cfg(feature = "cli-document-inspect")]
                        if let Some(rules) = &inspector {
                            output.matched_rules = rules.matched(&computed);
                        }
                    }
                    subtree_hidden = ancestor_hidden
                        || output
                            .properties
                            .get("display")
                            .is_some_and(|value| value == "none");
                    if !subtree_hidden && let Some(initial_only) = &initial_only {
                        initial_only.check(&computed, node_id)?;
                        block_size = containers.enter(
                            element,
                            &mut output,
                            &computed,
                            parent_style.as_deref(),
                            parent_size,
                        )?;
                        generated::check_own_content(&computed, node_id)?;
                        // 이미지와 줄바꿈에는 덧붙일 내용이 없다.
                        let has_content = !element.is_html_image() && !element.is_html_line_break();
                        for (place, pseudo) in generated::PLACES.iter().filter(|_| has_content) {
                            let Some(id) = place.node_id(node_id) else {
                                continue;
                            };
                            let (style, math_values, border_widths, word_break_is_break_word) =
                                compute_element_style_with_math(
                                    &stylist,
                                    element,
                                    Some(pseudo),
                                    &guards,
                                    Some(&computed),
                                    word_break_is_break_word,
                                    viewport,
                                    &stylesheet_border_sources,
                                    profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1,
                                    &mut |computed| {
                                        // 내용이 없으면 상자가 생기지 않는다.
                                        let transitions = transitions
                                            .as_mut()
                                            .filter(|_| generated::has_box(computed))?;
                                        transitions.sample(&stylist, &guards, id, computed)
                                    },
                                );
                            let Some(text) = generated::text(&style, id)? else {
                                continue;
                            };
                            if style.clone_display().is_none()
                                || generated::is_invisible_float(&style, &text)
                            {
                                continue;
                            }
                            initial_only.check(&style, id)?;
                            let output_style = |style: &_, id, math_values, border_widths| {
                                computed_element_output(
                                    properties,
                                    profile,
                                    style,
                                    id,
                                    false,
                                    ComputedElementSourceOverrides {
                                        is_html_image: false,
                                        math_values,
                                        border_widths,
                                        device_pixel_css_px,
                                        word_break_is_break_word,
                                        has_control_look: false,
                                    },
                                )
                            };
                            let item = generated::item_style(&stylist, &style, &text)
                                .zip(place.item_id(node_id))
                                .map(|(style, id)| {
                                    output_style(&style, id, Default::default(), Default::default())
                                })
                                .transpose()?;
                            let style = output_style(&style, id, math_values, border_widths)?;
                            let mut item = ComputedGeneratedBox { text, style, item };
                            generated::replace_empty_table(&mut item);
                            let item = Some(Box::new(item));
                            match place {
                                GeneratedPlace::Before => output.before = item,
                                GeneratedPlace::After => output.after = item,
                            }
                        }
                    }
                    elements.push(output);
                    reuse_stats.recomputed_style_elements += 1;
                }
                Some(computed)
            } else {
                let output = reuse_plan
                    .as_ref()
                    .and_then(|plan| plan.old_styles.get(&node_id))
                    .expect("재사용 대상 요소의 computed style output이 있어야 합니다")
                    .clone();
                if let Some(value) = output.properties.get("word-break") {
                    subtree_word_break_is_break_word = value == "break-word";
                }
                subtree_hidden = ancestor_hidden
                    || output
                        .properties
                        .get("display")
                        .is_some_and(|value| value == "none");
                elements.push(output);
                reuse_stats.reused_style_elements += 1;
                None
            }
        } else {
            parent_style
        };

        if let Some(children) = view.snapshot().children(handle) {
            let children = children.collect::<Vec<_>>();
            pending.extend(children.into_iter().rev().map(|child| {
                (
                    child,
                    computed.clone(),
                    subtree_word_break_is_break_word,
                    subtree_hidden,
                    block_size,
                )
            }));
        }
    }

    Ok(Some((
        ComputedStyleSnapshot {
            profile,
            viewport,
            style_revision,
            generation: view.snapshot().generation(),
            document_revision: view.document_revision(),
            render_tree_revision: view.render_tree_revision(),
            document_root_font_size_css_px,
            elements: elements.into(),
            writing_styles: writing_styles.into(),
            diagnostics,
        },
        reuse_stats,
    )))
}

fn computed_writing_style(
    computed: &style::properties::ComputedValues,
    node: NodeId,
) -> Result<(WritingMode, TextOrientation), CssCascadeError> {
    let writing_mode_css =
        computed.computed_value_to_string(PropertyDeclarationId::Longhand(LonghandId::WritingMode));
    let writing_mode = match computed.get_inherited_box().clone_writing_mode() {
        style::logical_geometry::WritingModeProperty::HorizontalTb => WritingMode::HorizontalTb,
        style::logical_geometry::WritingModeProperty::VerticalRl => WritingMode::VerticalRl,
        _ => {
            return Err(CssCascadeError::UnsupportedComputedWritingMode {
                node,
                value: writing_mode_css,
            });
        }
    };
    let text_orientation_css = computed
        .computed_value_to_string(PropertyDeclarationId::Longhand(LonghandId::TextOrientation));
    let text_orientation = match computed.get_inherited_box().clone_text_orientation() {
        style::properties::longhands::text_orientation::computed_value::T::Mixed => {
            TextOrientation::Mixed
        }
        _ => {
            return Err(CssCascadeError::UnsupportedComputedTextOrientation {
                node,
                value: text_orientation_css,
            });
        }
    };
    Ok((writing_mode, text_orientation))
}
