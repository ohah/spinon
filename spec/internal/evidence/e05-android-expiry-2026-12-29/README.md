# E05 · 만료된 보류 입력 세 건과 다음 탭

2026-12-29 · 0.1.0-draft · [계획](../../../../plan/e05-android-tap-expiry.md) · [버튼 계약](../../0144-button-click.md#연속-입력) · [JS 명령과 다른 대기열](../../0006-js-task-scheduler.md#버튼-대기열에서-유효-기간이-지난-입력)

## 조건과 실행

macOS ARM64 · JDK 17 · Node 24.20.0 · Rust 1.100.0 · Android 17 API 37.1 ARM64 AVD · 1080×2400 · 배율 2.625 · 16 KiB 페이지. [기존 앱](../../../../packages/cli/scripts/burst/App.jsx)을 프로덕션 모드에서 빌드했다. Vite 8.3.1과 Rspack 2.2.7 각각에서 변경 전후의 app.js는 동일하다. [입력과 빌드 지문](runs.json)에서 APK, 앱 코드와 수집 자료를 구분한다. 시험 키를 새로 생성하므로 APK의 차이가 구현 차이만을 나타내지는 않는다.

Android Instrumentation이 앞선 여섯 묶음의 결과 ABCDAALRB를 확인한 뒤 L·B·C·D를 연속 입력한다. L의 JS 처리기는 약 800ms 동안 실행된다. D의 셸 명령이 끝난 뒤 500ms를 넘겨 기다렸다가 E를 한 번 입력했다. E 입력 완료도 첫 명령부터 800ms 안에 있어야 한다. 앱이 보여 주는 최종 결과에서 새로 추가된 부분을 대조한다. 시각은 주입 명령 경과이며 JS나 GPU 표시 지연이 아니다.

| 번들러 | 변경 전 | 대기·전체(ms) | 변경 후 재실행 | 대기·전체(ms) |
| --- | --- | --- | --- | --- |
| Vite | [L](vite/before.txt) | 531·579 | [LE](vite/again.txt) | 531·557 |
| Rspack | [L](rspack/before.txt) | 536·566 | [LE](rspack/again.txt) | 534·567 |

Android의 이전 코드는 앞 탭이 끝나야 만료된 입력을 지웠다. 새 입력이 들어오는 시점에도 기한을 검사하도록 바꾸었다. 양쪽 모두 만료된 BCD는 실행되지 않았다. 변경 뒤 [Rspack의 첫 실행](rspack/first.txt)도 LE였다. [Vite의 첫 실행](vite/first.txt)은 시작 문구는 읽혔지만 버튼이 7개라는 조건을 충족하지 못했다. 입력 전의 실패이며 [종료 시점 화면](vite/first.png)에는 일곱 개가 보인다. 이때의 버튼 목록은 수집하지 않았다. 같은 APK의 다음 실행이 성공한 이유와 최초 조회 차이의 원인은 미확정이다. 이 기록은 실기기 성능·빈도나 JS 대기열 전체의 포화 상태를 판정하지 않는다.

## 재현

저장소 루트에서 [시험용 프로젝트](../../../../packages/cli/scripts/burst/spinon.json)를 두 번들러로 빌드한다. 전용 AVD와 비어 있는 임시 경로를 쓴다. 변경 전은 바로 전 버전의 호스트에 현재 Inspector.java를 적용한 사본으로 비교한다.

```sh
g=packages/cli/scripts/burst
mkdir "$work/classes"
javac --release 17 -Xlint:all -Werror -d "$work/classes" packages/cli/native/SpinonPendingTaps.java "$g/TapQueueTest.java"
java -cp "$work/classes" dev.spinon.counter.TapQueueTest
for b in vite rspack; do
  node packages/cli/src/main.mjs build --project "$PWD/$g" --platform android --bundler "$b" --out "$work/$b" --json
  sh "$g/android.sh" "$avd" "$work/$b" "$work/$b-run"
done
node "$g/expiry.mjs" spec/internal/evidence/e05-android-expiry-2026-12-29
```

[JDK 검사](../../../../packages/cli/scripts/burst/TapQueueTest.java)는 499·500·501ms, 일부 또는 전체 만료, 좌표, 입력 순서와 취소를 확인한다. [보관본 검사](../../../../packages/cli/scripts/burst/expiry.mjs)는 실행별 시각과 입력 결과, 실패 위치와 지문을 대조한다.

## 교체·드래그와 다중 터치 회귀

새 [Vite 앱](vite/touch/build.json)과 [Rspack 앱](rspack/touch/build.json)을 전용 Android 17 AVD에 설치했다. [E07 입력](../e07-moving-content-2026-12-29/README.md)과 비교하면 번들과 지도 파일, HTML은 같고 앱 바이너리가 다르다. [Vite](vite/touch/steps.json)와 [Rspack](rspack/touch/steps.json) 모두 시작, 이동 취소, 버튼 교체 중 입력, 교체 후 활성화, 제거 후의 다섯 단계에서 이름·좌표·호출 수가 일치했다. [Vite의 취소](vite/touch/observation.txt)와 [Rspack의 취소](rspack/touch/observation.txt)에서도 직접 취소와 다중 접촉은 클릭을 만들지 않았다. 이 추가 회귀는 Android에 한정된다. iOS와 브라우저의 이전 실행은 당시 소스 지문으로 다시 대조한다.
