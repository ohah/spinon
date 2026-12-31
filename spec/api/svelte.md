# Svelte 문서 어댑터

**제안 0.1.0-draft** · X05 · 비공개 패키지 @spinon/svelte · 첫 공개 지원 버전 미정

[진입점](../../packages/svelte/src/document.mjs)과 [사용자 렌더러](../../packages/svelte/src/renderer.mjs)는 Svelte 5.63.0을 사용한다. Vite 8.3.1의 [빌드 예제](../../packages/svelte/fixture/verify.mjs)는 모바일 컴파일 시 generate 옵션을 client로, experimental.customRenderer를 @spinon/svelte/renderer로 지정한다. 같은 렌더러 인스턴스와 클라이언트 모듈을 사용한다. 웹에서는 기본 DOM으로 컴파일한다.

## 사용 예제

App.svelte에 아래 컴포넌트를 넣고 위 설정으로 변환한다.

```svelte
<script>
  let count = $state(0)
</script>
<button onclick={() => count++}>확인 {count}</button>
```

빈 문서가 있는 스피논 V8 세션에서 다음 모듈을 실행한다. 버튼 클릭을 전달하면 확인 0이 확인 1로 바뀐다.

```js
import { createDocumentRoot } from '@spinon/svelte'
import App from './App.svelte'

const root = createDocumentRoot()
root.mount(App)
```

## 입력과 수명

- createDocumentRoot(host = globalThis.spinon)는 빈 문서에서 한 번, createAppRoot(host = globalThis.spinon)는 html 아래 body의 기존 빈 main#app에서 한 번 호출한다. 렌더러 권한과 입력 경로를 해당 루트가 소유한다. 셸이 맞지 않으면 TypeError다.
- root.mount(component, props = {})는 컴파일한 컴포넌트와 속성 객체를 받아 초기 화면의 문서 변경을 동기 반영하고 컴포넌트의 내보낸 함수를 가진 객체를 반환한다. 마운트 중이거나 기존 루트 해제가 끝나지 않으면 오류다. root.flush()로 현재 반응형 변경과 명령 반영을 기다린다. root.unmount()는 종료 전환 없이 제거하고 Promise를 반환한다. 완료 후 재마운트할 수 있다. 명시적 갱신 취소는 없다. 실행과 입력은 같은 JS 세션의 소유 스레드에서 처리한다.
- root.inspect()는 성공한 묶음 수 commits, 문서와 렌더 트리 번호의 문자열 쌍 revision 또는 첫 발행 전 null, 처리기가 있는 노드 번호 targets와 오류 여부 failed를 반환한다. [공통 명령 생성기](../../packages/renderer/src/document.mjs)는 Rust가 승인한 뒤에만 처리기를 갱신한다. 묶음 거절은 동기 호출 또는 flush에서 확인한다. 이전 문서와 번호를 유지하고 입력을 막는다. 실패 후에는 새 세션이 필요하다.
- 한 루트 아래 div·button·span·p·input·img·a·ul·li와 문자열을 허용한다. 주석과 빈 문자열은 배치 기준으로만 보관한다. id, class, aria-label, input의 type·value·placeholder, img의 src·alt, a의 href는 문자열이다. button·input의 disabled와 [input의 required](html-observations.md#필수-입력과-선택-입력)는 불리언 또는 빈 문자열이다. null과 undefined는 제거한다. input·img의 자식과 여러 루트, 다른 이름과 잘못된 값은 거부한다.
- input의 onfocus와 onblur는 [한 줄 입력의 포커스 이동](html-observations.md#한-줄-입력의-포커스)을 받는다. 읽기 전용에서도 동작한다.
- button·a의 onclick은 [승인한 활성화의 Event](../internal/0144-button-click.md#내부-링크와-처리기-인자)를 받는다. 숫자 ID만 전달한 호출에는 인자가 없다. input의 oninput은 [편집 이벤트](html-observations.md#편집-중인-입력과-이벤트)를 받는다. 처리 중 target과 currentTarget은 편집 중인 입력을 가리킨다. 분리됐거나 비활성인 대상은 무시한다. 캡처와 다른 이벤트는 거부한다. 플랫폼 기본 동작, 접근성 서비스 전체, 전환 효과와 임의 HTML은 지원 범위 밖이다.

## 첫 문서와 onMount

2026-12-29 · 0.1.0-draft · [모바일 구현](../../packages/svelte/src/document.mjs) · [조회 순서와 링크 입력](../internal/evidence/j12-routed-click-2026-12-29/README.md)

동기 마운트에서 첫 문서와 처리기를 등록한 뒤 [onMount](https://svelte.dev/docs/svelte/lifecycle-hooks#onMount)를 실행한다. 콜백에서 document.getElementById('visit')로 방금 붙인 링크를 찾을 수 있다. 콜백이 반응형 텍스트를 바꾸면 후속 변경 묶음이 생길 수 있다. 첫 묶음을 거절하면 마운트한 컴포넌트를 해제하고 예약된 효과를 실행하지 않는다. mount와 flush는 최초 오류를 전달한다. 이 순서는 GPU 제출이나 실제 표시를 보장하지 않는다.

## 범위와 이력

2026-12-28 · 요소마다 style:--ink 같은 지시자 하나로 변수를 지정한다. 여러 선언과 임의의 CSS 텍스트는 거부한다. [사용법과 오류](cli.md#앱-상태와-css-변수) · [실행 기록](../internal/evidence/u02-dynamic-style-2026-12-28/README.md)

[개발·프로덕션 비교](../internal/evidence/x05-svelte-2026-12-28/README.md)는 Chrome과 두 가상 기기의 컴파일 결과를 대조했다. [CLI 프로젝트](cli.md#vue와-svelte-프로젝트)의 [GPU 앱 입력](../internal/evidence/x16-frameworks-2026-12-28/README.md)을 확인했다. [Rspack 2.2.7 실행](../internal/evidence/x03-frameworks-2026-12-28/README.md)을 확인했다. SvelteKit, SSR, hydration과 실기기 화면 입력은 미검증이다. 실험적 컴파일러 설정이 바뀌면 다시 검증한다. 기존 공개 버전과 이전 절차는 없다.
