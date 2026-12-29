# E05 · X13 · 누르는 동안 바뀐 화면과 전체 노드 수

2026-12-30 · `0.1.0-draft` · [계획과 성공 조건](../../../../plan/e05-tap-window.md) · [버튼 재검사](../../0006-js-task-scheduler.md#렌더-큐에서-거절한-단일-탭) · [조사 형식](../../0113-document-inspect.md#제출-장면의-크기)

## 확인한 동작

첫 탭으로 230ms 타이머를 시작한다. 바로 같은 버튼 가운데를 다시 누르고 있는 사이에 버튼 밖의 문단을 바꾼다. 버튼의 ID와 이름은 유지한다. 화면의 세 수는 첫 처리기 호출, 타이머 반영, 변경 뒤 처리기 호출을 뜻한다. 이동 조건에서만 버튼이 높이 96 CSS 픽셀보다 큰 132 CSS 픽셀 아래로 내려간다.

| 조건 | 전체 노드 | 조사한 행 | 두 번째 접촉 종료 뒤 | 판정 | 마지막 UI 직접 접수 / JS 명령 |
| --- | ---: | ---: | --- | --- | --- |
| retained | 256 | 249 | [1 1 1](android/retained-vite/hold.png) | 한 번 전달 | 4 / 4 |
| evicted | 257 | 250 | [1 1 0](ios/evicted-rspack/hold.png) | -3, 이전 기록 없음 | 5 / 4 |
| moved | 14 | 7 | [1 1 0](android/moved-rspack/hold.png) | -6, 누른 위치에 일반 버튼 없음 | 5 / 4 |

렌더 상자 6개, 이미지 0개는 세 조건에 공통이다. 첫 두 조건은 숨긴 자손 수만 242개와 243개로 다르다. 거절 기록은 각각 `[3,2,3,-3]`과 `[3,2,3,-6]` 한 건이다. 그 뒤 [새 위치에서 누르면](android/moved-rspack/fresh.png) 호출이 하나 늘고 두 번째 호출로 처리기를 제거한 [다음 탭](android/moved-rspack/removed.png)에는 늘지 않는다. 각 실행에서 UI 만료·포화·세대 불일치와 JS 제출 명령의 실패·포화는 모두 0건이다. [입력 이력](../../../../crates/spinon-ffi/src/runtime_gpu/tap_history.rs)의 한도와 정책을 유지했다.

| 입력 | Android Vite | Android Rspack | iOS Vite | iOS Rspack |
| --- | --- | --- | --- | --- |
| retained | [android vite](android/retained-vite/run.json) | [android rspack](android/retained-rspack/run.json) | [ios vite](ios/retained-vite/run.json) | [ios rspack](ios/retained-rspack/run.json) |
| evicted | [android vite](android/evicted-vite/run.json) | [android rspack](android/evicted-rspack/run.json) | [ios vite](ios/evicted-vite/run.json) | [ios rspack](ios/evicted-rspack/run.json) |
| moved | [android vite](android/moved-vite/run.json) | [android rspack](android/moved-rspack/run.json) | [ios vite](ios/moved-vite/run.json) | [ios rspack](ios/moved-rspack/run.json) |

12개 실행의 제출은 각 6건으로 총 72건이다. 개발 루프의 파일 관찰은 69건이다. Android의 두 retained 실행에서 3번 제출, moved Vite에서 2번 제출의 파일 관찰이 빠졌다. 제출 추적에는 모두 있다. 관찰 순번과 제출 순번을 따로 검사했다. 56개 단계의 PNG와 단계별 장면·버튼·처리 횟수를 함께 보관했다. 이 수치는 화면 표시 지연이나 실기기 응답 시간을 나타내지 않는다.

## 검증과 재현

- macOS 26.5.1 ARM64에서 Node 24.20.0, Rust 1.100.0, 잠금 파일의 의존성을 사용했다. Android 17 API 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator의 개발 앱을 실행했다. 기본 `strict-priority-fifo`로 단일 접촉을 보냈다.
- [시험 앱](../../../../packages/cli/scripts/burst/replace/Boundary.jsx)과 [입력](../../../../packages/cli/scripts/burst/replace/run.mjs)을 사용했다. Android는 첫 탭 뒤 120ms 대기 후 같은 위치에서 180ms 동안 누른다. iOS는 idb로 140ms 간격과 180ms 누름을 요청한다. 실행 결과는 시간 추정 대신 제어 순번과 제출 기록으로 판정한다.
- [구현 전 실패와 초기 실행의 오류](before.log), [구현 후 단위 검사](after.log)는 요약 행만 발췌했다. 초기 Android Vite 시도는 숨긴 자손을 한꺼번에 추가하다 첫 제출 전에 runtime-error로 끝나 비교에서 제외했다. 정확한 실패 원인은 확인하지 못했다. 한 커밋의 문서 연산 한도를 고려해 48개씩 추가한 뒤 최종 입력으로 전 조합을 새로 실행했다.
- [CLI와 MCP의 동시 조회](mcp.log)는 각 플랫폼 moved Rspack 첫 보고에서 같은 세션과 번호로 `inspect tree`와 `inspect_tree`, 버튼의 `inspect node`와 `inspect_node`를 비교한 결과다. 두 쌍 모두 JSON 구조가 일치했다. 세션 식별자와 경로는 남기지 않았다.
- [재검사 결과](replay.log)에서 controls는 훼손한 사본 중 거절한 수다. 총 632건으로 순번·사유·위치·호출·장면 크기·입력 소스·화면 요약값 등의 오류를 포함한다. 실기기, 동시 포화, 다른 사유와 가중 순환은 이 검사 범위 밖이다.

저장소 루트에서 기존 자료를 검사한다.

```sh
node packages/cli/scripts/burst/replace/window.mjs spec/internal/evidence/e05-tap-window-2026-12-30
node --test packages/cli/test/tree.test.mjs
cargo test --locked -p spinon-ffi --features cli-document-preview --lib
```

새로 수집할 때는 개발용 V8, Android SDK, Xcode와 idb를 준비한 뒤 전용 가상 기기에서 실행한다. `profile`은 표의 입력, `bundler`는 vite 또는 rspack이다. 각 출력 폴더는 수집기가 만든다. 새 경로를 사용한다.

```sh
mkdir -p "$root/android" "$root/ios"
node packages/cli/scripts/burst/pressure.mjs "$root/android/$profile-$bundler" "$avd" "$bundler" "$profile"
node packages/cli/scripts/burst/pressure.mjs "$root/ios/$profile-$bundler" "$sim" "$bundler" "$profile" "$socket"
node packages/cli/scripts/burst/replace/window.mjs "$root"
```
