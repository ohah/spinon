# C20 · 입력의 필수 표시와 형제 스타일

2026-12-31 KST · 0.1.0-draft · [구현 전 기준](../../../../plan/c20-required.md) · [사용 예](../../../api/html-observations.md#필수-입력과-선택-입력) · [재검사](../../../../packages/cli/scripts/required/verify.mjs)

## 브라우저에서 확인한 경계

[Chrome 159의 기록](chrome.json)은 agent-browser로 연 표준 모드 문서에서 얻었다. [기준 수집기](../../../../packages/cli/scripts/required/reference.mjs)가 입력의 종류와 태그, 비활성·읽기 전용, 다른 이름공간, 라디오 그룹을 포함해 72개 행을 기록한다. 각 문자열은 왼쪽부터 :required, :optional, [required]에 해당하면 1, 아니면 0이다.

- 일반 텍스트 입력에서 속성이 없을 때 010, 문자열 false를 지정했을 때 101, 제거했을 때 010, 빈 문자열을 지정했을 때 101이었다. disabled와 readonly를 붙여도 같다.
- button과 type이 hidden인 input은 속성을 붙이면 011이다. div와 다른 이름공간의 input은 001이다. 같은 이름의 라디오 두 개 중 첫 번째에만 속성이 있으면 첫 번째는 101, 두 번째는 010이다.
- 변경 전 ad751de23에서 기준과 대조한 [Rust 검사](../../../../crates/spinon-style/src/stylo_dom/tests/required.rs)는 첫 button의 010 대신 000을 얻었다. 세 프레임워크의 필수 입력 검사는 모두 input.required 속성을 거부했다. 수정 후 같은 검사와 빈 속성, 잘못된 타입의 대조를 통과했다.

[런타임 배치 검사](../../../../crates/spinon-runtime/src/session/ua_cascade/partial_layout_tests/required.rs)는 렌더러 소유의 입력을 사용한다. 최초 검사에서 문서 소유자의 쓰기 요청이 거부됐다. 이 요청이 문서를 바꾸지 않는지 확인한 뒤 렌더러를 통해 필수 속성을 변경하도록 고쳤다. 속성 없음, 문자열 false, 속성 제거, 빈 값, 다시 제거의 순서로 형제 폭은 40, 72, 40, 72, 40px였다. 매 단계에서 문서 조회와 새로 계산한 배치를 대조했다.

## 앱 대조

React·Vue·Svelte 앱을 Vite와 Rspack으로 각각 만들었다. 웹은 Headless Chrome 159, 모바일은 Android 17 AVD와 iOS 26.2 Simulator에서 실행했다. macOS 26.5.1 arm64, Node 24.20.0, Bun 1.4.2, Rust 1.100.0을 사용했다. 모바일은 release에서 opt-level 1, panic abort, 증분 빌드 해제를 사용했다. 앱별 build.json에는 입력 파일·산출물의 지문과 화면 배율, 언어 및 기기 정보가 있다.

Next를 누를 때마다 변경 직전의 입력을 읽는다. [조회 코드](../../../../packages/cli/scripts/required/trace.js)는 같은 노드가 유지되는지, 프로퍼티와 속성, matches, closest, 문서의 첫 결과와 전체 결과, 뒤따르는 형제가 일치하는지 검사한다. 다음 화면의 State 문구에 직전 판정을 기록한다. Rule과 Edit의 배경은 현재 상태를 표시한다.

| 단계 | 직전 판정 | 현재 상태 | Rule | Edit |
| --- | --- | --- | --- | --- |
| ready | 없음 | 선택 | 청록 | 파랑 |
| needed | 010 | 필수 | 주황 | 초록 |
| locked | 101 | 필수·읽기 전용 | 주황 | 노랑 |
| disabled | 101 | 필수·비활성 | 주황 | 분홍 |
| restored | 101 | 선택 | 청록 | 파랑 |
| done | 010 | 선택 | 청록 | 파랑 |

각 화면의 문구, 입력값 7과 활성 여부, 버튼과 입력 역할, 두 배경에서 각각 아홉 점을 대조한다. [설치 파일 검사](../../../../packages/cli/scripts/editor-input/payload.mjs)는 앱 코드와 HTML이 설치 파일에 각각 한 번만 들어 있는지 확인한다. [기록한 지문](payload.json)으로 두 모바일의 앱 코드가 같은지, 여섯 Android 앱의 편집기 코드가 같은지도 확인한다.

## 재현

새 수집은 [전용 가상 기기 설정](../../../../tools/ci/README.md#ota-한도와-복구)을 사용한다. 원본과 기록용 상위 폴더를 따로 만든다. 세 프레임워크와 두 번들러의 모든 조합을 실행한다. 웹 앱은 수집을 마치거나 오류가 나면 해당 세션을 닫는다.

```sh
node packages/cli/scripts/required/reference.mjs "$RECORD/chrome.json"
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
      node packages/cli/scripts/required/collect.mjs "$BUILD/$name" "$RECORD/$name" "$framework" "$bundler" "$platform" "$@"
    done
  done
done
node packages/cli/scripts/editor-input/payload.mjs "$RECORD" --required "$BUILD"/*-android/out "$BUILD"/*-ios/out
node packages/cli/scripts/required/verify.mjs "$RECORD"
```

저장소에 있는 결과만 대조하려면 마지막 명령에서 RECORD에 이 폴더를 지정한다. 문서 앱은 한 줄 텍스트 입력으로 확인했다. 다른 입력 종류의 OS 편집기, 폼 제출과 유효성 안내, 실기기 보조 기술은 포함하지 않았다.
