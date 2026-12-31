# Vue 문서 어댑터

**제안 0.1.0-draft** · X04 · 비공개 패키지 @spinon/vue · 첫 공개 지원 버전 미정

[어댑터](../../packages/vue/src/document.mjs)는 Vue 3.5.48의 createRenderer를 사용한다. [공통 문서 명령](../../packages/renderer/src/document.mjs)을 모바일 V8 세션의 소유자 스레드에서 Rust에 보낸다. 웹에서는 Vue 자체 브라우저 렌더러를 사용한다.

## 최소 예제

빈 문서가 있는 스피논 V8 세션에서 다음 모듈을 번들로 실행한다. 버튼에 세션 클릭을 전달하면 0이 1로 바뀐다.

```js
import { h, ref } from '@vue/runtime-core'
import { createDocumentRoot } from '@spinon/vue'

const root = createDocumentRoot()
root.mount({
  setup() {
    const n = ref(0)
    return () => h('button', { onClick: () => n.value++ }, String(n.value))
  }
})
```

## 소유권과 입력

- createDocumentRoot(host = globalThis.spinon)는 빈 문서 하나를, createAppRoot(host = globalThis.spinon)는 기존 html 아래 body의 빈 main#app을 사용한다. 셸이 맞지 않으면 TypeError다. 두 함수 모두 세션에서 렌더러 권한을 한 번 얻는다. React 루트와 함께 소유하지 않는다.
- root.mount(component, props?)는 Vue 컴포넌트와 선택적 속성 객체를 받아 첫 문서를 동기 반영한다. 사용 중 재마운트는 오류다. root.unmount()는 컴포넌트와 처리기를 해제하고 셸은 보존한다. 정상 해제 뒤 다른 컴포넌트를 마운트할 수 있다. 호스트를 닫기 전에 해제한다.
- root.flush()는 현재 Vue 갱신과 문서 전송을 기다리는 Promise다. 별도 취소는 없다. root.inspect()는 성공한 묶음 수 commits, 문서와 렌더 트리 번호의 문자열 쌍 revision 또는 첫 발행 전 null, 입력 대상 번호 배열 targets와 오류 여부 failed를 반환한다. 명령을 거절하면 이전 문서와 번호를 보존하고 입력을 막는다. 동기 오류는 mount에서, 갱신 중 거절은 flush에서 확인한다. 실패한 루트는 새 세션이 필요하다.
- div, button, span, p, input, img, a, ul, li와 텍스트를 한 루트 아래 둔다. 문자열 id, class, aria-label, input의 type·value·placeholder, img의 src·alt, a의 href를 받는다. button·input의 disabled와 [input의 required](html-observations.md#필수-입력과-선택-입력)는 불리언이나 빈 문자열이다. null과 undefined는 제거한다. input·img는 자식을 허용하지 않는다. 주석과 빈 텍스트는 순서 제어에만 쓴다. 지원하지 않는 요소·속성·값과 다중 요소 루트를 거부한다.
- input의 @focus와 @blur는 [한 줄 입력의 포커스 이동](html-observations.md#한-줄-입력의-포커스)을 받는다. 읽기 전용에서도 동작한다.
- button·a의 @click은 [승인한 활성화의 Event](../internal/0144-button-click.md#내부-링크와-처리기-인자)를 받는다. 숫자 ID만 전달한 호출에는 인자가 없다. input의 @input은 [편집 이벤트](html-observations.md#편집-중인-입력과-이벤트)를 받는다. 처리 중 target과 currentTarget은 편집 중인 입력을 가리킨다. 비활성·분리된 대상은 무시한다. 처리기만 바꾸면 문서 번호를 유지한다. 플랫폼 기본 동작과 포커스, 접근성 서비스 전체는 검증하지 않았다.

## 범위와 이력

2026-12-28 · Vue의 :style 객체로 CSS 변수를 지정하고 제거한다. div의 정수 높이는 모바일 전용 표현이다. 웹과 모바일에 공통인 변수 값에는 단위를 적은 문자열을 권한다. [사용법과 오류](cli.md#앱-상태와-css-변수) · [실행 기록](../internal/evidence/u02-dynamic-style-2026-12-28/README.md)

[브라우저와 두 가상 기기 비교](../internal/evidence/x04-vue-2026-12-28/README.md)는 Vite 8.3.1로 [템플릿](../../packages/vue/fixture/view.html)을 미리 컴파일했다. Chrome은 분리된 버튼 객체에 직접 click()을 호출해도 함수를 실행한다. 스피논은 [제거한 노드의 입력 정책](../0002-ui-tree-events.md#이벤트)을 따른다. [CLI의 Vue 프로젝트](cli.md#vue와-svelte-프로젝트)에서 script setup과 template으로 만든 [GPU 앱 입력](../internal/evidence/x16-frameworks-2026-12-28/README.md)을 확인했다. [Rspack 2.2.7 실행](../internal/evidence/x03-frameworks-2026-12-28/README.md)도 같은 입력을 사용했다. SFC 전체와 실기기 입력은 미검증이다. 기존 공개 버전과 이전 절차는 없다.
