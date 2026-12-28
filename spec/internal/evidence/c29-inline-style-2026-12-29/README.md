# 인라인 스타일 비교 기록

2026-12-29 · 0.1.0-draft · [구현 전 기준](../../../../plan/c29-inline-style.md) · [제약과 오류](../../0153-inline-style.md)

## 같은 참조에서 변경과 복원

[입력](../../../../packages/cli/scripts/dom/inline.js) 앞의 23행은 분리된 두 요소로 검사한다. 우선순위·잘못된 단일 값·제거·사용자 속성·수신자·인수 변환 중 다른 변경·8,192자 값이 포함된다. 뒤의 네 행은 [React 앱](../../../../packages/cli/scripts/dom/inline.jsx)에서 같은 요소와 선언 참조를 계속 사용한다. 렌더러가 바꾼 인라인 높이, 계산값, 경계 상자가 44 → 68 → 44 CSS px로 함께 바뀌었다. 계산 스타일 쓰기를 거부했고 모바일은 렌더러 소유 요소의 쓰기도 거부했다.

- Vite와 Rspack 각 웹, Android 17 API 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator의 프로덕션 앱에서 검사 버튼을 두 번씩 눌렀다. 입력 27행을 앱마다 2회 모두 대조했다. 두 번들러 폴더에 배율 1, 2.625, 3의 Headless Chrome 159 표준 모드 기준, 입력·빌드 해시, 시작과 두 번의 결과별 화면·접근성 기록을 넣었다. 캡처는 실행 상태를 남긴다. 픽셀 오차나 실기기 성능은 판정하지 않는다.
- [첫 iOS 세션](initial/ios-differences.log)의 네 행은 [최초 Chrome 결과](initial/chrome.json)와 달랐다. 잘못된 우선순위에서 빈 값으로 기존 선언을 지우지 않게 하고 전체 대입과 개별 편집의 선언 순서를 구분했다. margin 제거 반환값과 숫자 위치의 Reflect.set 결과도 수정했다. [같은 23행의 재실행](ios-declarations.log)과 여섯 앱의 Chrome 기준을 함께 검사한다.
- [작성자 경계 입력](../../../../spikes/js-compat/inline-style.js)은 처음에 [BigInt 직렬화로 중단](initial/ios-bigint.log)됐다. 변경 번호를 문자열로 비교한 뒤 렌더러 쓰기 네 건, 길이 초과 두 건, Symbol 변환 오류 한 건에서 값과 문서·표시 변경 번호를 보존하고 다음 편집을 허용함을 확인했다. [Android](android-owner.log) · [iOS](ios-owner.log) · [실행 파일과 V8 설정의 SHA-256](binaries.sha256)

## 재현

저장소 루트에서 저장된 원본과 초기 실패의 차이, 두 번들러의 기준·입력 해시·각 실행 결과를 검사한다.

```sh
node spec/internal/evidence/c29-inline-style-2026-12-29/check.mjs
```

[검사 도구](../../../../packages/cli/scripts/check-dom.mjs)에서 두 모바일과 브라우저를 사용할 수 있는 환경에 새 출력 폴더를 지정한다. 전용 Simulator의 SPINON_SIM_DEVICE_SET과 해당 IDB_SOCKET, avd와 sim 식별자, 고정 V8 빌드와 도구를 사용한다.

```sh
mkdir "$out"
for bundler in vite rspack; do
  node packages/cli/scripts/check-dom.mjs "$out/$bundler" "$avd" "$sim" "$IDB_SOCKET" "$bundler" inline
done
node packages/cli/scripts/verify-dom.mjs "$out" inline
```

별도 세션은 두 ARM64 대상의 spinon-ffi 릴리스 정적 라이브러리로 [build-engine.sh](../../../../spikes/js-compat/build-engine.sh)에 새 출력 폴더와 Cargo 대상 폴더를 전달해 만든다. 각 기기에서 해당 session 실행 파일에 `--browser-apis`와 위 작성자 경계 입력의 경로를 전달한다. 출력은 성공 시 `browser_apis=matched`다. 기존 layout 입력 17행도 같은 변경에서 여섯 앱 모두 두 번 대조했다. 전체 CSS 문법과 스타일시트 변경, 강제 동기 배치 및 래퍼 수집 이후의 선언 순서는 이 검사에 포함하지 않는다.
