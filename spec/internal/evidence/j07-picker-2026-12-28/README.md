# J07 · 파일 선택, 취소와 재시도

2026-12-28 · 0.1.0-draft · [계획](../../../../plan/j07-file-picker.md) · [API](../../../api/platform.md#사용자가-선택한-파일) · [앱](../../../../packages/cli/scripts/picker-input.jsx) · [수집기](../../../../packages/cli/scripts/check-picker.mjs)

Node 24.20.0, React 19.2.8의 프로덕션 문서 앱이다. Chrome 159와 Android 17 API 37 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator를 사용했다. 전용 시험 기기와 idb 소켓을 준비하고 루트에서 다음을 실행한다. iOS는 기본 기기 세트 안에 Spinon File Check 뒤에 공백과 구별 이름을 붙인 새 시험 기기를 만든다.

```sh
export SPINON_SIM_DEVICE_SET="$HOME/Library/Developer/CoreSimulator/Devices"
node --test packages/platform/test/file.test.mjs packages/cli/test/platform.test.mjs
for bundler in vite rspack
do
  node packages/cli/scripts/check-picker.mjs "$OUT/$bundler" "$AVD" "$UDID" "$IDB_SOCKET" "$bundler"
done
```

|번들러|웹|Android|iOS|
|---|---|---|---|
|Vite 8.3.1|[구성](vite/web-build.json) · [결과](vite/web-sample.json)|[구성](vite/android-build.json) · [결과](vite/android-sample.json)|[구성](vite/ios-build.json) · [결과](vite/ios-sample.json)|
|Rspack 2.2.7|[구성](rspack/web-build.json) · [결과](rspack/web-sample.json)|[구성](rspack/android-build.json) · [결과](rspack/android-sample.json)|[구성](rspack/ios-build.json) · [결과](rspack/ios-sample.json)|

각 조합에서 initial 대기, synthetic 1 unavailable, cancel 2 cancelled, big 3 too-large, sample 4 selected 262144의 순서로 확인했다. 같은 이름의 JSON은 관찰한 화면 트리, PNG는 화면이다. 네이티브 패키지에서 Android의 요청 권한 목록, iOS의 사용 이유 키가 비어 있고 iOS 파일 공유와 제자리 열기 선언이 없는지 확인했다.

- 입력 바이트는 0부터 255를 순서대로 반복한다. big은 262,145바이트, sample은 262,144바이트다. 실행별 파일명과 내용의 SHA-256을 구성에 넣었다. 성공 시 File의 크기·이름 형식·MIME·수정 시각을 검사하고 FormData를 Response로 직렬화해 다시 연다. 원본과 복원본 각각의 모든 바이트와 복원된 이름·크기·MIME이 맞아야 성공을 표시한다.
- Chrome에서는 취소 이벤트를 합성하고 파일 입력에는 자동화 도구로 파일을 지정했다. 실제 데스크톱 파일 창을 시험하지 않았다. [첫 취소](initial/web-cancel.json)는 React 입력의 onCancel로 전달되지 않아 1 unavailable에 머물렀다. ref에서 직접 구독한 뒤 [취소](vite/web-cancel.json)를 확인했다.
- Android는 임시 이름의 파일만 Download에 넣고 해시를 대조한다. 시스템 문서 선택창에서 뒤로 가기와 정확한 이름의 항목을 누르고 종료 시 추가한 파일을 제거한다. 처음에는 미리보기 버튼도 부분 일치해 자동화가 입력 전에 중단됐다. 이름 전체를 비교하게 고쳤다.
- iOS의 별도 제공 앱 SpinonFiles에만 파일 공유를 켜고 두 파일을 넣었다. 시스템 창에서 idb가 앱 이름만 관찰해 picker 메시지마다 화면을 확인하고 전용 소켓에서 좌표로 직접 눌렀다. 첫 요청은 닫기, 다음은 둘러보기 → 나의 iPhone → SpinonFiles → big, 마지막은 sample이다. [Vite](vite/ios-files-big.png)와 [Rspack](rspack/ios-files-sample.png)의 파일 화면과 앱 복귀 결과를 저장했다. 수집기는 앱 결과를 자동 대조하고 제공 앱을 삭제한다.
- 별도 기기 세트 두 곳에서 같은 iOS 버전의 파일 선택이 [누르기 전](initial/ios-before.png)과 [후](initial/ios-after.png)에 그대로 머물렀다. 시스템 로그에 파일 제공자 항목을 얻지 못했다는 메시지가 있었다. 직접 닫아 [취소](initial/ios-big.json)로 기록했다. 복사 모드와 여러 항목 선택으로 바꿔도 재현돼 두 변경은 되돌렸다. 기본 기기 경로의 새 시뮬레이터에서는 단일 항목을 연 별도 Vite 실행 한 번과 위 두 실행이 통과했다. 경로만이 원인인지, 실기기나 타사 제공자에서 재현되는지는 확인하지 못했다.
