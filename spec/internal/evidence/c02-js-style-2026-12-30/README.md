# C02 · JS에서 연결한 전역 CSS

2026-12-30 · [검증 계획](../../../../plan/c02-js-style.md) · [지원 범위](../../0134-style-import.md) · [비교 프로그램](../../../../tools/css-reference/script-styles.mjs)

macOS ARM64에서 Node 24.20.0, Vite 8.3.1과 Rspack 2.2.7로 비교했다. [변경 전 기록](baseline.log)은 ad6acc81a의 web, android, ios 프로덕션 문서 그래프에서 같은 프로젝트가 모두 BUILD로 중단된 결과다.

## 화면과 그래프

App.jsx에서 base.css를 가져오고 확장자를 생략한 part 모듈을 거쳐 last.css를 가져온다. part.jsx는 component.css를 가져온다. 같은 클래스의 색은 순서대로 빨강, 파랑, 초록이다. [Chrome 관측값과 모바일 객체](observation.json)는 320×480, 배율 1에서 세 파일을 link로 직접 연결한 화면과 두 웹 빌드를 비교한다.

| component.css의 왼쪽 여백 | 기준 x | Vite x | Rspack x | 세 화면의 너비 × 높이 | 색 |
| --- | ---: | ---: | ---: | --- | --- |
| 9px | 17 | 17 | 17 | 78 × 32 | rgb(0, 128, 0) |
| 27px | 35 | 35 | 35 | 78 × 32 | rgb(0, 128, 0) |

- 두 번들러의 Android·iOS 스냅샷에서 app.css가 세 파일을 같은 순서로 참조한다. 두 번째 빌드에서 바뀐 자원 해시는 네 조합 모두 component.css 하나다.
- [회귀 검사](../../../../packages/cli/test/script-styles.test.mjs)에서는 개발 청크의 JS와 맵, HTML 또는 모바일 자원을 포함한 파일 목록과 해시도 비교한다. 생성한 참조의 원본 위치, 한 번만 적용되는 파일, 명시한 App.css 위치와 글꼴 소유자를 확인한다.
- 실제 브라우저 실행은 웹 빌드 두 종류에 해당한다. 모바일은 그래프 생성과 개발용 내장 자료를 확인했다. 이 입력의 기기 화면과 실제 네트워크 사용량은 측정하지 않았다.

## 로컬 OTA 묶음

[서명과 크기 검사](../../../../tools/css-reference/script-style-packet.mjs)는 위 두 빌드에서 생성한 모바일 그래프를 사용한다. 임시 키로 두 번째 스냅샷에 서명하고 pack-local의 예상값과 저장한 묶음의 실제 길이를 비교한다.

| 대상 | 바뀐 CSS | 서명·그래프 등 | 묶음 전체 | 재사용한 객체 원본 합계 |
| --- | ---: | ---: | ---: | ---: |
| Vite Android | 34 | 2,267 | 2,301 | 375,280 |
| Vite iOS | 34 | 2,259 | 2,293 | 375,280 |
| Rspack Android | 34 | 2,267 | 2,301 | 458,191 |
| Rspack iOS | 34 | 2,259 | 2,293 | 458,191 |

모든 수치는 바이트 단위다. 이 입력의 CSS는 압축 이득이 없다. 네 조합 모두 묶음 길이와 같은 상한에서 파일을 썼고, 1바이트 낮춘 상한에서는 Size와 종료 코드 3을 확인했다. 앱 식별자와 그래프 크기 등에 따라 부가 정보의 길이는 달라진다.

## 재현

```sh
node tools/css-reference/script-styles.mjs --packet
node --test --test-concurrency=2 packages/cli/test/script-styles.test.mjs packages/cli/test/graph-*.test.mjs packages/cli/test/plugins.test.mjs
```
