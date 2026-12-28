# E03 · 한 줄 입력과 접근성 트리

2026-12-29 · [사전 판정](../../../../plan/e03-editing.md) · [문서 앱 계약](../../0109-document-controls.md#선택과-화면-이동) · [예제](../../../../packages/cli/examples/form/App.jsx) · [키와 탭](../../../../packages/cli/scripts/form/observe.mjs)

## 실행

macOS ARM64, Node 24.20.0, Bun 1.4.2, Rust 1.100.0, React 19.2.8 개발 앱에서 Vite와 Rspack을 썼다. 고정 V8 소스를 연결한 Android API 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator는 이 검사 전용 기기다. Chrome 159는 agent-browser의 독립 세션에서 실행했다. 빌드별 파일 지문은 각 디렉터리의 build.json, 0부터 9까지의 각 단계는 stage-N.json과 같은 이름의 PNG다. 화면에 보이는 값은 이 예제의 고정 입력으로 한정했다.

| 실행 | 3단계 선택 | 4단계 교체 | 6단계 화면 끝 | 8단계 복귀 | 9단계 초기화 |
| --- | --- | --- | --- | --- | --- |
| [vite web](vite/web/build.json) | [화면](vite/web/stage-3.png) [값](vite/web/stage-3.json) | [화면](vite/web/stage-4.png) [값](vite/web/stage-4.json) | [화면](vite/web/stage-6.png) [값](vite/web/stage-6.json) | [화면](vite/web/stage-8.png) [값](vite/web/stage-8.json) | [화면](vite/web/stage-9.png) [값](vite/web/stage-9.json) |
| [vite android](vite/android/build.json) | [화면](vite/android/stage-3.png) [값](vite/android/stage-3.json) | [화면](vite/android/stage-4.png) [값](vite/android/stage-4.json) | [화면](vite/android/stage-6.png) [값](vite/android/stage-6.json) | [화면](vite/android/stage-8.png) [값](vite/android/stage-8.json) | [화면](vite/android/stage-9.png) [값](vite/android/stage-9.json) |
| [vite ios](vite/ios/build.json) | [화면](vite/ios/stage-3.png) [값](vite/ios/stage-3.json) | [화면](vite/ios/stage-4.png) [값](vite/ios/stage-4.json) | [화면](vite/ios/stage-6.png) [값](vite/ios/stage-6.json) | [화면](vite/ios/stage-8.png) [값](vite/ios/stage-8.json) | [화면](vite/ios/stage-9.png) [값](vite/ios/stage-9.json) |
| [rspack web](rspack/web/build.json) | [화면](rspack/web/stage-3.png) [값](rspack/web/stage-3.json) | [화면](rspack/web/stage-4.png) [값](rspack/web/stage-4.json) | [화면](rspack/web/stage-6.png) [값](rspack/web/stage-6.json) | [화면](rspack/web/stage-8.png) [값](rspack/web/stage-8.json) | [화면](rspack/web/stage-9.png) [값](rspack/web/stage-9.json) |
| [rspack android](rspack/android/build.json) | [화면](rspack/android/stage-3.png) [값](rspack/android/stage-3.json) | [화면](rspack/android/stage-4.png) [값](rspack/android/stage-4.json) | [화면](rspack/android/stage-6.png) [값](rspack/android/stage-6.json) | [화면](rspack/android/stage-8.png) [값](rspack/android/stage-8.json) | [화면](rspack/android/stage-9.png) [값](rspack/android/stage-9.json) |
| [rspack ios](rspack/ios/build.json) | [화면](rspack/ios/stage-3.png) [값](rspack/ios/stage-3.json) | [화면](rspack/ios/stage-4.png) [값](rspack/ios/stage-4.json) | [화면](rspack/ios/stage-6.png) [값](rspack/ios/stage-6.json) | [화면](rspack/ios/stage-8.png) [값](rspack/ios/stage-8.json) | [화면](rspack/ios/stage-9.png) [값](rspack/ios/stage-9.json) |

## 결과와 실패 검토

- [6회 결과](results.json)에서 키 입력으로 7356 → 736 → 736 → 786을 확인했다. Chrome의 선택 인덱스는 [1, 2]다. 앞 단계에서 흰색이던 입력 영역에서 선택색으로 바뀐 픽셀은 웹 148, Android 1,258, iOS 3,589와 3,709개다. 픽셀 수는 해당 환경의 표시 유무를 재검사하는 자료로만 썼다. 모바일의 선택 인덱스를 직접 읽지는 않았다. 같은 값으로 돌아올 때 바로 아래 출력의 글자 모양도 같았다.
- 스크롤은 웹 438 CSS 픽셀, Android 621, iOS 900 물리 픽셀이다. 보이는 영역과 웹 DOM을 구분해 단계별로 총 240개 역할·이름·활성 상태·경계를 대조했다. 가장자리 최대 차이는 Android 0.5 물리 픽셀, iOS와 웹 0이다. 아래에서 Done을 누르고 돌아오면 입력과 출력이 모두 Done이다. Clear를 누르면 빈 입력과 Ready로 돌아왔다.
- Android의 첫 Vite 실행은 Enter 뒤 [키보드가 보였고](keyboard/stage-5.png) 그 위에서 밀자 [화면](keyboard/stage-6.png)과 [문서 위치](keyboard/stage-6.json)가 그대로였다. 표시 상태를 확인하고 뒤로 가기로 키보드를 닫은 뒤 같은 위치를 밀었다. 다음 실행에서 [Clear가 밝은 색](focus/stage-5.png)이라 단색 비교가 실패했다. 초점 관찰을 추가해 두 번들러에서 다시 실행했다. [Enter 뒤](vite/android/stage-5.json) Name에서 Clear로 초점이 이동한 단계에서만 Clear가 RGB (64, 98, 224)였다. GPU 배경은 (37, 76, 220) 그대로였다. 앱의 키보드·초점 처리는 바꾸지 않았다.
- [음성 대조군](rejected.json)은 선택 누락, 이전 값, 화면 밖 좌표, 잘못된 초점·상태·문서·노드·색, 조사 결과의 값 노출 등 12건과 선택 표시가 사라진 화면 3건을 모두 거절했다. [OS 한글 조합](../u06-document-controls-2026-12-28/README.md)은 별도 실행이다. 조합 중 값 변환, 화면 읽기 프로그램의 실제 발화, 물리 기기, 다른 키보드와 글꼴 설정은 확인하지 않았다.

## 다시 확인하기

저장소 루트에서 [검사기](../../../../packages/cli/scripts/form/verify.mjs)와 [실패 검사](../../../../packages/cli/scripts/form/reject.mjs)를 실행한다.

```sh
p=spec/internal/evidence/e03-editing-2026-12-29
node packages/cli/scripts/form/verify.mjs "$p"
node packages/cli/scripts/form/reject.mjs "$p"
```

새로 수집할 때는 각 조합마다 빈 출력 경로를 지정한다. 웹은 기기와 소켓에 -, Android는 기기 일련번호와 -, iOS는 전용 Simulator의 UDID와 idb 소켓을 쓴다. iOS 선택 키는 idb를 가져올 수 있는 Python으로 실행한다.

```sh
node packages/cli/scripts/check-css-counter.mjs "$out" "$bundler" "$platform" "$device" "$socket" form
```
