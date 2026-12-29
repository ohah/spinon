# S08 · 웹 문서 앱에서 누른 버튼이 사라지는 경우

2026-12-29 · 0.1.0-draft · [계획](../../../../plan/s08-button-taps.md) · [설정](../../../api/cli.md#웹-문서-앱의-터치-대상) · [터치 처리](../../../api/platform.md#웹-터치-중-버튼-교체)

## 변경 전후의 호출 수

macOS arm64의 Chrome 159.0.8154.113에서 CDP로 실제 접촉을 전달했다. React 앱은 d62e5e671의 [원본](../../../../packages/cli/scripts/gesture/App.jsx)을 그대로 썼다. Vue와 Svelte에서는 같은 주기와 조건으로 버튼을 교체한다. 각 빌드에서 팬 취소와 두 손가락 입력을 먼저 확인했다. 새 페이지에서 처음 탭한 뒤 50 ms마다 버튼이 바뀌는 중에 180 ms 동안 누른다. 마지막 버튼에서 다시 탭하고 핸들러가 사라진 다음 한 번 더 탭한다.

| 문서 앱 | Vite 8.3.1 | Rspack 2.2.7 | 처음 / 교체 중 / 최종 / 핸들러 제거 뒤 |
| --- | --- | --- | --- |
| React 변경 전 | [7단계](before/vite/web.json) | [7단계](before/rspack/web.json) | 1 / 1 / 1 / 0 |
| React 기본 | [7단계](after/vite/web.json) | [7단계](after/rspack/web.json) | 1 / 0 / 1 / 0 |
| React browser | [7단계](browser/vite/web.json) | [7단계](browser/rspack/web.json) | 1 / 1 / 1 / 0 |
| Vue 기본 | [7단계](vue/vite/web.json) | [7단계](vue/rspack/web.json) | 1 / 0 / 1 / 0 |
| Svelte 기본 | [7단계](svelte/vite/web.json) | [7단계](svelte/rspack/web.json) | 1 / 0 / 1 / 0 |

두 번들러 모두 변경 전 React와 browser 설정의 번들, 소스맵과 HTML 지문이 일치했다. same-button을 명시한 빌드는 기본값과 일치했다. [수동 등록 대조](../s08-web-touch-2026-12-28/README.md)는 브라우저 설정에서 과거 앱의 등록·해제 순서와 산출물을 다시 확인한다.

## 개발 서버와 판정 경계

[개발 서버 수집기](../../../../packages/cli/scripts/guard/dev.mjs)는 전용 agent-browser 세션에서 React 앱을 열고 탭마다 접촉을 시작한 버튼 객체를 기억한다. 일반 탭에서는 객체가 유지됐고, 두 번째 접촉을 마치기 전에 다른 객체가 됐다. 두 번들러의 단일·청크 모드에서 각각 [기본값](dev/vite-single-default.json)과 [browser 설정](dev/rspack-chunks-browser.json)을 비교했다. 8회 모두 신뢰된 터치에서 처음 버튼은 한 번 실행했다. 교체 중에는 기본값에서 0회, browser에서 1회 실행했다.

[재검사](../../../../packages/cli/scripts/guard/document.mjs)는 빌드와 지문, 입력과 화면 70단계, 개발 서버의 접촉 16건을 검사한다. 별도 사본의 호출 수, 대상 순서, 신뢰 여부, 파일 지문, 교체 여부 등 10건을 변경해 각각 거부와 원본 복원 뒤의 성공을 확인했다. 실기기, 다른 브라우저와 전체 화면의 표시 시각은 이 자료로 판정하지 않는다.

```sh
node packages/cli/scripts/guard/document.mjs spec/internal/evidence/s08-button-taps-2026-12-29 --verify
```

새 기록은 별도 작업 디렉터리에서 만든다. before, after, browser, vue, svelte 아래 번들러별로 app 폴더를 준비하고 build로 web 폴더와 web.json을 만든다. before에는 변경 전 CLI를, browser에는 webButtonTaps가 browser인 설정을 쓴다. Vue·Svelte는 [Vue 앱](../../../../packages/cli/scripts/guard/App.vue)과 [Svelte 앱](../../../../packages/cli/scripts/guard/App.svelte), 공통 App.css를 사용한다. [접촉 수집기](../../../../packages/cli/scripts/gesture/web.mjs)에 해당 폴더, Chrome 실행 파일, 새 result 폴더를 전달한다. 저장소 루트에서 개발 서버 수집기에 같은 실행 파일과 새 dev 폴더를 전달한다. 마지막으로 재검사 명령에서 새 기록 폴더, --record, 작업 디렉터리를 지정한다. 브라우저 프로필은 기록에 포함하지 않는다.
