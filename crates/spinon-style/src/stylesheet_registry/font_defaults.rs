//! Stylo가 인식하지 않는 글꼴 축 선언 중 문서 전체에서 기본값만 가능한 경우를 확인한다.

use std::collections::{HashMap, HashSet};

use cssparser::{ParseError, Parser, parse_important};

use super::{CssOrigin, StylesheetRegistry, UNKNOWN, UNUSED};
use crate::css_declarations::{Declaration, Visitor, visit_css};

#[derive(Default)]
struct Names {
    defined: HashSet<String>,
    candidates: HashMap<(usize, u32, u32), String>,
    sheet: Option<usize>,
}

impl Visitor for Names {
    fn declaration(&mut self, declaration: &Declaration<'_>, input: &mut Parser<'_>) {
        if declaration.name.starts_with("--") {
            self.defined.insert(declaration.name.to_owned());
        } else if let Some(sheet) = self.sheet
            && declaration
                .name
                .eq_ignore_ascii_case("font-variation-settings")
            && let Ok(name) = input.try_parse(normal_fallback)
        {
            let place = declaration.start.source_location();
            self.candidates
                .insert((sheet, place.line, place.column), name);
        }
    }

    fn at_rule(&mut self, name: &str, input: &mut Parser<'_>) {
        if name.eq_ignore_ascii_case("property")
            && let Ok(ident) = input.expect_ident()
        {
            self.defined.insert(ident.to_string());
        }
    }
}

fn normal_fallback(input: &mut Parser<'_>) -> Result<String, ParseError<()>> {
    input.expect_function_matching("var")?;
    let name = input.parse_nested_block(|args| {
        let name = args.expect_ident_cloned()?;
        if !name.starts_with("--") || name.len() == 2 {
            return Err(args.new_error_for_next_token::<()>());
        }
        args.expect_comma()?;
        args.expect_ident_matching("normal")?;
        Ok(name.to_string())
    })?;
    let _ = input.try_parse(parse_important);
    input.expect_exhausted()?;
    Ok(name)
}

impl StylesheetRegistry {
    /// 시트 하나만 보고 변수가 없다고 가정할 수 없다. 매 cascade에서 다른 시트와 인라인도 확인한다.
    pub(crate) fn check_font_defaults<'a>(&mut self, inline: impl Iterator<Item = &'a str>) {
        if !self.stylesheets.iter().any(|sheet| {
            sheet.origin == CssOrigin::Author
                && sheet
                    .diagnostics
                    .iter()
                    .any(|d| d.message.ends_with(UNKNOWN))
        }) {
            return;
        }
        let mut names = Names::default();
        for (index, sheet) in self.stylesheets.iter().enumerate() {
            names.sheet = (sheet.origin == CssOrigin::Author).then_some(index);
            if !visit_css(&sheet.source, true, &mut names) {
                return;
            }
        }
        if names.candidates.is_empty() {
            return;
        }
        names.sheet = None;
        for css in inline {
            if !visit_css(css, false, &mut names) {
                return;
            }
        }
        for (index, sheet) in self.stylesheets.iter_mut().enumerate() {
            for diagnostic in &mut sheet.diagnostics {
                let key = (index, diagnostic.line, diagnostic.column);
                if let Some(variable) = names.candidates.get(&key)
                    && !names.defined.contains(variable)
                    && let Some(message) = diagnostic.message.strip_suffix(UNKNOWN)
                {
                    diagnostic.message = format!("{message}{UNUSED}");
                }
            }
        }
    }
}
