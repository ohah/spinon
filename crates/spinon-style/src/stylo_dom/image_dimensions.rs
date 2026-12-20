use style::{
    properties::{Importance, PropertyDeclaration, PropertyDeclarationBlock},
    servo_arc::Arc,
    shared_lock::{Locked, SharedRwLock},
    values::{
        generics::NonNegative,
        specified::{AspectRatio, LengthPercentage, NoCalcLength, NoCalcPercentage, Size},
    },
};

use super::element::{StyloAttribute, atom_text, attribute_name_matches};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Dimension {
    Pixels(f32),
    Percent(f32),
}

impl Dimension {
    // HTML의 크기 파싱 규칙은 CSS 숫자 문법과 다르다. 첫 숫자열 뒤에 소수점과
    // 숫자열이 올 수 있고 바로 뒤의 %만 단위를 바꾼다. 나머지는 선언이 아니다.
    // https://html.spec.whatwg.org/multipage/common-microsyntaxes.html#rules-for-parsing-dimension-values
    fn parse(input: &str) -> Option<Self> {
        let input = input.trim_start_matches([' ', '\t', '\n', '\r', '\x0c']);
        let digits = |s: &str| s.bytes().take_while(u8::is_ascii_digit).count();
        let mut len = digits(input);
        if len == 0 {
            return None;
        }
        if input.as_bytes().get(len) == Some(&b'.') {
            len += 1 + digits(&input[len + 1..]);
        }
        let number = input[..len].parse::<f32>().ok()?;
        if !number.is_finite() {
            return None;
        }
        Some(if input.as_bytes().get(len) == Some(&b'%') {
            Self::Percent(number)
        } else {
            Self::Pixels(number)
        })
    }

    fn size(self) -> Size {
        let scalar = match self {
            Self::Pixels(px) => LengthPercentage::Length(NoCalcLength::from_px(px)),
            Self::Percent(value) => {
                LengthPercentage::Percentage(NoCalcPercentage::new(value / 100.))
            }
        };
        Size::LengthPercentage(NonNegative(scalar))
    }
}

/// 크기 힌트는 인라인 스타일과 별개다. 속성 선택자는 원문과 원래의 이름공간을 본다.
pub(super) fn declarations(
    attrs: &[StyloAttribute],
    lock: &SharedRwLock,
) -> Option<Arc<Locked<PropertyDeclarationBlock>>> {
    let dimension = |name| {
        attrs
            .iter()
            .find(|attr| {
                atom_text(&attr.namespace.0).is_empty()
                    && attribute_name_matches(&attr.local_name, name, true)
            })
            .and_then(|attr| Dimension::parse(&attr.value))
    };
    let width = dimension("width");
    let height = dimension("height");
    let mut block = PropertyDeclarationBlock::new();
    if let Some(width) = width {
        block.push(PropertyDeclaration::Width(width.size()), Importance::Normal);
    }
    if let Some(height) = height {
        block.push(
            PropertyDeclaration::Height(height.size()),
            Importance::Normal,
        );
    }
    if let (Some(Dimension::Pixels(w)), Some(Dimension::Pixels(h))) = (width, height) {
        block.push(
            PropertyDeclaration::AspectRatio(Box::new(AspectRatio::from_mapped_ratio(w, h))),
            Importance::Normal,
        );
    }
    (!block.is_empty()).then(|| Arc::new(lock.wrap(block)))
}

#[cfg(test)]
mod tests {
    use super::Dimension::{self, Percent, Pixels};
    use crate::{
        CssViewport, StyloDocumentView,
        compute_runtime_root_html_text_paint_cascade_with_stylesheets,
    };
    use spinon_core::{
        AttributeName, DocumentChangeBatch, DocumentOperation, HostDocument, HostParent, OwnerId,
    };
    use style::context::QuirksMode;

    const HTML: &str = "http://www.w3.org/1999/xhtml";

    #[test]
    fn image_dimensions_take_only_an_unsigned_decimal_prefix() {
        for (raw, expected) in [
            ("  \r\n\t\x0c0036", Pixels(36.)),
            ("0", Pixels(0.)),
            ("0.0%", Percent(0.)),
            ("7.%", Percent(7.)),
            ("2 %", Pixels(2.)),
            ("10.", Pixels(10.)),
            ("7.5%文", Percent(7.5)),
            ("30.2px", Pixels(30.2)),
            ("1e2", Pixels(1.)),
            ("1.2e2", Pixels(1.2)),
            ("18;color:red", Pixels(18.)),
            ("0x14", Pixels(0.)),
            ("2.25.1", Pixels(2.25)),
        ] {
            assert_eq!(Dimension::parse(raw), Some(expected), "{raw:?}");
        }
        for raw in [
            "",
            " ",
            "+35",
            "-2",
            ".5",
            "\x0b3",
            "　3",
            "１",
            "calc(30px)",
            "NaN",
            "Infinity",
        ] {
            assert_eq!(Dimension::parse(raw), None, "{raw:?}");
        }
        assert_eq!(Dimension::parse(&"9".repeat(400)), None);
    }

    fn view(
        local_name: &str,
        ns: &str,
        html_document: bool,
        attributes: &[(Option<&str>, &str, &str)],
    ) -> StyloDocumentView {
        let mut document = HostDocument::new().unwrap();
        let node = document.reserve_node_handle().unwrap();
        let mut ops =
            DocumentChangeBatch::new(OwnerId::new(31).unwrap(), document.document_revision());
        ops.push(DocumentOperation::CreateElement {
            node,
            namespace: ns.into(),
            local_name: local_name.into(),
        });
        for &(namespace, key, value) in attributes {
            ops.push(DocumentOperation::SetAttribute {
                node,
                name: AttributeName::new(namespace.map(str::to_owned), key).unwrap(),
                value: value.into(),
            });
        }
        ops.push(DocumentOperation::InsertBefore {
            parent: HostParent::Root,
            node,
            before: None,
        });
        document.commit(ops).unwrap();
        StyloDocumentView::new(
            document.snapshot(),
            node,
            html_document,
            QuirksMode::NoQuirks,
        )
        .unwrap()
    }

    #[test]
    fn image_dimensions_require_html_images_and_unqualified_attributes() {
        let foreign = "urn:other";
        let plain = [(None, "width", "32")];
        for v in [
            view("div", HTML, true, &plain),
            view("img", foreign, true, &plain),
            view("img", HTML, false, &plain),
            view("img", HTML, true, &[(Some(foreign), "width", "70")]),
            view("img", HTML, true, &[(None, "height", "-4")]),
        ] {
            assert!(v.root_element().data().image_hints.is_none());
        }
        let v = view(
            "img",
            HTML,
            true,
            &[
                (Some(foreign), "width", "70"),
                (None, "WIDTH", "36;height:99px"),
                (None, "height", "24"),
            ],
        );
        assert!(v.root_element().data().inline_style.is_none());
        let result = compute_runtime_root_html_text_paint_cascade_with_stylesheets(
            &v,
            &[],
            CssViewport::C04_FIXTURE,
            Default::default(),
        )
        .unwrap();
        let css = &result.elements[0].properties;
        assert_eq!(css["width"], "36px");
        assert_eq!(css["height"], "24px");
        assert_eq!(css["aspect-ratio"], "auto 36 / 24");
    }
}
