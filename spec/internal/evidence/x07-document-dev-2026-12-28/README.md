# React 문서 앱의 웹 개발 서버와 오류 화면

2026-12-28 한국 시각. [사전 비교](../../../../plan/u06-document-controls.md) · [개발 명령](../../../api/cli.md#문서-앱의-웹-개발)

Node 24.20.0과 agent-browser의 Chrome에서 두 개발 서버를 각각 열었다. 400×740 창을 사용했다. [피드](../../../../packages/cli/examples/feed/App.jsx)를 임시 폴더에 복사하고 PNG를 그 폴더의 icon.png로 옮겨 가져오도록 경로를 바꿨다. 실제 브라우저의 세대·검색어·결과 개수·경고 문자열과 개발 서버의 이벤트를 각각 수집했다. 브라우저 로그에서 캡처 폴더와 줄 끝 공백을 지웠다.

| 순서 | Vite | Rspack |
| --- | --- | --- |
| 검색 후 42행에 `export const bad = ;` 추가 | [1세대와 검색 유지, 42행 20열](vite-syntax.png) | [1세대와 검색 유지, 42행 20열](rspack-syntax.png) |
| 마지막 행을 예외를 던지는 코드로 변경 | [2세대, 42행 7열](vite-error.png) | [2세대, 42행 7열](rspack-error.png) |
| 해당 행 삭제 | [3세대 정상](vite-recovered.png) | [3세대 정상](rspack-recovered.png) |
| App.css 끝에 스타일 종료 태그 삽입 | [3세대와 경고](vite-invalid-css.png) | [3세대와 경고](rspack-invalid-css.png) |
| 태그를 지우고 body 배경을 #ffefc8로 교체 | [4세대 정상](vite-updated.png) | [4세대 정상](rspack-updated.png) |

[Vite 브라우저](vite-browser.log) · [Vite 이벤트](vite.jsonl) · [Rspack 브라우저](rspack-browser.log) · [Rspack 이벤트](rspack.jsonl). 정상 빌드 때만 전체 리로드했다. 실행 중 예외는 새 번들이 실행된 뒤 발생하므로 이전 세대 검색 화면은 남지 않는다. 실행 오류 경고에는 예외 본문을 넣지 않았다.

[자동 검사](../../../../packages/cli/test/document-dev.test.mjs)는 별도 서버를 시작해 CSS 주석 속 스크립트 보존, 잘못된 스타일, 로컬 PNG 교체·삭제·복구, JSX 구문 위치, 카운터 진단 제외와 오류 응답을 확인한다. [CLI 테스트](cli.log)는 packages/cli에서 `node --test`를 실행한 결과다. 모바일 개발 서버, 상태 보존 HMR 및 모바일 진단 화면은 이번 웹 검사에서 다루지 않는다.
