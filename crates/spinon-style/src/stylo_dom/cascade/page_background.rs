use spinon_core::NodeId;

use crate::ComputedBackgroundPaint;

use super::{ComputedStyleSnapshot, CssColorScheme};

/// 문서가 받는 화면입니다. `<meta name="color-scheme">`에 적은 값이고, 적지 않으면 밝은 화면입니다.
///
/// `color-scheme`을 지정하지 않은 요소는 이 값을 따릅니다.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CssPageColorSchemes {
    #[default]
    Light,
    Dark,
    LightAndDark,
}

impl CssPageColorSchemes {
    /// `color-scheme`의 값을 읽습니다. 모르는 이름은 무시하고, 문법에 맞지 않으면 `None`입니다.
    ///
    /// `only`는 처음이나 끝에 한 번 쓸 수 있습니다. 고르는 화면은 달라지지 않습니다.
    pub fn parse(content: &str) -> Option<Self> {
        let lowercase = content.to_ascii_lowercase();
        let mut names: Vec<&str> = lowercase.split_ascii_whitespace().collect();
        if names.first() == Some(&"only") {
            names.remove(0);
        } else if names.last() == Some(&"only") {
            names.pop();
        }
        let is_name = |name: &&str| {
            let is_word = |c: char| c.is_alphanumeric() || matches!(c, '-' | '_');
            !matches!(*name, "only" | "normal") && name.chars().all(is_word)
        };
        if names.is_empty() || !names.iter().all(is_name) {
            return None;
        }
        Some(match (names.contains(&"light"), names.contains(&"dark")) {
            (true, true) => Self::LightAndDark,
            (false, true) => Self::Dark,
            _ => Self::Light,
        })
    }

    /// 두 화면을 모두 받으면 OS의 설정을 따릅니다.
    pub fn resolve(self, preference: CssColorScheme) -> CssColorScheme {
        match self {
            Self::Light => CssColorScheme::Light,
            Self::Dark => CssColorScheme::Dark,
            Self::LightAndDark => preference,
        }
    }
}

/// 페이지 전체에 칠하는 배경입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CssPageBackground {
    pub color_scheme: CssColorScheme,
    /// 화면의 바탕색 위에 섞은 불투명한 색
    pub color_rgba: [u8; 4],
    /// 배경이 번진 요소. `html`과 `body`의 배경이 모두 투명하면 없습니다.
    pub owner: Option<NodeId>,
    /// `html`이 반투명하거나 필터가 있으면 배경을 바탕색에 섞지 않고 `html`의 묶음 안에서 가장 먼저 칠합니다.
    pub in_root_group: Option<ComputedBackgroundPaint>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CssPageBackgroundError {
    MissingStyle,
    UnsupportedColorScheme,
}

impl ComputedStyleSnapshot {
    /// `html`의 배경을 페이지에 칠하고, 색과 그러데이션이 모두 없으면 `body`의 배경을 칠합니다.
    pub fn page_background(
        &self,
        html: NodeId,
        body: Option<NodeId>,
    ) -> Result<CssPageBackground, CssPageBackgroundError> {
        let style = |node| self.elements.iter().find(|style| style.node_id == node);
        let paint = |node| {
            let paint = style(node).and_then(|style| style.background_paint);
            paint.ok_or(CssPageBackgroundError::MissingStyle)
        };
        let environment = self.viewport.media_environment;
        let root = style(html).ok_or(CssPageBackgroundError::MissingStyle)?;
        let computed = root.properties.get("color-scheme").map(String::as_str);
        let schemes = match computed {
            None => return Err(CssPageBackgroundError::MissingStyle),
            Some("normal") => environment.page_color_schemes,
            Some(value) => CssPageColorSchemes::parse(value)
                .ok_or(CssPageBackgroundError::UnsupportedColorScheme)?,
        };
        let color_scheme = schemes.resolve(environment.color_scheme);
        let is_empty = |node, background| {
            let layers = style(node).map(|style| &style.backgrounds.layers);
            background == ComputedBackgroundPaint::Transparent
                && layers.is_none_or(|layers| layers.is_empty())
        };
        let mut owner = Some(html);
        let mut background = paint(html)?;
        if is_empty(html, background) {
            owner = body;
            background = body.map_or(Ok(background), paint)?;
        }
        owner = owner.filter(|owner| !is_empty(*owner, background));
        // 페이지로 번진 배경에는 `html`의 불투명도와 필터만 적용한다.
        let is_translucent = root
            .stacking_opacity
            .is_some_and(|opacity| opacity.value() < 1.0);
        let (canvas, in_root_group) =
            if (is_translucent || !root.color_filters.is_empty()) && owner.is_some() {
                (ComputedBackgroundPaint::Transparent, Some(background))
            } else {
                (background, None)
            };
        Ok(CssPageBackground {
            color_scheme,
            color_rgba: blended(canvas, color_scheme),
            owner,
            in_root_group,
        })
    }
}

/// 배경을 화면의 바탕색 위에 섞습니다.
fn blended(background: ComputedBackgroundPaint, scheme: CssColorScheme) -> [u8; 4] {
    let base: [u8; 3] = match scheme {
        CssColorScheme::Light => [255; 3],
        CssColorScheme::Dark => [18; 3],
    };
    let [red, green, blue] = match background {
        ComputedBackgroundPaint::Transparent => base,
        ComputedBackgroundPaint::Opaque(color) => [color.red, color.green, color.blue],
        ComputedBackgroundPaint::Translucent(color) => {
            let alpha = f64::from(color.alpha);
            let mix = |channel: f32, base: u8| {
                let mixed = f64::from(channel) * 255.0 * alpha + f64::from(base) * (1.0 - alpha);
                mixed.round() as u8
            };
            [
                mix(color.red, base[0]),
                mix(color.green, base[1]),
                mix(color.blue, base[2]),
            ]
        }
    };
    [red, green, blue, 255]
}

#[cfg(test)]
#[path = "page_background_tests.rs"]
mod tests;
