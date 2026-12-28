# SC-LIFE-001 · 홈 전환과 이전 프레임 거부

2026-12-28 · S08, S11 · `0.1.0-draft` · [사전 판정](../../../../plan/s08-surface.md) · [내부 ABI](../../0031-c04-runtime-css-to-gpu.md#표면-세대와-다음-제출) · [검증 앱](../../../../tools/css-reference/s08/lifecycle/life.h)

## 네이티브 표면

Android 17 API 37 ARM64 AVD의 GL과 iPhone 17 Pro iOS 26.2 Simulator의 Metal에서 고정 [블록 입력](../s08-block-2026-12-28/README.md)을 검사했다. 같은 밝은 화면과 320×240 CSS 픽셀에서 기기 고유 배율과 독립적으로 1배·2배 표면을 만들었다. 각 실행은 JS를 한 번 평가하고 같은 PID, 같은 호스트를 유지한다. 초기 화면을 그린 뒤 다음 프레임을 예약하고 실제 Home 전환과 복귀를 실행했다. Android에서는 SurfaceView가 파괴되고 다시 만들어졌다. iOS에서는 OS의 백그라운드 통지에서 검증 앱이 직접 뷰를 해제하고 활성화 통지에서 새 뷰를 붙였다.

| 실행 | 초기 | 해제 | 복귀와 재설정 |
|---|---|---|---|
| Android 1배 | [제출](android/1/stage0.txt) | [콜백](android/1/away.txt) | [기록](android/1/stage1.txt) · [PNG](android/1/stage1.png) |
| Android 2배 | [제출](android/2/stage0.txt) | [콜백](android/2/away.txt) | [기록](android/2/stage1.txt) · [PNG](android/2/stage1.png) |
| iOS 1배 | [제출](ios/1/stage0.txt) | [콜백](ios/1/away.txt) | [기록과 표본](ios/1/stage1.txt) |
| iOS 2배 | [제출](ios/2/stage0.txt) | [콜백](ios/2/away.txt) | [기록과 표본](ios/2/stage1.txt) |

- 세대 1에서 1번을 2번으로 교체하고 2번만 그렸다. 3번을 보류한 채 홈으로 나갔다. 표면 해제 뒤 새 예약은 -11, 출력은 모두 0이었다.
- 복귀한 세대 2에서 재발행 이전 예약은 -12였다. 환경을 다시 전달한 뒤 4번을 예약했다. 3번의 지연 제출을 거부했다. 같은 크기로 표면을 명시적으로 재구성하자 4번도 -12가 됐다. 재발행 전에는 새 예약을 받을 수 없었다. 너비 0의 잘못된 크기는 -1이다.
- 세대 3에서 5번을 6번으로 교체했다. 지연된 3번과 5번을 거부하고 6번을 제출한 후 중복 제출을 거부했다. 장면 순번은 2에서 5로 증가했다. 문서 세대 1, 문서 36, 렌더 9, 스타일 0, 환경 0은 그대로였다. 9개 노드의 계산값·배치와 7개 상자의 순서를 이전 실행과 비교했다. 스크롤이 순번을 바꾸지 않고 스냅샷을 바꾸는 경우도 [별도 Rust 테스트](../../../../crates/spinon-ffi/src/runtime_gpu/surface_frames.rs)에서 거부했다.
- [재검사와 해시](results.jsonl)에서 초기와 복귀 후 Android PixelCopy PNG가 바이트 단위로 같았다. iOS는 각각 6개 Metal 표본을 좌표와 RGBA 순서대로 직렬화한 해시가 같았다. 실제 GPU 오류, 전체 iOS 화면의 일치, OS 표시 완료와 실기기 복구는 이 결과로 판단할 수 없다.

## 검사 중 고친 문제

이전 예약을 거부해도 새 표면에서 배치를 다시 발행하기 전에 보관 중인 장면에 새 번호를 부여할 수 있었다. [이전 검사](before/life.h.txt)를 추가해 [Android](before/android.txt)와 [iOS](before/ios.txt)에서 모두 unpublished 0 2 4를 관찰했다. 1배에서 실패해 해당 실행은 중단했다. 해제 시점까지의 순번을 기억하는 방식으로 고친 뒤 두 배율에서 unpublished -12 0 0과 정상 재발행을 확인했다. 초기 iOS 수집기의 C 문자열 변환이 한글을 손상시켜 UTF-8로 읽도록 수정했다. 위 표의 결과는 최종 검사다.

## 실제 문서 앱

문서 앱은 뷰포트를 동기화하고 같은 렌더 큐에서 예약과 제출을 연속해서 실행한다. [기존 회전 검사](../s11-document-rotation-2026-12-28/README.md)를 Vite 8.3.1과 Rspack 2.2.7로 반복해 Android·iOS 32단계, Chrome 159의 경계 너비 6단계를 별도로 비교했다. React 19.2.8, Node 24.20.0이다. [Android 복귀](rotation/vite/android/resumed.json)와 [iOS 복귀](rotation/rspack/ios/resumed.json)에서 앱 상태와 탭 누계를 유지했다. 웹은 네이티브 표면 주입 대상이 아니다. iOS 문서 앱은 회전 때 같은 뷰의 크기를 갱신하므로 별도 검증 앱의 뷰 교체와 구별한다.

## 다시 실행

[블록 입력의 도구·빌드 환경](../s08-block-2026-12-28/README.md)을 사용한다. 두 대상에서 s08-block-fixture-test를 선택하고 아래 명령에는 각각 새 앱 ID와 새 출력 경로를 사용한다. Android는 전용 AVD, iOS는 전용 Simulator 집합과 이에 연결한 IDB_SOCKET이 필요하다.

```sh
export SPINON_CLI_PLATFORM="$PLATFORM" SPINON_ENABLE_S08_BLOCK_FIXTURE_TEST=1
export SPINON_CLI_ID="dev.spinon.preview.p$(openssl rand -hex 8)"
bash spikes/js-compat/counter-app/build.sh "$OUT/build-$PLATFORM" "$TARGET" s08-life
bash tools/css-reference/s08/lifecycle/run.sh "$PLATFORM" "$DEVICE" "$OUT/build-$PLATFORM" "$SPINON_CLI_ID" "$OUT/$PLATFORM"
d=spec/internal/evidence/s08-surface-2026-12-28
node tools/css-reference/s08/lifecycle/verify.mjs "$d"
node packages/cli/scripts/rotation/verify.mjs "$d/rotation"
```

새로 캡처한 기록을 검사할 때에는 기존의 before 디렉터리도 OUT 아래에 복사한 후 첫 재검사 명령에 OUT을 지정한다. [심볼·해시](artifacts.json)에서 제품 c04-runtime-gpu와 검증 라이브러리 모두 예약과 제출을 포함하며 고정 입력과 S08 관찰 함수는 검증 라이브러리에만 들어갔다. Rust 1.100.0에서 기본·개발 미리보기·OTA 미리보기·S08 검증 기능을 각각 지정한 전체 대상 Clippy, 서식, S08 FFI 216개와 cli-document-inspect release FFI 57개를 확인했다. S08 기능에서 원래 제외한 V8 전용 3개는 이 단위 검사에 합산하지 않았다.
