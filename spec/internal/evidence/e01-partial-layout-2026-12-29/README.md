# E01 · 부분 배치와 전체 배치 비교

2026-12-29 · [계획](../../../../plan/e01-partial-layout.md) · [내부 계약](../../0149-partial-layout.md)

## Rust

macOS arm64, Rust 1.100.0, 저장소의 Taffy 0.15.0에서 [직접 계산 5개](../../../../crates/spinon-layout/src/partial_layout_tests.rs), [기본 HTML 작업자 2개](../../../../crates/spinon-runtime/src/session/ua_cascade/partial_layout_tests.rs)를 실행했다. [테스트 출력](tests.txt)에서 빌드 경로를 포함한 행만 제외했다.

```sh
cargo test --locked -p spinon-layout -p spinon-runtime --lib partial_layout -- --nocapture
```

| 기본 HTML 작업자 입력 | 생략한 최종 배치 호출 | 좌표를 재사용한 자손 |
| --- | ---: | ---: |
| 첫 화면 | 0 | 0 |
| 오른쪽 자식의 배경색 교체 | 2 | 2 |
| 그 자식의 너비 변경 | 1 | 1 |
| 왼쪽 부모 너비 100 → 146 | 1 | 0 |
| 왼쪽에 상대 위치 지정 | 0 | 0 |
| 정적 위치로 복구 | 0 | 0 |

두 작업자에서 같은 문서 스냅샷을 계산했다. 한쪽은 매번 이전 배치를 비웠다. 모든 단계에서 키, 프레임, 사용한 변과 전체 렌더 스냅샷이 같았다. 색만 바꿨을 때 새 색의 상자가 나왔고, 왼쪽 부모를 늘리면 오른쪽 자식의 x가 100에서 146으로 변했다. 게시를 멈춰 더 최신 요청을 먼저 등록하면 폐기한 계산의 재사용은 0이고 다음 정상 변경에서는 다시 1개 자손을 재사용했다.

직접 계산은 너비·역방향·줄바꿈·순서·여백·퍼센트를 섞은 512개 입력 모두 전체 결과가 일치했다. 최종 배치 호출 403회와 자손 좌표 계산 188회를 생략했다. 이동과 삭제, 변하는 이미지 자연 크기, 세대·환경·화면 교체, 존재하지 않는 자식, 숨긴 가지, 4,096개와 4,097개 노드에서도 전체 계산과 결과·오류가 같았다. 옛 프레임이 그대로인지 확인했다.

## 화면

React 19.2.8 [Flex 예제](../../../../packages/cli/examples/flex/App.jsx), Vite 8.3.1과 Rspack 2.2.7 개발 앱을 Chrome 159, Android API 37.1 ARM64 AVD 2.625배, iPhone 17 Pro iOS 26.2 Simulator 3배에서 실행했다. [기존 입력과 산식](../../../../plan/u03-document-flex.md)을 유지했다. [여섯 조합](results.json)에서 너비 320과 290, 방향과 줄바꿈을 바꾼 다섯 단계씩 총 540개 상자와 330개 색상을 검사했다. 최대 위치·크기 오차는 0.005209 CSS px 미만, 색상 오차는 0이다. [웹](vite/web/stage-1.json), [Android](vite/android/stage-1.json), [iOS](vite/ios/stage-1.json)에는 관찰값과 같은 이름의 PNG가 있다.

```sh
# 각 번들러에서 세 플랫폼을 실행한다. 기기는 전용으로 준비한다.
node packages/cli/scripts/check-css-counter.mjs "$OUT/$BUNDLER/web" "$BUNDLER" web web "" flex
node packages/cli/scripts/check-css-counter.mjs "$OUT/$BUNDLER/android" "$BUNDLER" android "$AVD" "" flex
node packages/cli/scripts/check-css-counter.mjs "$OUT/$BUNDLER/ios" "$BUNDLER" ios "$SIM" "$IDB_SOCKET" flex
node packages/cli/scripts/grid/verify-flex.mjs "$OUT"
```

## 변경 검토와 한계

최초 테스트 빌드에서 기존 테스트용 트리의 새 필드 초기화 누락, 비공개 변경 번호 필드 직접 접근, 작업자 콜백의 변경 가능한 캡처를 발견해 수정했다. 후위 순서가 달라져도 이전 Taffy 번호를 쓰지 않는지, 형제의 이동·축소, 오래된 게시와 오류 복구, 한도 초과 후 재진입을 점검했다. 모바일 화면 검사는 회귀 검사다. 생략 횟수는 Rust 작업자와 직접 계산에서 관찰했다. 캐시 비교와 보관에도 비용이 든다. 실기기 속도·메모리 및 임의 CSS에 대한 개선 폭은 판정하지 않았다.
