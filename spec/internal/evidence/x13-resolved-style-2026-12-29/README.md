# X13 · 선택한 요소의 CSS 값 비교

2026-12-29 · [계획](../../../../plan/x13-resolved-style.md) · [범위](../../0113-document-inspect.md#요소별-css-값) · [실행기](../../../../packages/cli/scripts/check-rules.mjs)

macOS ARM64, Rust 1.100.0, Node 24.20.0, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7. 웹은 HeadlessChrome 159, Android는 17 API 37.1 ARM64 AVD, iOS는 26.2 iPhone 17 Pro Simulator다. 앱 안의 문단을 눌러 선택하고 CSS를 교체한 다음 이전 변경 번호 거부와 새 선택을 검사했다. 두 번들러의 여섯 앱, 열두 장면에서 선택·노드 번호별 CLI와 MCP를 대조했다.

- 첫 실행에서는 웹과 모바일의 상자 크기가 같았지만 모바일의 visibility와 z-index가 null이었다. [수정 전 Android](before/vite/android-1.json)와 [수정 전 iOS](before/vite/ios-1.json)처럼 기존 조사 자료의 두 칸이 비어 있었다. [스타일 계산](../../../../crates/spinon-style/src/stylo_dom/cascade/incremental/element.rs)에서 문서 프로필도 두 값을 보관한다. 기본값과 상속 및 음수를 Rust에서 검사한다.
- 수정 후 [최초 CSS](vite/before.css)에서 테두리 상자 240×80, 내용 196×52, [변경 뒤](vite/after.css) 테두리 상자 200×88, 내용 176×64다. [Chrome 기준](vite/web-1.json)과 [Android](vite/android-1.json)·[iOS](vite/ios-1.json)의 CSS 문자열 30개가 동일하다. 사방 값, 내용과 테두리의 크기, 이전 변경 번호 거부와 캡처 파일을 함께 검사한다. 화면의 픽셀 일치, 실기기와 합성 시간은 검증 범위 밖이다.

저장된 결과를 다시 비교하려면 저장소 루트에서 실행한다.

```sh
node packages/cli/scripts/verify-resolved-style.mjs spec/internal/evidence/x13-resolved-style-2026-12-29 --before
```

새 실행은 전용 Android 에뮬레이터와 iOS Simulator, idb, agent-browser를 갖춘 환경에서 한다. 각 출력 폴더는 새 위치를 사용한다.

```sh
for b in vite rspack; do
  node packages/cli/scripts/check-rules.mjs "$OUT/$b" "$ANDROID" "$IOS" "$IDB_SOCKET" "$b" --styles
done
node packages/cli/scripts/verify-resolved-style.mjs "$OUT"
```
