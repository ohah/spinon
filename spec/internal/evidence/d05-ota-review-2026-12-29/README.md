# D05 · 로컬 그래프 검토 기록

2026-12-29 macOS Apple Silicon에서 Node 24.20.0, Bun 1.4.2, Rust 1.100.0으로 실행했다. [계획](../../../../plan/d05-ota-review.md) · [읽기 명령](../../0105-bundler-graph.md#두-그래프-비교) · [정책 확인 범위](../../../0004-runtime-build.md#출시-전-변경-검토)

## 비교 결과

기본 React 예제의 App.jsx에서 버튼을 한 번 누를 때 `n + 1`을 `n + 2`로 바꿨다. 같은 경로에 같은 번들러와 대상으로 두 번 빌드했다. 네 쌍 모두 동일한 기능·청크 선언을 유지한 채 `app.js`의 객체가 변경됐다. 각 결과의 정책 평가는 `not-assessed`다.

| 대상 | Vite | Rspack |
| --- | --- | --- |
| Android arm64-v8a | [변경 전후](android-vite.review.json) | [변경 전후](android-rspack.review.json) |
| iOS arm64 | [변경 전후](ios-vite.review.json) | [변경 전후](ios-rspack.review.json) |

```sh
cargo test --locked -p spinon-graph
node spec/internal/evidence/d05-ota-review-2026-12-29/verify.mjs
```

[검사기](verify.mjs)는 여덟 원본 매니페스트의 SHA-256과 선언을 직접 읽어 네 결과의 전체 필드를 대조한다. 보관본에는 빌드한 JS 객체가 없다. 실제 바이트 검사는 새 그래프를 만들어 아래처럼 재실행한다. 매번 스냅샷 ID는 달라진다.

```sh
node packages/cli/src/main.mjs create sample
node packages/cli/src/main.mjs graph --project sample --out base --platform android --bundler vite --app-id net.example.app --runtime-id runtime:test
# sample/App.jsx의 n + 1을 n + 2로 수정한다.
node packages/cli/src/main.mjs graph --project sample --out next --platform android --bundler vite --app-id net.example.app --runtime-id runtime:test
cargo run --locked -p spinon-graph -- --review base next net.example.app android arm64-v8a runtime:test
```

## 실패와 재검증

[명령 통합 테스트](../../../../crates/spinon-graph/tests/review.rs) 세 건은 추가 전 사용법 오류로 실패했다. 첫 구현이 생략된 참조를 빈 배열로 출력하던 차이를 고쳐 비어 있는 참조 목록은 생략한다. 그래프 테스트 열 건이 통과했다. 20가지 입력을 양방향으로 대조하고 별도로 JS 삭제·재연결, 자원 종류 교체, 동일 입력과 호스트 불일치, ID 충돌, 객체 손상·누락, 형식 오류, 기존 명령을 확인했다.

두 모바일 대상을 위한 로컬 산출물만 읽었다. 기기 실행, 원격 코드 전송, 키 검증, 실제 앱의 권한 변경이나 심사 결과는 여기서 판단하지 않았다.
