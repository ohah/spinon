# D08 · 버전별 고지 원문 검증

2026-12-29 Apple Silicon macOS, Node 24.20.0, Bun 1.4.2, Rspress 2.0.22, Chrome 159.0.8154.113에서 실행했다. [계획](../../../../plan/d08-notice-snapshot.md) · [버전별 문서 안내](../../../versions.md#라이선스) · [생성기](../../../../packages/docs/version-site.mjs)

## 확인한 동작

기존 변환기는 버전 경로에서도 Taffy의 원문을 GitHub의 main에 연결했다. 처음에는 보관 경로를 Markdown 링크로 미리 지정하자 Rspress가 txt 뒤에 html을 붙여 빌드를 중단했다. 저장소 원문 검사를 거친 뒤 버전 안내 페이지의 해당 링크만 HTML 변환 단계에서 바꿨다. 기존 일반 빌드는 저장소 원문을 유지한다.

- [원본 해시](originals.txt)는 구현 전 shasum으로 구했다. 버전 빌드는 원문 다섯 건을 총 30,603바이트 그대로 보관하고 [고지 색인](notices.json)을 썼다. 시작 페이지 옆 versions.json의 noticesSha256은 이 색인의 바이트를 가리킨다.
- 별도 Chrome 프로필과 로컬 정적 서버에서 네트워크 연결을 같은 출처로 제한했다. 버전 선택 화면에서 0.1.0-draft 문서를 열어 [각 링크를 클릭한 경로](opened.txt)와 [같은 링크에서 읽은 HTTP 상태, 길이, SHA-256](chrome.json)을 대조했다. 모두 같은 버전의 원문으로 열렸다.
- [테스트](../../../../packages/docs/notices.test.mjs)는 누락·공백·심볼릭 링크, 빌드 도중의 원문 교체, 원문이나 색인 변조, 추가 파일과 기존 출력 보호를 확인한다.

```sh
node --test packages/docs/*.test.mjs
bun run docs:version --out ./draft-copy
node spec/internal/evidence/d08-notices-2026-12-29/verify.mjs
```

검사기는 보관한 결과와 현재 원문을 대조한다. 새 브라우저를 열지 않는다. 스피논 자체의 라이선스와 배포 앱의 최종 의존성 목록은 미정이다. 공식 게시를 실행하지 않았다.
