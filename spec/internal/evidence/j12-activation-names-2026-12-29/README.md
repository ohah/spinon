# J12 · 링크 처리기 변경 후의 버튼 접근성

2026-12-29 · 0.1.0-draft · [사전 판정](../../../../plan/j12-routed-click.md#접근성-이름과-활성화) · [기존 일곱 단계](../s08-button-name-2026-12-28/README.md) · [현재 수집기](../../../../packages/cli/scripts/button-name/check.mjs)

[UIKit 실행 도구](../../../../packages/cli/scripts/activation/check.mjs)가 링크와 버튼의 이벤트를 확인하면서 입력 파일 지문이 바뀌었다. 보관된 두 metadata.json의 정확한 지문에만 이전 도구 지문을 적용했다. 새 기록에는 현재 도구와 소스를 대조한다. 두 번들러에서 React 앱을 다시 만들고 Chrome 159, Android 17 API 37 ARM64 AVD, iOS 26.2 Simulator의 일곱 단계씩 총 42단계를 수집했다.

- [웹](vite/focus.json)은 Tab으로 Continue 버튼에 포커스를 주고 Enter로 한 번 실행했다. [숨긴 단계](rspack/1.txt)와 [이름이 없는 단계](vite/5.txt)를 구별했다.
- [Android Vite](vite/observation.txt)와 [Rspack](rspack/observation.txt)은 첫 버튼의 ACTION_CLICK 한 번만 수락했다. 숨기거나 제거한 뒤 이전 대상을 다시 실행하지 않았다. 두 실행의 최초 조회와 후속 세 차례에서 이름이 일치했다. [이전 최초 조회의 불일치](../s08-button-name-2026-12-28/README.md#조회-시점)는 별도 기록으로 남긴다.
- [UIKit Vite](vite/ios.json)와 [Rspack](rspack/ios.json)은 첫 accessibilityActivate만 수락했다. 숨긴 버튼과 제거된 버튼은 거부했고 이름 변경 뒤에도 호출 누계가 1이었다. 실제 보조 기술의 발화와 물리 기기는 검증하지 않았다.

```sh
for b in vite rspack
do
  node packages/cli/scripts/button-name/check.mjs spec/internal/evidence/j12-activation-names-2026-12-29/"$b" --verify
done
```
