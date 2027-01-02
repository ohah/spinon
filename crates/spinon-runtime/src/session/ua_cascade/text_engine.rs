//! 글꼴 목록을 계산마다 다시 만들지 않고 작업 스레드에 보관합니다.

use spinon_layout::TextLayoutEngine;

/// 시스템 글꼴과 앱이 등록한 글꼴을 찾은 엔진입니다.
///
/// 시스템 글꼴을 찾는 데는 작은 문서를 계산하는 시간의 열 배가 넘게 걸립니다. 세션을 시작한 뒤 기기에 설치한 글꼴은
/// 다음 세션부터 찾습니다.
#[derive(Default)]
pub(super) struct RuntimeTextEngine {
    found: Option<TextLayoutEngine>,
    has_graph_font: bool,
}

impl RuntimeTextEngine {
    /// 한 번의 계산에서 쓸 엔진입니다. 앱의 글꼴은 첫 화면을 그린 뒤에 들어올 수 있습니다. 글꼴을 읽지 못하면 그 이유를
    /// 돌려줍니다.
    pub(super) fn engine(
        &mut self,
        graph_font: Option<&(String, Vec<u8>)>,
    ) -> Result<TextLayoutEngine, String> {
        let engine = self
            .found
            .get_or_insert_with(TextLayoutEngine::new_for_runtime);
        if let Some((family, bytes)) = graph_font.filter(|_| !self.has_graph_font) {
            engine
                .register_font(family, bytes)
                .map_err(|error| error.to_string())?;
            self.has_graph_font = true;
        }
        Ok(engine.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unreadable_font_does_not_lose_the_found_fonts() {
        let mut text = RuntimeTextEngine::default();
        let first = text.engine(None).unwrap().font_registry_revision();
        let broken = ("없는 글꼴".to_owned(), vec![0; 16]);
        assert!(text.engine(Some(&broken)).is_err());
        // 등록하지 못한 글꼴은 다음 계산에서도 같은 이유로 알린다.
        assert!(text.engine(Some(&broken)).is_err());
        assert_eq!(text.engine(None).unwrap().font_registry_revision(), first);
    }

    #[test]
    fn a_graph_font_is_registered_once_after_the_first_screen() {
        const AHEM: &[u8] = include_bytes!("../../../../../tests/fixtures/resources/c15/Ahem.ttf");
        let font = ("Ahem".to_owned(), AHEM.to_vec());
        let mut text = RuntimeTextEngine::default();
        let first = text.engine(None).unwrap().font_registry_revision();
        let second = text.engine(Some(&font)).unwrap().font_registry_revision();
        assert_ne!(first, second);
        assert_eq!(
            text.engine(Some(&font)).unwrap().font_registry_revision(),
            second
        );
    }
}
