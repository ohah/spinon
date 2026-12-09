# C11.4 Blink GridSet 문서 경로 점검 · 2026-12-09

## 확인한 문제

Tailnet에 게시된 기존 `roadmap.html`에서 새 C11.4 카드의 세 HTML 문서 링크가 `/spinon/spec/internal/evidence/...`를 가리켰다. 그 경로는 HTTP 응답 자체는 200이지만 브라우저에서 RSPress의 일반 404 페이지를 렌더링했다. 같은 문서의 생성 경로 `/spinon/internal/evidence/...`는 정상 본문을 표시했다.

계획 페이지의 Markdown 상대 링크는 브라우저에서 `/spinon/internal/evidence/...`로 정규화되어 정상 작동했다. 계획 파일은 수정하지 않았다. `STATUS.html`은 별도 생성 경로이며 이번 결함과 무관하다.

## 수정 범위

- roadmap의 실행 증거, 20관점 검토, PR diff 검토 HTML 링크를 `/spinon/internal/evidence/...`로 고쳤다.
- 원본 JSON과 PNG는 정적 파일이므로 `/spinon/spec/internal/evidence/...` 경로를 유지했다.
- C11.4 상태, 공식 완료 수 `78/214`, 내부 계약 `0.1.0`, 원인 미확정 및 실행 한계 문구는 변경하지 않았다.
- 계획 문서, 런타임 코드, 문서 사이트 배포 설정은 변경하지 않았다.

## 생성 문서 링크

- [PR 변경분 적대적 검토 30개](./pr-diff-review-30.md)

## 검증

- 선택 문서 root를 RSPress `2.0.22`로 빌드했다. 전체 workspace 문서 빌드나 제품 런타임 검증은 이 범위에서 실행하지 않았다.
- 로컬 미리보기의 roadmap에서 수정된 `실행 근거`와 새 `문서 경로 확인` 링크를 실제로 눌렀다. 두 페이지 모두 올바른 제목과 본문이 표시됐다.
- 실행 증거 검토, 기존 PR 변경 검토, 새 문서 경로 검토 route가 각각 HTML로 응답했다.
- 원본 JSON은 `application/json`, PNG는 `image/png`로 응답했고 source와 게시 후보 파일의 바이트가 일치한다.
- 변경 후 roadmap 화면은 PR에 이미지로 첨부한다. 화면 캡처는 저장소 산출물로 추가하지 않는다.
