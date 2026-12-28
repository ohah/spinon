# SC-A11Y-001 · 접근성 이름과 한 번의 실행

2026-12-28 · 0.1.0-draft · [시나리오](../../../0009-conformance-scenarios.md) · [계획과 사전 기준](../../../../plan/s08-button-name.md) · [앱](../../../../packages/cli/scripts/button-name/App.jsx)

Vite 8.3.1과 Rspack 2.2.7로 빌드한 React 19.2.8 앱에서 각각 아래 7단계를 확인했다. 웹은 HeadlessChrome 159의 접근성 트리를 보고 Tab 포커스 후 Enter를 눌렀다. Android 17 AVD는 UiAutomation을 통해 ACTION_CLICK을 보냈다. iOS 26.2 Simulator는 뷰에 연결된 UIKit 접근성 요소를 직접 활성화했다. 두 모바일에서는 숨기기와 제거 직후에 처음 저장한 대상의 실행도 거절했다.

| 단계 | 버튼 이름 또는 상태 | 누적 호출 |
| --- | --- | --- |
| 0 | Continue | 0 |
| 1 | display:none | 1 |
| 2 | 제거 | 1 |
| 3 | Fallback | 1 |
| 4 | Space | 1 |
| 5 | 빈 이름, 버튼 하나 | 1 |
| 6 | Named | 1 |

[Android](before/android.txt)와 [iOS](before/ios.json)에서 레이블이 빈 문자열인 버튼은 본문이 있어도 사라졌다. 빈 레이블에 본문을 쓰고 이름이 없어도 버튼 역할을 유지하도록 고쳤다. 명시한 비어 있지 않은 레이블이 본문보다 우선한다.

## 조회 시점

[첫 검사](transitions/name1.txt)와 [다른 번들러](transitions/name2.txt)에서 단계 문구가 바뀌었지만 버튼이 없거나 직전 이름이 남았다. 동일 APK로 OS 조회 캐시를 비운 기록도 [Vite](transitions/name1b.txt)와 [Rspack](transitions/name2b.txt)에 보존했다. 최종 [Vite](vite/observation.txt)의 최초 조회는 1·4·5단계에서 직전 이름을 반환했고 [Rspack](rspack/observation.txt)에서는 7단계 모두 일치했다. 캐시를 유지한 250ms·500ms와 이후 캐시를 비운 시점은 두 실행 모두 일치했다. 조회 캐시와 트리 순회 중 교체의 영향을 분리하지 못했다. 전환 중 일관성은 미해결이다. 실제 보조 기술의 발화와 물리 기기는 검사하지 않았다.

## 재검사

각 폴더의 metadata.json에 입력 해시와 기기 구성을 기록했다. 웹·Android 프로덕션 빌드 결과와 iOS 검사 결과, 원본 트리와 캡처를 함께 보존한다. 새 실행에는 [웹 검사](../../../../packages/cli/scripts/button-name/web.mjs), [Android 검사](../../../../packages/cli/scripts/android-link/check.sh)의 `--button-name`, [iOS 검사](../../../../packages/cli/scripts/activation/check.mjs)의 `button --names`를 사용한다. 아래 명령은 저장한 관찰값과 검사 입력을 대조한다. 이미지 검사는 PNG 서명에 한정한다.

```sh
for bundler in vite rspack; do
  node packages/cli/scripts/button-name/check.mjs "spec/internal/evidence/s08-button-name-2026-12-28/$bundler" --verify
done
```
