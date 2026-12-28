# U07 · 자동 행 측정과 비동기 스크롤

2026-12-28 KST · 0.1.0-draft · [사전 판정](../../../../plan/u07-measured-rows.md) · [계약](../../0112-document-list.md) · [입력](../../../../packages/cli/examples/measured/App.jsx) · [전체 결과](results.json)

React 19.2.8, Vite 8.3.1과 Rspack 2.2.7 개발 모드에서 행 1만 개에 추정치 80만 전달했다. 웹은 HeadlessChrome 159의 DOM과 마우스, Android API 37.1 ARM64 AVD와 iOS 26.2 iPhone 17 Pro Simulator는 네이티브 스크롤·탭, 제출된 장면과 OS 접근성 영역을 사용했다. 전체 행의 실제 크기를 순서대로 계산해 화면 위아래에 여유 두 행을 더했다. 측정한 행이 화면 밖으로 나가도 마지막 높이를 유지한다. 짧고 연속적인 이동에서 지나간 모든 행과 새로 마운트한 행이 측정됐을 때의 합을 검사했다.

| 환경 | 처음 마운트 | 3번 펼침 | 스크롤 후 | 중간 펼침 | 처음으로 복귀 |
| --- | --- | --- | --- | --- | --- |
| 웹 360×640 | [1~10](vite/web/stage-0.json) | 1~10 | 4~15 | [9번](rspack/web/stage-4.png) | [800,048px](rspack/web/stage-6.json) |
| Android 배율 2.625 | [1~13](vite/android/stage-0.json) | 1~12 | 4~18 | [8번](rspack/android/stage-4.png) | [800,072px](rspack/android/stage-6.json) |
| iOS 배율 3 | [1~12](vite/ios/stage-0.json) | 1~11 | 3~16 | [7번](rspack/ios/stage-4.png) | [800,064px](rspack/ios/stage-6.json) |

각 펼침 뒤 같은 버튼을 다시 눌러 닫았다. 펼치면 전체 높이가 48px 늘고 닫으면 복원됐다. 이동 중에도 계속 남은 행의 래퍼·내용·버튼·텍스트 ID가 유지됐다. 42단계의 상자 1,740개에서 위치와 크기의 최대 차이는 0.000014 CSS px 미만, 버튼의 잘린 영역은 최대 0.251물리픽셀 미만이었다. 화면 내부 버튼의 색 372점은 모두 일치했다. 원본 사본에서 행 위치, 행 번호, 마지막 빈 블록, 버튼의 접근성 높이, 버튼 ID를 하나씩 변경해 다섯 경우 모두 실패를 확인했다.

## 오류 경로

- Android Vite [최초 앱](before/build.json)의 [스크롤 직전](before/stage-2.json)과 [실패 기록](before/stage-3-error.json), [화면](before/stage-3.png)을 남겼다. 개발 호스트의 문서 실패도 runtime-error로 표시한다. 같은 입력에서 다음 두 번들러 재실행은 성공했고 오류 분류용 실행에서 다시 실패했다. 최초 오류에는 하위 상태가 없어 개별 원인과 자연 빈도는 확정할 수 없다.
- 별도 Android 호스트 복사본에서 처음 드래그할 때 25ms 뒤 React 상태로 버튼 ID를 바꾸고 렌더 큐를 120ms 기다렸다. [단계와 상태 코드](ffi/android-ordered.txt)에서 이전 실행은 뷰포트 동기화 -12와 드래그 실패, 수정 후에는 양방향 타이머 성공과 이동 후 복귀를 확인했다. 이 지연과 로그는 제품 코드에 넣지 않았다.
- [독립 FFI 검사](../../../../packages/cli/scripts/measured/viewport.cc)는 렌더러 소유 영역의 변경을 전용 커밋으로 요청하고 실제 V8의 문서 변경 알림이 도착한 뒤 드래그를 처리한다. 최초 검사 코드의 직접 속성 변경은 해당 영역의 소유권과 맞지 않아 신호가 오지 않았다. 전용 커밋에서 [수정 전 iOS](before/ios-ffi.txt)는 -12로 실패했다. [수정 후 Android](ffi/android.txt)와 [iOS](ffi/ios.txt)에서는 400을 이동한 후 문서가 줄면 120, 늘면 400이었고 뷰포트 콜백은 각 1회였다. 콜백의 문서 갱신도 이미 처리해 후속 refresh는 0이었다. 별도 실행 파일에는 GPU 표면이 없다.
- [관찰자 검사](../../../../packages/react/test/document.test.mjs)는 관찰 해제, 새 키와 배열, 등록 실패와 잔여 콜백을, [범위 검사](../../../../packages/react/test/virtual-list.test.mjs)는 1만 행의 앞뒤 공백, 폭 변경과 잘못된 값을 다룬다. Rust 서식, 워크스페이스와 프리뷰 Clippy, FFI 프리뷰 57개와 릴리스 inspect 57개를 통과했다. S08 fixture 조합은 216개 통과, 호스트 V8을 요구하는 기존 3개 제외다.
- 긴 이동에서 건너뛴 행의 실제 높이, 중첩 목록, 연속 변경 중 기준점 고정, 실기기 성능·표시 지연과 보조 기술 직접 실행은 확인하지 않았다.

## 재현

[수집기](../../../../packages/cli/scripts/check-css-counter.mjs)는 비어 있는 출력 경로에 한 앱씩 기록한다. 웹은 기기와 소켓 자리에 하이픈을 준다. 모바일은 전용 가상 기기와 iOS용 idb 소켓을 사용한다. [판정기](../../../../packages/cli/scripts/measured/verify.mjs)는 여섯 번들을 다시 빌드한다. 저장 자료만 확인할 때는 마지막에 `--records-only`를 추가한다.

```sh
node packages/cli/scripts/check-css-counter.mjs "$OUT/vite/ios" vite ios "$SIM" "$IDB_SOCKET" measured
node packages/cli/scripts/measured/verify.mjs spec/internal/evidence/u07-measured-2026-12-28
```

FFI 검사는 해당 기기용 cli-document-preview 기능을 켜서 panic=abort로 빌드한 release 정적 라이브러리를 쓴다. [빌드 도구](../../../../packages/cli/scripts/measured/build-viewport.sh)에 빈 출력 경로, Cargo 대상 루트, ios 또는 android를 전달하고 출력된 viewport를 simctl spawn 또는 전용 AVD에서 실행한다.
