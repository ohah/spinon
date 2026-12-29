# E05 · 버튼을 누르는 도중 바뀐 장면의 재검사

2026-12-29 · 0.1.0-draft · [입력과 사전 기준](../../../../plan/e05-tap-reasons.md) · [렌더 큐 판정](../../0006-js-task-scheduler.md#렌더-큐에서-거절한-단일-탭) · [이전 세 칸 자료](../s08-replaced-frame-2026-12-29/README.md)

## 실험

macOS ARM64에서 Node 24.20.0으로 [수집기](../../../../packages/cli/scripts/burst/pressure.mjs)를 실행했다. Android 17 API 37.1 ARM64 AVD와 iOS 26.2 iPhone 17 Pro Simulator의 문서 개발 앱을 썼다. 첫 탭으로 230ms 타이머를 걸고 같은 자리를 다시 누른 채 변경 시점을 지난다. Android는 ADB, iOS는 idb로 입력한다. 각 폴더에 단계별 화면 PNG와 해시, 입력과 호스트 소스 지문, 같은 PID의 UI·JS·렌더 기록과 세션 관찰을 보관했다.

| 변경과 최초 거절 사유 | Android | iOS |
| --- | --- | --- |
| 새 키로 교체한 버튼, -7 | [Vite](android/replace-vite/run.json) · [Rspack](android/replace-rspack/run.json) | [Vite](ios/replace-vite/run.json) · [Rspack](ios/replace-rspack/run.json) |
| 같은 버튼의 폭 240→200px, -8 | [Vite](android/resize-vite/run.json) · [Rspack](android/resize-rspack/run.json) | [Vite](ios/resize-vite/run.json) · [Rspack](ios/resize-rspack/run.json) |
| 같은 버튼의 이름 변경, -9 | [Vite](android/rename-vite/run.json) · [Rspack](android/rename-rspack/run.json) | [Vite](ios/rename-vite/run.json) · [Rspack](ios/rename-rspack/run.json) |

## 관찰

[12개 실행의 재생 결과](replay.jsonl)에서 UI 직접 전달은 앱마다 4회였다. 변경 뒤까지 누르고 있던 요청은 세 번째 제출 직후 한 번만 거절됐다. 이때 JS 접수는 여전히 1건이었고 그 탭이 새 장면을 제출하지 않았다. 다시 누르면 새 상태에서 정확히 한 번 선택과 호출이 일어났다. 핸들러를 지운 뒤에는 선택만 일어났다. 앱마다 제출 5건, 선택과 JS 작업 접수 3건, 핸들러 호출 2건이었다.

Android Rspack의 노드 교체와 폭 변경 두 실행에서는 세션이 검사 파일 1·3·4·5를 읽었다. 두 번째 파일의 장면은 세션 관찰 목록에 없지만 표면 기록에 두 번째 제출과 그때 선택한 첫 노드가 남아 있다. 나머지 열 실행은 1~5를 모두 관찰했다. 열두 실행에서 거절한 행은 제출 수 3, 제어 순번 2→3으로 일치했다.

## 초기 실패의 보존과 판정

- Android Vite에서 [인라인 폭](diagnostic/inline/App.jsx)을 쓴 [첫 실행](diagnostic/inline/run.json)은 [첫 제출 전 중단](diagnostic/inline/failure.txt)됐다. 지원하는 CSS 변수로 변경했다. 이때도 수집기를 종료한 코드만으로 성공을 판정할 수 없다.
- [첫 CSS 변수 실행](diagnostic/style/run.json)에서 폭과 스타일 버전이 함께 바뀌어 이전 교체 시나리오의 스타일 버전 유지 검사가 실패했다. 폭 변경에서만 한 번의 버전 증가를 요구했다.
- [반복 실행](diagnostic/tree/run.json)에서는 GPU 제출이 3인 시점에 검사 파일 순번이 2, 제어 순번이 1→2였다. 당시 전체 세션 관찰 이력이 없어 새 기준의 통과 사례에서 제외했다. `--gap-test`는 원본의 누락을 거절한 뒤 검사기에 한해 가정한 관찰 행을 메모리에서 넣고 제출·파일·제어 순번이 어긋나는 일곱 변형을 거절한다. 실제로 중간 파일이 없었던 원인과 빈도는 확인하지 못했다.

## 재검사

[검사기](../../../../packages/cli/scripts/burst/replace/verify.mjs)는 대상 노드, 이름, 위치와 폭, 제출 순서, 거절 코드, 제어 순번, 파일 순번과 세션 관찰, 호출 수와 지문을 대조한다. 12개 실행의 변형 420건을 거절했다. [심볼과 정적 라이브러리 해시](symbols.json)는 Rust 1.100에 포함된 llvm-nm으로 대조했다. 두 대상에서 C04 제품 구성에는 기존 재검사 함수만 남고 개발용 두 진단 함수는 문서 개발 구성에서 확인했다. Apple 도구의 LLVM 비트코드 읽기 경고가 있었던 결과는 판정에서 제외했다.

```sh
root=spec/internal/evidence/e05-tap-reasons-2026-12-29
node packages/cli/scripts/burst/replace/verify.mjs "$root" --reasons
node packages/cli/scripts/burst/replace/verify.mjs "$root" --gap-test
node --test packages/cli/test/recorded-host.test.mjs packages/cli/test/tap-frames.test.mjs
cargo test --locked -p spinon-ffi --features cli-document-preview --lib
```

새로 수집하려면 빈 출력 경로, 전용 기기 식별자, vite 또는 rspack, replace·rename·resize 중 하나를 수집기에 전달한다. iOS는 마지막 인자로 해당 시뮬레이터의 idb 소켓을 지정한다. 실제 기기의 지연과 OS 표시 완료, 여러 단계의 동시 포화, 나머지 거절 사유의 모바일 동작, 스케줄러 기본 정책은 이 결과로 판정하지 않는다.
