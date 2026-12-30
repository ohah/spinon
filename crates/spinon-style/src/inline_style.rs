use crate::stylo_dom::{acquire_cssom_preferences, initialize_stylo_preferences};
use style::{
    context::QuirksMode,
    properties::{
        Importance, PropertyDeclaration, PropertyDeclarationBlock, PropertyId,
        SourcePropertyDeclaration, SourcePropertyDeclarationUpdate, parse_one_declaration_into,
        parse_style_attribute,
    },
    stylesheets::{CssRuleType, Origin, UrlExtraData},
    values::specified::FontFamily,
};
use style_traits::ParsingMode;
use url::Url;

#[cfg(test)]
mod tests;

/// 인라인 선언의 조회 또는 변경 후보입니다. 문서에 쓰는 권한은 호출자가 확인합니다.
#[derive(Clone, Copy, Debug)]
pub enum InlineOperation<'a> {
    Read(&'a str),
    Set {
        name: &'a str,
        value: &'a str,
        important: bool,
    },
    Remove(&'a str),
    Replace(&'a str),
}

#[derive(Debug, PartialEq, Eq)]
pub struct InlineDeclaration {
    pub css_text: String,
    pub names: Vec<String>,
    pub previous_value: String,
    pub important: bool,
    pub write: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum InlineStyleError {
    InvalidBase,
    Serialization,
}

/// 브라우저의 단일 속성 대입처럼 값 하나만 파싱합니다. 선언 구분자를 이어 붙이지 않습니다.
fn set_value(
    block: &mut PropertyDeclarationBlock,
    id: PropertyId,
    value: &str,
    important: bool,
    base: &UrlExtraData,
) -> bool {
    let mut declarations = SourcePropertyDeclaration::default();
    if parse_one_declaration_into(
        &mut declarations,
        id,
        value,
        Origin::Author,
        base,
        None,
        ParsingMode::DEFAULT,
        QuirksMode::NoQuirks,
        CssRuleType::Style,
    )
    .is_err()
    {
        return false;
    }
    let priority = if important {
        Importance::Important
    } else {
        Importance::Normal
    };
    let mut updates = SourcePropertyDeclarationUpdate::default();
    if !block.prepare_for_update(&declarations, priority, &mut updates) {
        return false;
    }
    block.update(declarations.drain(), priority, &mut updates);
    true
}

// 확정된 글꼴 이름만 정규화한다. 변수와 전역 키워드, 사용자 지정 속성은 원래 선언으로 둔다.
fn normalize_families(block: &mut PropertyDeclarationBlock) {
    if !block
        .declarations()
        .iter()
        .any(|d| matches!(d, PropertyDeclaration::FontFamily(FontFamily::Values(_))))
    {
        return;
    }
    let mut normalized = PropertyDeclarationBlock::new();
    for (declaration, priority) in block.declaration_importance_iter() {
        let mut declaration = declaration.clone();
        if let PropertyDeclaration::FontFamily(FontFamily::Values(list)) = &mut declaration {
            crate::standard_font::normalize_family(list);
        }
        normalized.push(declaration, priority);
    }
    *block = normalized;
}

/// style 속성에서 읽은 선언과 CSSOM 변경 후보를 돌려줍니다. 입력 문서는 바꾸지 않습니다.
pub fn inline_declaration(
    source: &str,
    operation: InlineOperation<'_>,
    preserve_order: bool,
) -> Result<InlineDeclaration, InlineStyleError> {
    // 속성 하나만 바꿔도 기존 선언 전체를 다시 읽으므로 규칙 파서와 같은 문법을 쓴다.
    let _preferences = acquire_cssom_preferences();
    initialize_stylo_preferences();
    let base =
        UrlExtraData::from(Url::parse("about:blank").map_err(|_| InlineStyleError::InvalidBase)?);
    let (source, name) = match operation {
        InlineOperation::Read(name)
        | InlineOperation::Remove(name)
        | InlineOperation::Set { name, .. } => (source, name),
        InlineOperation::Replace(css) => (css, ""),
    };
    let mut block = parse_style_attribute(
        source,
        &base,
        None,
        QuirksMode::NoQuirks,
        CssRuleType::Style,
    );
    // Chrome은 선언 블록을 새로 파싱할 때 일반 선언 뒤에 중요 선언을 둔다.
    // 개별 속성의 값과 우선순위만 변경할 때는 기존 항목의 위치를 유지한다.
    if (!preserve_order || matches!(operation, InlineOperation::Replace(_)))
        && block.any_important()
        && block.any_normal()
    {
        let mut ordered = PropertyDeclarationBlock::new();
        for priority in [Importance::Normal, Importance::Important] {
            for (declaration, importance) in block.declaration_importance_iter() {
                if importance == priority {
                    ordered.push(declaration.clone(), priority);
                }
            }
        }
        block = ordered;
    }
    normalize_families(&mut block);
    let mut previous_value = String::new();
    let mut important = false;
    let mut write = matches!(operation, InlineOperation::Replace(_));
    if let Ok(id) = PropertyId::parse_enabled_for_all_content(name) {
        block
            .property_value_to_css(&id, &mut previous_value)
            .map_err(|_| InlineStyleError::Serialization)?;
        important = block.property_priority(&id).important();
        match operation {
            InlineOperation::Set { value: "", .. } | InlineOperation::Remove(_) => {
                if let Some(first) = block.first_declaration_to_remove(&id) {
                    block.remove_property(&id, first);
                    if id.as_shorthand().is_ok() {
                        previous_value.clear();
                    }
                    write = true;
                }
            }
            InlineOperation::Set {
                value, important, ..
            } => {
                write = set_value(&mut block, id, value, important, &base);
                if write {
                    normalize_families(&mut block);
                }
            }
            InlineOperation::Read(_) | InlineOperation::Replace(_) => {}
        }
    }
    let mut css_text = String::new();
    block
        .to_css(&mut css_text)
        .map_err(|_| InlineStyleError::Serialization)?;
    let names = block
        .declarations()
        .iter()
        .map(|d| d.id().name().into_owned())
        .collect();
    Ok(InlineDeclaration {
        css_text,
        names,
        previous_value,
        important,
        write,
    })
}
