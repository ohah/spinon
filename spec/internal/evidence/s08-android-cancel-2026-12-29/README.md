# S08 · Android에서 취소한 입력과 중복 종료

2026-12-29 · 0.1.0-draft · [사전 기준과 첫 실행 분석](../../../../plan/s08-android-cancel.md) · [버튼 계약](../../0144-button-click.md#android에서-취소된-접촉과-중복-종료)

## 실제 입력과 시험용 종료

Android 17 API 37.1 ARM64 AVD에서 [입력기](../../../../packages/cli/scripts/burst/replace/run.mjs)가 버튼 중앙에 DOWN과 CANCEL을 보냈다. [시험용 표면](../../../../packages/cli/scripts/burst/cancel/CancelTestSurface.java)은 실제 취소를 처리한 다음 같은 리스너에 첫 접촉의 UP 두 건을 직접 전달했다. 다음 정상 탭에서도 UP을 한 번 더 전달했다. [검사기](../../../../packages/cli/scripts/burst/replace/verify.mjs)는 각 단계에서 처리된 동작, PID, 버튼 위치와 이름, JS 실행 결과, 탭 시도, 대기열, 제어 순번, 제출 당시 선택한 노드와 장면 정보를 대조한다.

| 단계 | 화면의 호출 수 | 누적 탭 시도 | 마지막 GPU 제출 |
|---|---|---|---|
| 시작 | 0 0 | 0 | 1 |
| 취소 후 종료 두 건 | 0 0 | 0 | 1 |
| 정상 탭과 중복 종료, 타이머의 버튼 교체 | 1 0 | 1 | 3 |
| 교체한 버튼의 정상 탭 | 1 1 | 2 | 4 |
| 핸들러 제거 후 탭 | 1 1 | 3 | 5 |

## 관찰 주기와 프레임

첫 [Vite](initial/vite/run.json)와 [Rspack](initial/rspack/run.json)의 탭과 제출 기록은 같았으나 Rspack의 세 번째 제출에서 세션 revision이 2였다. 처음에는 두 값을 같은 번호로 가정해 실패했다. 당시 기록에는 중간의 세션 이벤트가 없어 별도 보관한다.

[개발 도구](../../../../packages/cli/src/dev.mjs)는 모바일의 최신 트리를 230ms 간격으로 읽는다. [앱](../../../../packages/cli/scripts/burst/replace/App.jsx)은 첫 탭 뒤 230ms 후에 버튼을 교체한다. 관찰 사이에 두 번 제출할 수 있다. 이후 실행에서 실제 document-frame 이벤트를 함께 수집했다. [Vite](vite/run.json)는 1·2·3·4·5, [Rspack](rspack/run.json)은 1·3·4·5였다. 다음 [Vite](repeat/vite/run.json)와 [Rspack](repeat/rspack/run.json)은 모두 1·2·3·4·5였다. 두 차례 모두 GPU 제출은 각 앱에서 다섯 번이고 제어 순번 1·3·4에서 대상이 선택됐다. 번들러의 고유 차이나 발생 빈도는 알 수 없다.

첫 두 앱을 제외한 네 앱에서 20단계를 대조했다. 실제 제출 누락, 관찰과 제출의 연결 오류, 잘못된 순번과 대상을 포함해 앱마다 반례 29개를 거부했다. 실제 단말기의 물리 입력이나 다른 접촉과 겹친 취소는 측정하지 않았다.

## 실행 격리와 재현

macOS ARM64, Rust 1.100.0, Node 24.20.0, JDK 17, Android SDK 36과 NDK 27.1.12297006, React 19.2.8과 Vite 8.3.1 및 Rspack 2.2.7에서 확인했다. 전용 개발 앱에서만 SPINON_ENABLE_S08_ANDROID_CANCEL_FIXTURE_TEST와 SPINON_CLI_FRAME_PROBE를 함께 켠다. [빌드 도구](../../../../spikes/js-compat/counter-app/build.sh)는 빌드 폴더에만 원본 Activity의 복사본을 만들고 표면 생성자 한 곳을 교체한다. 시험과 일반 미리보기, 기본 앱 APK의 [DEX 포함 여부](isolation.json)를 비교했다. SpinonActivity는 모두 있고 시험 클래스와 기록 파일명은 시험 앱에만 있다. 직접 빌드할 때 프레임 옵션 누락, 기본 앱, 그래프, OTA, iOS와 프레임 매크로 누락은 모두 거부했다.

```sh
v=packages/cli/scripts/burst/cancel/verify.mjs
d=spec/internal/evidence/s08-android-cancel-2026-12-29
node "$v" --android "$d"
node "$v" --android "$d/repeat"
```

기존 실행의 지문을 다시 읽는 명령이다. 새 앱에서는 별도 Android 가상 기기와 비어 있는 출력 폴더를 사용한다. 빌드 비교에는 fixture, preview, normal 하위 폴더에 각각 Spinon.apk를 둔다.

```sh
node "$v" --android --scan "$apks" >"$out/isolation.json"
for b in vite rspack; do
  node packages/cli/scripts/burst/pressure.mjs "$out/$b" "$avd" "$b" cancel
done
node "$v" --android "$out"
```
