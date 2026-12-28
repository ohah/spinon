# J10 · 노드 교체와 UTF-16 편집 결과

2026-12-29 · [비교 계획](../../../../plan/j10-dom-editing.md) · [동작과 한도](../../0151-dom-editing.md) · [동일한 입력](../../../../packages/cli/scripts/dom/editing.js)

macOS ARM64에서 Node 24.20.0, Bun 1.4.2, React 19.2.8, Vite 8.3.1, Rspack 2.2.7을 썼다. 웹은 HeadlessChrome 159다. Android 17 API 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator에서 고정한 모바일 V8을 사용했다. 각 조합을 CLI 프로덕션 앱으로 빌드하고 앱별로 같은 검사를 두 번 실행했다.

- [첫 24개 항목](before/node/chrome.json)에서 [변경 전 Android](before/node/android-run1.json)는 replaceChild가 없어 실패했다. 자식 교체·분할·병합을 연결해 여섯 앱에서 확인한 뒤 부분 문자열과 형 변환을 추가했다. [두 번째 Android](before/character/android-run1.json)는 CharacterData가 없었다. data를 CharacterData로 옮기고 부분 편집을 연결했다. 이전 호출의 수신자 검사는 새 속성의 실제 선언 위치를 조회하도록 고쳤다.
- [Vite 기준](vite/chrome.json)과 [Rspack 기준](rspack/chrome.json)의 38행이 같다. 분리된 트리에서 잘못된 자식과 Document를 동시에 넣은 경우 NotFoundError가 먼저 발생한다. 조상을 넣으면 HierarchyRequestError다. 이모지 안의 분할은 상·하위 서로게이트를 따로 보존하며 normalize 뒤 다시 이어진다. 인수 변환 중 발생한 변경과 예외, 다음 작업에서의 부모·노드 동일성도 일치했다.

| 빌드 | 첫 검사 | 두 번째 검사 | 화면 |
| --- | --- | --- | --- |
| [vite web](vite/web-build.json) | [값](vite/web-run1.json) | [값](vite/web-run2.json) | [캡처](vite/web-run2.png) |
| [vite android](vite/android-build.json) | [값](vite/android-run1.json) | [값](vite/android-run2.json) | [캡처](vite/android-run2.png) |
| [vite ios](vite/ios-build.json) | [값](vite/ios-run1.json) | [값](vite/ios-run2.json) | [캡처](vite/ios-run2.png) |
| [rspack web](rspack/web-build.json) | [값](rspack/web-run1.json) | [값](rspack/web-run2.json) | [캡처](rspack/web-run2.png) |
| [rspack android](rspack/android-build.json) | [값](rspack/android-run1.json) | [값](rspack/android-run2.json) | [캡처](rspack/android-run2.png) |
| [rspack ios](rspack/ios-build.json) | [값](rspack/ios-run1.json) | [값](rspack/ios-run2.json) | [캡처](rspack/ios-run2.png) |

[모의 호스트 검사](../../../../examples/bootstrap/editing.test.ts)는 깊이 16,384의 중간 wrapper 생성 여부, 묶음 거절 후 등록 해제, 256·257 작업 경계, 텍스트 1,048,576단위를 확인했다. Bun 16개가 통과했다. JS 호환성 검사는 도구 디렉터리에 Vite가 없어 첫 실행이 실패했다. 해당 디렉터리에서 잠금 파일 그대로 의존성을 설치한 뒤 68개가 통과했다. 모바일 V8에서 같은 최대 깊이나 할당 실패까지 실행한 결과는 아니다.

## 재현

[비교기](../../../../packages/cli/scripts/check-dom.mjs)는 전용 기기와 SPINON_SIM_DEVICE_SET을 사용한다. 각 디렉터리의 앱 입력과 빌드 파일 지문, 접근성 또는 DOM 결과, 화면 파일은 [검사기](../../../../packages/cli/scripts/verify-dom.mjs)로 재검사한다.

```sh
node packages/cli/scripts/check-dom.mjs "$out/vite" "$avd" "$sim" "$IDB_SOCKET" vite editing
node packages/cli/scripts/check-dom.mjs "$out/rspack" "$avd" "$sim" "$IDB_SOCKET" rspack editing
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j10-dom-editing-2026-12-29 editing
bun run test:js
(cd spikes/js-compat && bun install --frozen-lockfile --ignore-scripts)
node --test spikes/js-compat/*.test.mjs spikes/js-compat/*/*.test.mjs
```
