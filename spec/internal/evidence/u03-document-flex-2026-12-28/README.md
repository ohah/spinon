# U03 · 두 방향의 Flex 배치 비교

2026-12-28 · [사전 수식과 오차](../../../../plan/u03-document-flex.md) · [내부 계약 0.1.0-draft](../../0081-c04-12-root-html-default-runtime.md#기본-html의-flex-배치) · [예제](../../../../packages/cli/examples/flex/App.jsx) · [스타일](../../../../packages/cli/examples/flex/App.css)

## 실행 결과

React 19.2.8, Node 24.20.0, Vite 8.3.1과 Rspack 2.2.7의 개발 모드에서 동일한 프로젝트로 실행했다. 웹은 360×640의 HeadlessChrome 159다. Android 17 ARM64 AVD는 배율 2.625, iOS 26.2 Simulator는 3이다. 모바일은 Stylo와 Taffy가 계산해 GPU에 제출한 문서다. 플랫폼별 build.json에 원본과 산출물 해시를, stage-0부터 4까지 JSON에 웹 DOM 또는 모바일 접근성 관찰과 트리를, 같은 이름의 PNG에 화면을 남겼다.

| 관찰 | 초기 | 탭 | CSS 교체 | 탭 | 탭 |
| --- | --- | --- | --- | --- | --- |
| 너비 | 320 | 320 | 290 | 290 | 290 |
| 열·행·줄 반전 | 꺼짐 | 켜짐 | 켜짐 | 꺼짐 | 켜짐 |
| 축소한 폭 | 82·159·63 | 82·159·63 | 82·144·48 | 82·144·48 | 82·144·48 |
| 문서 순서로 본 줄당 항목 수 | 3·2 | 3·2 | 2·2·1 | 2·2·1 | 2·2·1 |

- [여섯 앱의 결과](results.json)에서 단계별 18개 상자, 총 540개의 위치와 크기를 비교했다. Chrome은 첫 자식을 102.328125px로 보고했다. 모바일의 102.33333px와의 차이처럼 분수 배분에 작은 차이가 있었다. 최대 절대 오차는 0.005209 CSS px 미만이었다. [웹](vite/web/stage-1.json), [Android](vite/android/stage-1.json), [iOS](vite/ios/stage-1.json)의 역방향 예를 비교할 수 있다.
- 독립적으로 찍은 중심 330점의 색은 채널마다 일치했다. 같은 프로세스에서 DOM 순서와 ID를 유지하고 매 단계에 새 변경 번호가 나왔다. 스타일 교체 뒤에도 방향 상태가 유지됐다.
- 최초 검사는 Rspack Android의 마지막 캡처가 끝나기 전 누락된 PNG에서 중단됐다. 모든 실행 종료 뒤 자료 전체를 다시 읽었다. 복사본에서 노드 ID, x 좌표, 화면 단계, 노드 수, 제출 순번, 노드 순서를 하나씩 바꾼 여섯 경우를 모두 거부했다. 공용 관찰 도구와 검사기 변경 뒤 Grid 앱 여섯 개도 재실행해 [이전 결과](../x09-document-grid-2026-12-28/results.json)와 동일한 요약을 얻었다.
- 실기기, 전체 화면 픽셀 일치, 표시 지연과 전체 C10 적합성은 판정하지 않았다. 세로 쓰기, 크기 키워드 등 모바일 제한은 [내부 배치 범위](../../0081-c04-12-root-html-default-runtime.md#flex-컨테이너의-크기와-줄)를 따른다.

## 재현

비어 있는 출력 경로와 전용 기기를 사용한다. [실행기](../../../../packages/cli/scripts/check-css-counter.mjs)의 마지막 인자는 flex다. 번들러를 바꿔 세 명령을 각각 실행한다.

```sh
mkdir -p "$OUT/$BUNDLER"
node packages/cli/scripts/check-css-counter.mjs "$OUT/$BUNDLER/web" "$BUNDLER" web web "" flex
node packages/cli/scripts/check-css-counter.mjs "$OUT/$BUNDLER/android" "$BUNDLER" android "$AVD" "" flex
node packages/cli/scripts/check-css-counter.mjs "$OUT/$BUNDLER/ios" "$BUNDLER" ios "$SIM" "$IDB_SOCKET" flex
node packages/cli/scripts/grid/verify-flex.mjs "$OUT"
```

[검사기](../../../../packages/cli/scripts/grid/verify-flex.mjs)는 각 조합을 별도 프로세스에서 다시 빌드한다. 저장한 기록만 검사하려면 마지막 명령의 경로를 이 폴더로 바꾸고 끝에 `--records-only`를 붙인다.
