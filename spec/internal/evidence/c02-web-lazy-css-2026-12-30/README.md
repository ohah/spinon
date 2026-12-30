# C02 · 웹에서 지연 JS가 가져오는 스타일

2026-12-30 · [비교 계획](../../../../plan/c02-web-lazy-css.md) · [가져오기 계약](../../0134-style-import.md#웹-지연-모듈의-전용-스타일)

## 빌드 비교

[두 번들러와 세 대상](comparison.json)은 macOS arm64와 Node 24.20.0에서 수집했다. 일반 Vite는 base.css와 panel.css를 서로 다른 JS에 연결했다. Spinon 28750743c의 여섯 빌드에서는 모두 panel.js의 1행 8열에서 BUILD가 발생했다. 변경 후 웹의 진입 파일은 base.css를, 지연 JS는 panel.css를 가져온다. Android와 iOS의 오류 위치와 메시지는 그대로다. 웹의 출력 해시와 청크 이름은 빌드 환경에 따라 달라질 수 있다.

## 브라우저에서 관찰한 동작

```sh
node tools/css-reference/deferred-styles.mjs
node --test packages/cli/test/deferred-styles.test.mjs packages/cli/test/plugins.test.mjs
```

[Chrome 159 실행 기록](chrome.json)의 reference는 `link`를 순서대로 불러오는 독립 HTML이다. 두 번들러의 앱은 React 버튼을 누르면 JS가 first.css와 panel.css를 요청한다. panel.css는 child.css를 가져온다. 로컬 HTTP 서버에서 응답 하나를 보류하고 브라우저에 마우스 입력을 보냈다.

| 시점 | 버튼 | 모듈 평가 |
| --- | --- | --- |
| 첫 화면과 CSS 대기 중 | 빨강 116 × 40 | 0회, 지연 JS 요청 없음 |
| CSS 한 파일에 503 반환 | 빨강 116 × 40, Failed | 0회 |
| 연속 두 클릭 성공 또는 실패 후 재시도 성공 | 녹색 84 × 48 | 1회, 평가 중에도 녹색 |
| 다시 클릭 | 녹색 84 × 48 | 누적 1회 |

처음 구현에서 first.css가 실패하면 해당 링크를 지우고 재시도할 때 끝에 추가했다. 그 결과 평가 중과 이후 모두 파란색 rgb(0, 0, 255)이었다. 실패한 링크가 있던 자리를 유지한 뒤 녹색 rgb(0, 128, 0)을 확인했다. 두 번들러에서 첫 파일, 둘째 파일, 하위 파일의 실패를 각각 검사했다. 하위 파일이 실패하면 이를 가져오는 panel.css도 다시 요청했다.

개발 서버와 배포 파일은 이름별 바이트 수와 해시로 대조했다. 번들러 플러그인이 빌드한 뒤 원본 CSS를 수정해도 해당 빌드의 파일을 썼다. 다른 브라우저 엔진과 모바일 기기에서의 전용 지연 스타일 적용은 확인 범위 밖이다.
