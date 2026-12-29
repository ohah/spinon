# E07 · 주변 문단을 갱신하면서 같은 버튼을 누르는 경우

2026-12-29 · 0.1.0-draft · [구현 전 기준](../../../../plan/e07-moving-content.md) · [버튼 판정](../../0144-button-click.md#연속-입력)

## 비교 방법

macOS ARM64, Rust 1.100.0, Node 24.20.0, Vite 8.3.1, iPhone 17 Pro iOS 26.2 Simulator에서 XCTest로 실행했다. 같은 시험용 수정본에서 처음에는 한 번 탭하고 이후 세 번은 각각 0.23초씩 눌렀다. 버튼 아래 문단은 첫 탭 20ms 뒤부터 50ms 간격으로 45회 갱신한다. 실제 시각과 제출 횟수는 실행마다 달라진다. 진단 파일에 쓰는 시간도 영향을 줄 수 있다.

| 조건 | 각 접촉의 시작 번호와 판정 시점의 번호 | 클릭·타이머·애니메이션 콜백 |
| --- | --- | --- |
| [변경 전](before/run.json) · [접촉](before/touch.txt) | 3→3, 4→7, 9→11, 34→39 | 3·3·3 |
| [변경 후](after/run.json) · [접촉](after/touch.txt) | 3→3, 8→12, 14→15, 14→16 | 4·4·4 |

마지막 접촉의 34번 문서가 38번 제출 때 밀려나 39번과 대조할 때 거절됐다. 변경 후 두 번째 접촉은 종전의 네 장을 초과하는 다섯 장을 비교한다. 12번은 연산 큐에서 읽힌 직후 메인 스레드에 완료가 기록됐다. 마지막 접촉은 앞선 입력을 기다렸다가 16번과 대조해 한 번 전달했다. 입력 결과는 홈 복귀와 세로 회전 뒤에도 유지됐다. 잘못된 빌드와 실행 오류를 고친 뒤 새 세대에서 탭을 한 번 더 확인했다. run.json의 exit는 개발 세션 종료값이다. 변경 전에는 수집기에서 입력 수를 검사할 때 실패했다.

같은 34→39 경계는 [고정 Rust 검사](../../../../crates/spinon-ffi/src/runtime_gpu/tap_history/tests.rs)에서 변경 전 실패, 변경 후 성공했다. 새 문서부터 최대 16장, 합계 1,024노드·1,024상자를 유지한다. 각 장은 256노드·256상자 이하이고 이미지가 없어야 한다. 잠깐 가림, 삭제 후 같은 위치 재생성, 이름이나 특수 동작 변경, 번호 단절, 장면 재확인, 한도 초과와 소유자 해제를 함께 검사했다. 이 수치는 저장 바이트의 상한이나 전달 지연 보장이 아니다. 자연 실행에서 발생한 [입력 누락](../e07-ios-burst-2026-12-29/README.md)의 원인은 따로 조사해야 한다.

## 재검사

저장소 루트에서 아래 명령으로 두 기록과 버튼 판정 경계를 다시 검사한다.

```sh
d=spec/internal/evidence/e07-moving-content-2026-12-29
node "$d/verify.mjs"
cargo test --locked -p spinon-ffi --features cli-document-inspect --lib -- runtime_gpu::tap_history
```

새로 수집할 때는 이 변경 시점의 별도 사본과 XCTest가 접근할 수 있는 빈 Simulator를 사용한다. 변경 전 조건은 두 tap_history Rust 파일만 직전 버전으로 돌린 사본이다. [진단 변경](probe.patch)은 두 사본의 시험 앱과 수집기에만 적용했다. 저장한 접촉 기록은 첫 회전 직후의 trace-1이다. 시작·종료 시각과 번호, 전달·거절과 보류 순서를 대조하며 이후의 진단 실행이 표의 시각과 번호까지 재현할 필요는 없다.

```sh
git apply --unidiff-zero "$d/probe.patch"
export SPINON_SIM_DEVICE_SET="$HOME/Library/Developer/CoreSimulator/Devices"
node packages/cli/scripts/lifecycle/run.mjs "$NEW_DIR" ios "$SIMULATOR" probe
```

## 진단 코드를 뺀 장시간 실행

같은 Rust 변경을 시험 앱에 적용하고 문단 갱신·접촉 로그·길게 누르기를 제거했다. [E07 방식](../../../../plan/e07-lifecycle.md)에 따라 각 플랫폼에서 회전·홈·복귀 30회와 탭 120회, 빌드·실행 오류 및 복구 뒤 한 번의 추가 탭을 대조했다. Android는 D06에서 회전과 홈 복귀 후 새 GPU 제출을 기다리는 변경를 먼저 적용한 수집기를 사용했다. Android 앱에는 별도 CSS clip 변경을 포함하지 않았다. 각 수치는 이 실행 한 번의 초반 6~10회와 마지막 5회 중앙값이다.

| 환경과 기록 | 구간 | RSS(KiB) | 스레드 | 입력 |
| --- | ---: | ---: | ---: | ---: |
| [Android 17 API 37.1 ARM64 AVD](android/run.json) | 642,258ms | 213,216 → 213,936 | 31 → 35 | 120/120 |
| [iPhone 17 Pro iOS 26.2 Simulator](ios/run.json) | 610,776ms | 302,512 → 279,952 | 23 → 23 | 120/120 |

Android는 스레드 증가 기준에 도달해 추가 조사 대상이다. 같은 프로세스에서 10회 이후 새로 남은 ID는 13회 한 개, 14회 두 개, 22회 한 개로 모두 Binder 이름이다. 각 시점에 스레드 목록의 개수와 상태 파일의 값은 같았다. 스레드 이름만 바뀐 사례는 증가로 세지 않았다. 이 기록으로 해당 스레드가 늘어난 원인이나 앞선 다른 실행의 증가분을 확정할 수 없다. iOS의 leaks는 초기와 종료 시 모두 255로 끝나 유효한 값을 얻지 못했다. 실기기 누수 여부와 자연 입력 손실률도 미판정이다.

```sh
node packages/cli/scripts/lifecycle/check.mjs "$d/android" "$d/ios"
```

## 프로덕션 앱과 iOS 접근성 조회 차이

[이전 터치 절차](../s08-touch-2026-12-28/README.md#재현)를 Vite와 Rspack 2.2.7에서 다시 실행했다. Chrome 159에서 각 7단계, 두 모바일에서 각 5단계와 다중 접촉, Android 취소를 검사했다. 두 모바일 모두 교체 중인 버튼은 활성화되지 않았고 최종 버튼에서 한 번만 활성화됐다. [Vite 소스](gesture/vite/source.json)와 [Rspack 소스](gesture/rspack/source.json)는 변경한 버튼 판정 파일의 지문을 포함한다. iOS 빌드 자료의 임시 기기 이름은 Simulator가 보고한 기종으로 바꿔 보관했다.

- Vite에서 idb와 XCTest를 실행한 다음 Rspack의 [첫 시도](accessibility/tg1.json)와 [같은 바이너리의 다음 시도](accessibility/tg2.json) 모두 시작 단계에서 버튼이 0개여서 실패했다. 두 시점 모두 시작 화면은 저장하기 전에 중단됐다. 두 시도의 빌드와 [재실행 빌드](gesture/rspack/ios-build.json)를 대조했다.
- 추가 진단은 방금 설치한 앱에서 약 1.25초 뒤와 이후 2.2초 간격으로 두 번 더 idb의 ui describe-all을 호출한 뒤 화면을 각각 캡처했다. 아래는 터미널에 표시된 항목 수의 전사다. 1개는 최상위 항목만, 5개는 앱·문구 세 개·버튼이었다. [재검사기](verify.mjs)는 화면의 제목과 버튼을 포함하는 가로 1,206픽셀, 세로 210 이상 1,500 미만 영역을 세 차례씩 모두 정상 시작 화면과 대조한다. 접근성 항목 수는 화면에서 추론하지 않는다.

| 같은 시험 기기에서의 순서 | 조회 3회의 항목 수 | 마지막 캡처 |
| --- | --- | --- |
| 첫 실패 뒤 Rspack | 1, 1, 1 | [화면](accessibility/rspack-2.png) |
| Vite로 변경 | 1, 1, 1 | [화면](accessibility/vite-2.png) |
| idb만 다시 연결하고 Rspack | 1, 1, 1 | [화면](accessibility/reconnect-2.png) |
| 전용 Simulator 재시작과 남아 있던 시험 앱 등록 해제 뒤 Rspack | 5, 5, 5 | [화면](accessibility/reboot-2.png) |
| 같은 빌드로 일반 터치와 XCTest를 마친 뒤 Rspack | 1, 1, 1 | [화면](accessibility/after-2.png) |

이 순서에서 웹이나 Android의 수집 결과를 iOS로 대체하지 않았다. 재시작 뒤 두 번째 번들러의 idb 터치, 이어 XCTest를 순서대로 마쳤다. XCTest 직후 다시 관찰된 차이는 미해결이다. 접근성 도구의 상태, Simulator의 설치 상태와 앱 자체의 영향을 구분하기 전에는 원인을 확정하지 않는다. 다른 시점에 관찰된 초기 빈 화면까지 설명하는 자료가 아니다.

```sh
for b in vite rspack; do
  node packages/cli/scripts/gesture/check.mjs "$d/gesture/$b" --verify
done
```

기존 네 묶음은 해당 보관 경로와 두 번들러의 검사에서만 변경 전 Rust 지문을 요구한다. 별도 사본에서 과거 자료를 다른 경로에서 사용하거나 최신 지문을 옛 소스 목록에 넣으면 검사가 실패했다.
