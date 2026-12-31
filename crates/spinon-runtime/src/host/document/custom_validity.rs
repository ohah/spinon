use super::{HostDocumentBridge, SpinonDocumentReceipt, batch::add_string_units};
use spinon_core::{DocumentChangeBatch, DocumentOperation, DomString};

// 짝이 없는 서로게이트와 NUL도 보존한다. CRLF와 단독 CR만 LF로 바꾼다.
fn normalize(message: &mut Vec<u16>) {
    let mut cr = false;
    message.retain_mut(|unit| {
        let skip = cr && *unit == 10;
        cr = *unit == 13;
        if cr {
            *unit = 10;
        }
        !skip
    });
}

impl HostDocumentBridge {
    /// 렌더러 소유 입력에도 한 건만 적용한다. 메시지 보관량은 문서 변경 성공 뒤에 갱신한다.
    pub(crate) fn set_custom_validity(
        &mut self,
        id: i32,
        mut message: Vec<u16>,
    ) -> Result<SpinonDocumentReceipt, String> {
        if message.len() > super::MAX_VALUE_UNITS {
            return Err("QuotaExceededError: 입력 오류가 너무 깁니다".into());
        }
        let node = self.handle(id).ok_or("입력 노드를 찾지 못했습니다")?;
        let owner = self
            .document
            .node(node)
            .ok_or("입력이 사라졌습니다")?
            .owner();
        let usage = self
            .string_usage
            .get_mut(&id)
            .ok_or("입력 문자열 기록이 없습니다")?;
        normalize(&mut message);
        let units = message.len();
        let mut total = self
            .string_units
            .checked_sub(usage.custom_validity_units)
            .ok_or("입력 문자열 기록이 맞지 않습니다")?;
        add_string_units(&mut total, units)?;
        let mut batch = DocumentChangeBatch::new(owner, self.document.document_revision());
        batch.push(DocumentOperation::SetCustomValidity {
            node,
            message: DomString::from_utf16(message).into(),
        });
        let receipt = self
            .document
            .commit(batch)
            .map_err(|error| error.to_string())?;
        usage.custom_validity_units = units;
        self.string_units = total;
        self.verified_scan = None;
        Ok(SpinonDocumentReceipt {
            node_count: self.node_count(),
            ..receipt.into()
        })
    }
}
