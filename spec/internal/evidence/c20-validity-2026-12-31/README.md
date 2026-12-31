# C20 · 필수 입력을 검사할 때 값과 이벤트의 변화

2026-12-31 KST · 0.1.0-draft · [사전 판정](../../../../plan/c20-validity.md) · [앱 예제](../../../api/html-observations.md#한-줄-입력의-유효성) · [판정 코드](../../../../packages/cli/scripts/validity/verify.mjs)

## 브라우저와 구현 전 결과

[기준 수집기](../../../../packages/cli/scripts/validity/reference.mjs)는 agent-browser의 전용 Chrome 세션에서 같은 입력과 처음 읽은 상태 객체를 재사용한다. [Chrome 159의 27개 행](chrome.json)은 왼쪽부터 willValidate, valueMissing, valid, :valid, :invalid, checkValidity(), :required, 상태 객체 동일성의 참을 1로 기록했다.

- 빈 필수 입력은 11001011이었다. 글자 7, 공백 한 칸, 숫자 0, 이모지에서는 10110111로 바뀌었다. 개행만 대입하면 11001011로 돌아왔다.
- 비활성 fieldset의 입력은 00100111이었고 첫 legend 아래로 옮기면 11001011이었다. datalist 안에서는 01000111이었다. 값이 빠졌어도 검사 대상에서 제외됐다.
- invalid 이벤트를 받은 처리기에서 취소하고 값을 채우면 첫 검사는 거짓, 두 번째 검사는 참이었다. 부모 캡처와 대상의 두 처리기가 차례로 호출됐고 마지막 처리기에서만 defaultPrevented가 참이었다.
- 변경 전 1b041f4c6의 [Rust 문서 검사](../../../../crates/spinon-runtime/src/host/document/query/editability_tests.rs)에서 빈 필수 입력 두 개가 :invalid 조회에 나타나지 않았다. [V8에 넣을 코드의 단위 검사](../../../../examples/bootstrap/validity.test.ts)도 속성 설명자와 checkValidity 메서드가 없어 실패했다.

[문서 조회 검사](../../../../crates/spinon-runtime/src/host/document/query/validity_tests.rs)는 Chrome의 행에서 검사 대상, 값 누락과 세 선택자 결과를 비교한다. 한글 조합 중 임시 값과 다른 입력, 값이 확정되지 않고 사라지는 경우도 구분한다. [형제 배치 검사](../../../../crates/spinon-runtime/src/session/ua_cascade/partial_layout_tests/validity.rs)는 11번의 속성 변경 후 너비 40px, 72px와 검사 제외 시 10px를 확인하고 이전 계산을 사용한 배치와 매번 새로 계산한 결과를 대조한다.

## 앱에서 입력하고 지우기

macOS 26.5.1 arm64, Node 24.20.0, Bun 1.4.2, Rust 1.100.0에서 실행했다. React·Vue·Svelte를 Vite와 Rspack으로 각각 빌드했다. 웹은 Headless Chrome 159, Android는 Android 17 ARM64 AVD, iOS는 iOS 26.2 Simulator다. 모바일은 증분 빌드를 끄고 release에서 opt-level 1과 panic abort를 적용했다. 언어와 배율, 화면 크기와 빌드 입력은 각 앱의 build.json에 있다.

[앱 관찰 코드](../../../../packages/cli/scripts/validity/trace.js)는 검사할 때마다 같은 입력과 상태 객체인지, 값과 선택자, 조회 목록과 뒤따르는 형제가 일치하는지 확인한다. 첫 버튼을 누를 때 별도로 만든 입력에서 검사 중 값을 채워 두 번의 결과도 대조한다. State의 여섯 숫자는 앞에서 설명한 Chrome 행의 처음 여섯 칸이다. CT는 취소할 수 있는 신뢰된 invalid가 부모 캡처와 대상에서 한 번씩 전달되고 대상에서 취소됐다는 뜻이다.

| 단계 | 관찰 시점 | State의 기록 | Rule 색 | Edit 색 |
| --- | --- | --- | --- | --- |
| ready | 첫 화면 | - | 초록 | 파랑 |
| needed | 필수로 바꾸기 직전 | 101101- | 빨강 | 주황 |
| typed | 7을 입력한 처리기 안 | 101101- | 초록 | 주황 |
| erased | 한 글자를 지운 처리기 안 | 110010CT | 빨강 | 주황 |
| locked | 읽기 전용으로 바꾸기 직전 | 110010CT | 회색 | 노랑 |
| disabled | 비활성으로 바꾸기 직전 | 001001- | 회색 | 분홍 |
| restored | 편집을 복구하기 직전 | 001001- | 빨강 | 주황 |
| optional | 필수를 해제하기 직전 | 110010CT | 초록 | 파랑 |
| done | 선택 입력을 다시 검사 | 101101- | 초록 | 파랑 |

[수집기](../../../../packages/cli/scripts/validity/collect.mjs)는 입력란을 실제로 누른 뒤 웹의 문자 삽입과 Backspace, Android input text와 키 67, iOS idb의 문자 입력과 키 42를 사용한다. 162개 화면에서 값과 활성 여부, 관찰 문구, 두 영역에서 각각 아홉 점의 RGBA를 확인한다. [모바일 실행 파일 12개](payload.json)에는 앱 코드와 셸이 한 번씩 포함된다. 웹과 모바일의 앱 코드는 별도로 대조하고 두 모바일의 앱 코드는 같은 조합끼리 일치해야 한다.

## 재현

[가상 기기 설정](../../../../tools/ci/README.md#ota-한도와-복구)을 사용한다. BUILD와 RECORD는 각각 비어 있는 별도 폴더로 지정한다. 새 수집에서는 웹을 실행한 세션을 매번 닫는다. 저장된 기록만 검사할 때는 마지막 명령의 RECORD를 이 폴더로 바꾼다.

```sh
node packages/cli/scripts/validity/reference.mjs "$RECORD/chrome.json"
for framework in react vue svelte
do
  for bundler in vite rspack
  do
    for platform in web android ios
    do
      name="$framework-$bundler-$platform"
      case "$platform" in
        web) set -- ;;
        android) set -- "$ANDROID" ;;
        ios) set -- "$IOS" "$IDB_SOCKET" ;;
      esac
      node packages/cli/scripts/validity/collect.mjs "$BUILD/$name" "$RECORD/$name" "$framework" "$bundler" "$platform" "$@"
    done
  done
done
node packages/cli/scripts/editor-input/payload.mjs "$RECORD" --validity "$BUILD"/*-android/out "$BUILD"/*-ios/out
node packages/cli/scripts/validity/verify.mjs "$RECORD"
```

실제 앱에서 입력한 값은 숫자 한 글자다. 한글 조합은 Rust 검사로만 대조했다. 다른 조건의 유효성, 자동 제출과 OS 안내창, 실기기 키보드와 화면 읽기 동작은 별도 검증이 필요하다.
