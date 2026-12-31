# 스피논 로컬 개발 CLI

**제안 0.1.0-draft** · 첫 공식 지원 버전 미정 · 저장소의 개발 경로

`@spinon/cli`는 Node 24에서 실행한다. `create <새 경로>`는 React 19.2.8 예제를 만든다. `--project <경로>`의 기본값은 현재 디렉터리다. `build --platform web|android|ios --out <새 경로>`는 기본 Vite 8.3.1 또는 [선택한 번들러](#번들러-선택)로 현재 프로젝트를 빌드한다. `dev --platform web|android|ios`는 변경 감지와 전체 리로드를 제공한다. `doctor`는 읽기 전용 환경 확인, `devices`는 로컬 기기 목록을 제공한다. `--device <ID>`는 한 기기를 고른다. 개발용 Android ARM64 에뮬레이터와 iOS 시뮬레이터를 대상으로 한다.

결과는 `--json`일 때 한 줄에 한 JSON 객체다. [pull-url 명령을 신호로 중단](#ota-변경-파일-전송)하면 결과를 출력하지 않고 신호로 종료한다. schemaVersion, command, ok와 data 또는 error를 포함한다. 성공 0, 잘못된 인자 2, 프로젝트 3, 도구 4, 기기 5, 빌드 6, 앱 실행 7, 상태 불일치 8, 내부 오류 1로 종료한다. 대화형 진단에는 대상과 실패 원인·조치가 있어야 한다.

[analyze 명령](analysis.md)은 앱을 설치하지 않고 개발용 JS·소스맵의 파일별 크기와 시간, [문서 앱에 포함된 CSS와 PNG](analysis.md#문서-앱에-포함된-자원)의 크기를 기록한다.

모바일 문서 앱의 개발 빌드에서는 `SPINON_CLI_WEIGHTED_TASKS=1`로 [가중 순환 세션](../internal/0006-js-task-scheduler.md#가중-순환-세션)을 시험할 수 있다. 설정하지 않으면 입력 작업이 먼저 실행된다. 웹 및 배포 빌드에는 적용하지 않는다.

## 확장 모듈 바인딩

2026-12-29 추가. 문서 앱에서 `bindings --modules --project <경로> --out <새 폴더>`로 [기본 모듈과 확장의 등록 표](native-module.md#기본-모듈과-확장-등록)와 타입 선언을 생성한다. build에서 `--bindings <모듈 폴더>`를 지정하면 번들을 만들기 전에 설정과 파일을 비교한다. 생성물 누락·추가·변경과 버전 불일치는 PROJECT다.

[신뢰하는 C++ 모듈](native-module.md)을 설정한 문서 앱에 `bindings --project <경로> --out <새 폴더>`를 실행한다. 플랫폼을 선택하기 전에 한 번 실행해 native.mjs와 native.d.mts를 생성한다. JSON 결과에 모듈 이름, API 버전, 메서드 목록, 식별자와 두 파일 이름이 들어간다. 설정이나 소스가 바뀌면 바인딩과 앱을 다시 빌드한다. 기본 사전 빌드 미리보기와 서명 OTA 미리보기는 확장 모듈을 받지 않는다.

## 문서 앱의 일반 설정

`spinon.json`의 `renderer`가 `document`이면 `"storageId": "notes_1"`로 [비동기 앱 설정](settings.md)을 활성화할 수 있다. 네트워크 설정과 독립적이다. 같은 문서 앱에서 "platformEvents": true 설정으로 [앱의 활성 상태와 화면 가장자리](platform.md)를 읽는다.

## 모바일 문서 앱의 링크

**0.1.0-draft** · `spinon.json`의 renderer가 document일 때 선택 설정 `"linkScheme": "spinon-feed"`로 [앱 링크 수신](router.md#앱-링크-받기)을 등록한다. spinon- 뒤에 영문 소문자로 시작하는 1~40자의 소문자·숫자·하이픈을 허용한다. 다른 값과 카운터 앱은 PROJECT 오류다. 등록을 바꾸거나 해제한 뒤는 앱을 다시 빌드한다. 기본 설정은 등록하지 않는다. 웹 산출물에는 OS 스킴을 등록하지 않는다. 설치된 두 앱이 같은 스킴을 쓰면 어느 앱이 열릴지 보장하지 않는다.

## 외부 주소 열기

**0.1.0-draft** · 문서 앱에서만 `spinon.json`의 externalLinks로 [외부 주소 열기](router.md#외부-링크)를 활성화한다. 값을 지정하지 않으면 모바일이 OS로 주소를 넘기지 않는다. 서로 다른 주소 1~32개를 등록한다. 하나라도 잘못된 값이면 PROJECT 오류로 거절한다. 주소는 기존 64 KiB 프로젝트 설정 안에 포함해야 한다. 변경 뒤 앱을 다시 빌드한다. 네트워크 요청용 networkOrigin과 별개다.

## 모바일 문서 앱의 네트워크

`spinon.json`의 `renderer`가 `document`라면 `networkOrigin`으로 HTTPS 출처 한 개를 지정할 수 있다. 예를 들어 `"networkOrigin": "https://api.example.org"`를 설정한 뒤 build 또는 dev를 다시 실행한다. 설정을 생략하면 모바일 앱에 fetch를 설치하지 않는다. 잘못된 형식은 프로젝트 오류 3으로 거절한다. [허용되는 주소와 전송 한도](network.md)를 참고한다.

## Vue와 Svelte 프로젝트

개발용 Vite 8.3.1 또는 Rspack 2.2.7 문서 앱으로 [Vue 3.5.48](vue.md)과 [Svelte 5.63.0](svelte.md)을 사용할 수 있다. 첫 버전은 0.1.0-draft이며 기본 생성은 React다. [세 플랫폼에서 출석 기록을 실행했다](../internal/evidence/x16-frameworks-2026-12-28/README.md).

```sh
bun install --frozen-lockfile --ignore-scripts
node packages/cli/src/main.mjs create ./attendance --framework vue --json
node packages/cli/src/main.mjs build --project ./attendance --platform web --out ./web --json
node packages/cli/src/main.mjs create ./people --framework svelte --json
node packages/cli/src/main.mjs analyze --project ./people --platform ios --out ./analysis --json
node packages/cli/src/main.mjs build --project ./people --bundler rspack --platform android --out ./android --json
node packages/cli/src/main.mjs dev --project ./people --bundler rspack --platform web --json
```

- create는 새 디렉터리에 spinon.json, App.css, icon.png와 [App.vue](../../packages/cli/examples/record/App.vue) 또는 [App.svelte](../../packages/cli/examples/record/App.svelte)를 만든다. 설정은 schemaVersion 1, renderer document, framework vue 또는 svelte, entry는 해당 진입점 파일 이름이다. create와 build의 성공 결과는 framework를 포함한다.
- [빌드 구현](../../packages/cli/src/frameworks.mjs)은 App.vue에서 기본 JavaScript script setup과 template을 함께 사용한다. App.svelte는 마크업과 스크립트를 클라이언트용으로 컴파일한다. 스타일은 두 경우 모두 별도 App.css를 사용한다. 웹은 각 프레임워크의 DOM 런타임, 모바일은 공통 문서 명령과 기존 비개발 GPU 앱을 사용한다. 앱 시작 시 빈 main#app에 한 번 마운트한다.
- build는 production JS와 원본 소스맵 및 HTML을 기록한다. 모바일은 대상별 앱도 생성한다. analyze는 개발 번들과 CSS·PNG 집계를 만든다. 브라우저 전용 전역과 Node 내장 모듈의 진단 위치는 컴포넌트 스크립트의 원래 줄을 사용한다. 템플릿 내부 표현식 전체를 분석하지 않는다.
- dev는 웹과 전용 Android AVD·iOS Simulator에서 실행한다. JS와 원본 맵이 같고 App.css만 바뀌면 [스타일 교체](../internal/0114-style-reload.md)를 시도한다. 컴포넌트의 코드 변경이나 교체 실패 시 앱을 다시 시작하므로 입력과 상태가 초기화된다. 구문 오류는 이전 빌드를 유지한다. 실행 오류는 세션 로그와 원본 맵으로 조사한다. [세 플랫폼에서 실행과 복구를 확인했다](../internal/evidence/x07-frameworks-2026-12-28/README.md).
- [하위 모듈 오류](../internal/evidence/x07-nested-2026-12-28/README.md)의 CLI 이벤트는 프로젝트 기준 상대 경로와 1부터 센 행·열을 사용한다. 예제에서는 card/label.js와 card/Panel.vue 또는 card/Panel.svelte를 구분한다. 오류 화면은 검증한 마지막 파일명과 확인한 위치만 표시한다. Vue 템플릿의 구문 오류 위치는 컴파일러가 보고한 표현식 시작점일 수 있다. 생성된 템플릿 코드의 모든 실행 위치를 원본으로 되돌리지는 못한다.
- 세 명령 모두 --bundler rspack으로 전환할 수 있다. [컴포넌트 로더](../../packages/cli/src/rspack-component.cjs)는 Rspack의 입력에 같은 컴파일러를 사용한다. 파일 변경은 Vite로 감지한다. [세 플랫폼의 개발·비개발 실행](../internal/evidence/x03-frameworks-2026-12-28/README.md)을 대조했다.
- 잘못된 framework 인자나 번들러, dev --pick 또는 graph는 USAGE, 설정과 파일 불일치 및 기존 출력은 PROJECT, 잘못된 템플릿·내장 모듈·별도 스타일은 BUILD다. 기존 React 프로젝트는 설정 변경 없이 사용한다.

## 프로젝트와 예제

번들러와 소스맵, 전역 API 진단은 프로젝트 루트의 실제 경로를 사용한다. 루트가 심볼릭 링크여도 [같은 모듈의 진단과 소스맵](../../plan/x02-project-realpath.md)을 유지한다. [플랫폼과 라우터 등 내장 모듈](../../packages/cli/test/host-map.test.mjs)은 보고서와 소스맵 모두 spinon/ 아래의 고정 이름을 쓴다. Vite의 dist 상대 경로는 CLI가 해석한 모듈의 실제 위치와 대조한다. 경로 끝의 이름만 같은 사용자 파일은 변환하지 않는다.

첫 구현은 저장소의 비공개 패키지 0.1.0이다. 다음 예는 저장소 루트에서 Node 24.20과 고정된 Bun 의존성을 사용한다.

```sh
bun install --frozen-lockfile
spinon() { node packages/cli/src/main.mjs "$@"; }
spinon create my-counter
spinon doctor --platform web --json
spinon build --project my-counter --platform web --out my-web
spinon dev --project my-counter --platform web --port 0
```

dev가 출력한 로컬 URL에서 0 버튼을 누르면 1이 된다. App.jsx의 useState(0)을 useState(8)로 바꾸고 저장하면 8로 다시 시작한다. 설정은 `{"schemaVersion":1,"entry":"App.jsx"}`다. 같은 폴더와 같은 임시 디렉터리 환경을 사용하는 다른 셸에서 다음과 같이 조회한다.

```sh
node packages/cli/src/main.mjs devices --platform ios --json
node packages/cli/src/main.mjs sessions --json
node packages/cli/src/main.mjs inspect tree --platform web --json
node packages/cli/src/main.mjs inspect node 1 --platform web --revision 1 --json
node packages/cli/src/main.mjs logs --platform web --limit 10 --json
node packages/cli/src/main.mjs profile --platform web --json
```

## React 문서 빌드

[단일 번들 카운터](../internal/0136-css-counter.md)는 [같은 App.jsx](../../packages/cli/examples/counter/App.jsx)와 App.css로 개발 세션에서 요소 관계와 텍스트를 읽고 버튼을 두 번 활성화한다. 색과 크기, 블록·Flex 배치를 Chrome과 두 모바일의 [실행 기록](../internal/evidence/s10-css-counter-2026-12-28/README.md)에서 확인할 수 있다.

### 웹 문서 앱의 터치 대상

0.1.0-draft · [이벤트 처리](platform.md#웹-터치-중-버튼-교체) · [변경 전후 실행](../internal/evidence/s08-button-taps-2026-12-29/README.md)

웹에서 누르는 사이에 대상이 바뀌면 손을 떼도 새 버튼이나 링크를 실행하지 않는다. [링크를 누르는 도중](../internal/evidence/s08-link-tap-2026-12-31/README.md) href가 바뀌어도 클릭과 이동을 막는다. 앱이 다시 지정되는 클릭을 필요로 하면 spinon.json에서 다음과 같이 설정한다.

```json
{"schemaVersion":1,"renderer":"document","entry":"App.jsx","webButtonTaps":"browser"}
```

- webButtonTaps를 생략하거나 same-button을 지정하면 시작 모듈이 보호 기능을 설치한다. browser는 자동 설치를 생략한다. 문서 앱 이외의 설정이나 다른 값은 PROJECT 오류다. 설정을 바꾼 뒤에는 개발 서버를 다시 시작하거나 다시 빌드한다.
- 웹 build, analyze, dev 및 React 문서 앱의 웹 청크와 Vite·Rspack 플러그인에서 같은 설정을 쓴다. 모바일 문서 앱에는 이 모듈을 추가하지 않는다. 이미 빌드한 웹 앱은 다시 빌드할 때 동작이 달라진다.

### 문서 앱 빌드 예제

`build --renderer document`는 [같은 React 예제](../../packages/cli/examples/document/App.jsx)와 [App.css](../../packages/cli/examples/document/App.css)를 웹과 모바일 화면으로 빌드한다. 새 프로젝트를 만들면 `spinon.json`에 `"renderer":"document"`가 기록돼 build와 analyze가 같은 렌더러를 사용한다. 기존 프로젝트도 두 명령에 `--renderer document`를 지정하면 해당 실행에 적용된다.

```sh
bun run spinon create studio --renderer document
bun run spinon build --project studio --platform web --out studio-web
bun run spinon build --project studio --platform android --out studio-android
bun run spinon build --project studio --platform ios --out studio-ios --bundler rspack
```

- 웹은 `index.html`을 연다. 모바일은 각각 개발용 `Spinon.apk`와 Simulator용 `Spinon.app`을 설치해 사용한다. 예제는 Start를 누르면 Active가 되고 Reset을 누르면 Ready로 돌아온다. 모바일에서 JS와 `shell.html`은 앱에 내장되며 `report.json`에 각 파일의 크기와 해시를 기록한다. CLI 응답의 native.id가 생성한 앱 식별자다. Android의 시작 Activity는 `dev.spinon.counter.SpinonActivity`다.
- 선택 사항인 `App.css`는 프로젝트 루트에서 읽는다. JSX에서 별도 import할 필요가 없다. UTF-8 일반 파일만 허용한다. 스타일 종료 태그, NUL, 심볼릭 링크와 1 MiB를 넘는 전체 문서는 PROJECT(3)로 거절한다. 모바일에서 지원하는 CSS와 요소 조합은 [GPU 문서 범위](../internal/0108-react-gpu.md)를 따른다. 빌드 성공만으로 레이아웃과 입력 동작을 보장하지 않는다.
- 예제의 경로를 `--project packages/cli/examples/form` 또는 `--project packages/cli/examples/feed`로 바꾸면 한 줄 편집·끌기와 한글 검색·상세 화면을 확인할 수 있다. 피드의 PNG는 저장소 assets에서 가져오고 Vite·Rspack 모두 단일 JS에 포함한다. 모바일 입력 종류와 편집기 표시 범위는 [0109](../internal/0109-document-controls.md)를 따른다.
- 현재 문서 프로젝트는 create·build·analyze와 [웹 dev](#문서-앱의-웹-개발) 및 [모바일 dev](#문서-앱의-모바일-개발)에서 지원한다. graph로 문서 프로젝트를 실행하거나 잘못된 렌더러 옵션을 전달하면 USAGE(2)다. 설정 파일에서 알 수 없는 renderer 값은 PROJECT(3)다. Vite와 Rspack의 [화면 비교 결과](../internal/evidence/s05-react-gpu-2026-12-28/README.md)를 참조한다.

## 문단의 방향

2026-12-29 · 0.1.0-draft · U04. 모바일 문서 앱에서는 React, Vue, Svelte의 `div`와 `p`에 `dir="ltr"`, `dir="rtl"`을 쓴다. ASCII 대소문자를 구분하지 않고 입력한 값을 속성에 저장한다. 값이 null이나 undefined이면 제거한다. 방향은 하위 문단에 상속되며 CSS로 바꿀 수 있다. [실행 예제](../../packages/cli/examples/type/App.jsx)는 폭이 바뀔 때 정렬되는 쪽을 바꾼다.

```jsx
<div dir="rtl">
  <p><span>مرحبا</span> بكم</p>
  <p dir="ltr">hello world</p>
</div>
```

`dir="auto"`, 빈 문자열, 공백을 붙인 값, 숫자와 다른 태그의 방향 속성은 모바일에서 TypeError다. 웹은 브라우저의 HTML 동작을 따른다. [실행 기록](../internal/evidence/u04-document-type-2026-12-29/README.md)은 React 문서에서 가로쓰기로 배치한 블록에 한정한다. 인라인 방향 격리와 세로쓰기, 모든 글꼴과 이모지 조합의 표시는 보장하지 않는다.

## 앱 상태와 CSS 변수

2026-12-28 · 0.1.0-draft · U02. 개발 문서 앱의 상태로 사용자 속성을 바꾸면 [공통 렌더러](../../packages/renderer/src/document.mjs)가 모바일의 style 속성을 통째로 바꾼다. React와 Vue는 객체를, Svelte는 요소마다 변수 하나를 사용한다. 웹은 각 프레임워크의 DOM 렌더러를 따른다.

```jsx
<div style={active ? {'--delta':'2em', '--ink':'#126b5b'} : null}>
  <div className="panel"/>
</div>
```

```css
.panel {
  width: calc(50% + var(--delta, 1rem));
  color: var(--ink, #6e49a8);
}
```

- [React](../../packages/cli/examples/cascade/App.jsx)의 style, [Vue](../../packages/cli/examples/cascade/App.vue)의 :style에 변경마다 새 객체를 넘긴다. [Svelte](../../packages/cli/examples/cascade/App.svelte)의 예는 `style:--delta={active?'2em':null}`이다. Svelte 컴파일러는 하나의 문자열로 합쳐 보내므로 두 번째 선언이 섞이면 거부한다.
- 지원 후보 아홉 태그의 모바일 변수 이름은 -- 다음 ASCII 영문 또는 밑줄로 시작한다. 그 뒤에는 영문·숫자·밑줄·하이픈을 62자까지 쓸 수 있다. 대소문자를 구분한다. --ebkit-로 시작하는 이름, --xt-decoration-skip-ink와 --shyph는 대소문자와 무관하게 내부용이다.
- 숫자는 절댓값 16,777,215 이하의 유한한 수다. 문자열은 최대 32자로 부호 없는 수 또는 음수의 십진 표기, 같은 값에 px·em·rem·%를 붙인 값, #과 여섯 자리 16진 색을 받는다. 양수 부호, 지수 문자열, 공백·함수·URL·!important 등은 제외한다. 복합 식은 App.css에 작성한다. [목록](../internal/0112-document-list.md)의 div 높이는 기존대로 정수만 받는다.
- 객체는 높이를 포함해 열거되는 문자열 키 64개까지 허용한다. 변수 값이 null·undefined 또는 빈 문자열이면 그 변수를 생략한다. 다음 객체에 없는 변수도 제거한다. 남은 선언이 없으면 style을 제거한다. 같은 직렬화 결과로 다시 그리면 해당 속성 명령을 보내지 않는다.
- 잘못된 이름과 값은 TypeError로 거부한다. 해당 렌더러의 실패 처리에 따라 이전에 성공한 문서가 남고 새 묶음을 일부만 전송하지 않는다. [상속과 배치의 실제 비교](../internal/evidence/u02-dynamic-style-2026-12-28/README.md)는 두 번들러의 웹·Android AVD·iOS Simulator를 다룬다. 임의 style 문자열, CSSOM 전체와 실기기 동작은 범위 밖이다.

## 긴 목록

[예제](../../packages/cli/examples/list/App.jsx)는 `@spinon/react/virtual-list`의 VirtualList에 각 행의 높이 배열과 renderRow를 넘긴다. 행을 누르면 해당 항목의 상세 설명이 추가된다. [동적 높이와 키, 플랫폼 차이 및 제한](../internal/0112-document-list.md)을 참고한다.

0.1.0-draft에서 React 문서 앱의 [자동 측정 예제](../../packages/cli/examples/measured/App.jsx)를 추가했다. `<VirtualList measure heights={estimates} renderRow={renderRow} />`는 화면 주변의 실제 행 높이를 잰다. 기본값은 false다. estimates는 동일 너비의 행마다 하나씩 넣은 양의 정수 CSS 픽셀 추정치 배열이다. 삽입·삭제·재정렬 때는 새 배열로 바꾼다. 실제 높이에도 [같은 정수 제한과 오류](../internal/0112-document-list.md#화면에서-높이-재기)가 적용된다.

| 환경 | 측정 시점과 확인 범위 |
| --- | --- |
| Chrome 159 | 브라우저의 ResizeObserver. 펼침과 스크롤 뒤 DOM과 버튼을 확인했다. |
| Android AVD·iOS Simulator | GPU 제출 뒤의 관찰자. [42단계 비교](../internal/evidence/u07-measured-2026-12-28/README.md)에서 배치와 잘린 버튼의 접근성 영역을 확인했다. |

문서 맨 위의 세로 목록 한 개에 한정한다. 실기기와 공개 지원 버전은 미정이다.

```sh
node packages/cli/src/main.mjs dev --project packages/cli/examples/list --platform web
node packages/cli/src/main.mjs build --project packages/cli/examples/list --platform android --out /tmp/list-android
node packages/cli/src/main.mjs build --project packages/cli/examples/list --platform ios --bundler rspack --out /tmp/list-ios
```

## macOS에서 파일 감지

0.1.0-draft · dev와 preview-serve는 macOS에서 Vite의 파일 상태 확인을 기본으로 사용한다. 프로젝트 입력과 디렉터리를 기본 250ms 간격으로 확인하며 이 시간에 빌드·기기 전송이 끝난다는 보장은 없다. 다른 플랫폼과 CHOKIDAR_USEPOLLING을 지정한 실행은 기존 Vite 설정을 사용한다. [변경 감지와 종료](../internal/0141-macos-watch.md)에서 검사 대상과 비용을 설명한다.

## 문서 앱의 웹 개발

```sh
node packages/cli/src/main.mjs dev --project packages/cli/examples/feed --platform web
node packages/cli/src/main.mjs dev --project packages/cli/examples/feed --platform web --bundler rspack
```

- [개발 서버](../../packages/cli/src/dev.mjs)는 spinon.json의 renderer 또는 직접 지정한 `--renderer document`를 사용한다. 성공하면 ready에 표시된 127.0.0.1 주소를 브라우저에서 연다. Ctrl+C로 종료한다.
- 프로젝트의 JS·TS 모듈, 루트 App.css, 프로젝트 내 PNG 변경을 감지한다. JS와 소스맵이 같으면 [스타일 교체](#문서-앱의-스타일-교체)를 시도한다. 호환되는 JS 변경에는 [React Fast Refresh](#문서-앱의-react-fast-refresh)를 시도한다. 나머지 JS 변경과 실행 예외 복구는 전체 리로드한다. 프로젝트 밖 PNG를 바꾸면 감시 대상이 아니므로 다시 시작한다.
- 첫 빌드 실패는 명령 오류다. 실행 이후의 빌드 오류나 잘못된 App.css 파일은 마지막 정상 화면 위에 경고를 표시하고 다음 저장을 기다린다. 브라우저에서 실행 오류가 나면 해당 세대에 오류를 표시한다. 가능한 경우 파일·행·열을 1부터 표시한다. 예외 본문은 진단 화면으로 전송하지 않는다.
- 문서 앱의 버튼·입력값은 숫자 카운터용 frame 이벤트에 넣지 않는다. [문서 트리](#문서-트리-조회)는 브라우저가 보고한 뒤 조회할 수 있다. [두 번들러의 Chrome 화면과 로그](../internal/evidence/x07-document-dev-2026-12-28/README.md)를 참조한다.

## 문서 앱의 모바일 개발

[개발용 미리보기 앱](preview.md)은 preview-host, preview-serve, preview 명령으로 사전 빌드한 호스트에서 개발 URL을 연다. 개발 PC의 CLI가 번들을 전달한다. 전체 리로드와 오류 화면을 지원한다.

```sh
node packages/cli/src/main.mjs dev --project packages/cli/examples/form --platform android --json
node packages/cli/src/main.mjs dev --project packages/cli/examples/form --platform ios --bundler rspack --json
```

- 0.1.0-draft의 개발 경로다. 실행 중인 Android AVD 또는 iOS Simulator 한 대를 선택한다. 여러 대라면 `--device`를 지정한다. spinon.json의 renderer 설정 또는 `--renderer document`를 사용한다. 세션 종료 시 개발 앱을 제거한다.
- JSX·App.css와 프로젝트 내 PNG 변경을 감지한다. 스타일만 변경하면 현재 문서에 반영한다. 호환되는 JS와 PNG는 [React Fast Refresh](#문서-앱의-react-fast-refresh)로 갱신한다. 전체 재시작 때는 JS와 셸을 같이 교체하고 입력과 React 상태가 초기화된다. 빌드 실패 시 현재 앱을 유지한다. [개발 오류 화면](../internal/0115-mobile-errors.md)에 오류 종류와 확인된 원본 파일 위치를 표시한다. 실행 예외는 해당 세대의 이벤트로 보고하고 수정 후 복구한다.
- `submitted`의 source가 gpu-submit이면 첫 장면 제출이 확인된 것이다. [문서 트리](#문서-트리-조회)는 별도 조사 파일이 검증돼야 조회할 수 있다. [프로세스와 오류 처리](../internal/0111-mobile-document-preview.md) · [화면과 로그](../internal/evidence/x11-mobile-document-2026-12-28/README.md)

## 모바일 V8 Inspector

**0.1.0-draft** · X12 · 개발 전용

```sh
node packages/cli/src/main.mjs dev --project packages/cli/scripts/inspector --platform android --inspector
node packages/cli/src/main.mjs dev --project packages/cli/scripts/inspector --platform ios --bundler rspack --inspector
```

실행할 기기가 여러 대면 `--device`를 지정한다. 첫 장면을 제출한 뒤 출력된 `devtools://devtools/bundled/js_app.html?ws=…` 주소를 같은 컴퓨터의 Chrome 주소창에 붙여 넣는다. Sources에서 App.jsx 3행에 중단점을 걸고 앱의 검사 버튼을 누르거나 Console에서 `spinonProbe(41)`을 호출한다. 지역 변수 answer는 42다. 실행을 계속하면 콘솔에 한글과 로켓 이모지, 42가 보인다. CPU 프로필을 기록하면서 `spinonLoad()`를 실행하면 함수 표본을 확인할 수 있다. [실행 기록](../internal/evidence/x12-inspector-2026-12-28/README.md)

- Android AVD와 iOS Simulator의 단일 문서 앱에서 선택한다. 웹, 카운터, 청크, 다른 명령과 조합하면 USAGE다. 소스맵을 포함한 JS 한도 8 MiB를 넘으면 BUILD다. 앱 디버거 소켓이 열리지 않으면 DEVICE다. 연결이 끊긴 뒤에는 같은 앱에 다시 연결할 수 있다.
- 스피논 문서 트리·계산값은 기존 inspect 명령으로 조회한다. 디버거는 브라우저의 모든 도메인을 구현하지 않는다. V8이 실행 중인 JS의 첫 행부터 대기하는 기능은 없다. 백그라운드에서 앱 타이머가 정지하면 명령 처리도 지연될 수 있다. 디버거는 중단 중 연결 종료를 감지하면 실행을 계속하며 대기 루프에 60초 한도를 둔다. 임의 JS의 실행 시간 한도는 아니다.
- **이 주소를 공유하지 않는다.** 원본 코드·콘솔 인수를 읽고 앱에서 JS를 실행할 수 있다. 신뢰하는 프로젝트와 개발 환경에서 사용한다. 개발 PC의 127.0.0.1 임의 포트와 임의 경로로 한 연결만 받는다. Origin은 DevTools 또는 생략만 허용한다. Android에서는 앱 UID의 nc와 파일 소켓, iOS에서는 개발 PC의 이 프로세스 전용 임시 디렉터리 안의 파일 소켓을 사용한다. 디버거 자체에 앱 인터넷 권한은 필요 없다.
- `--json` 출력에서 data.type이 inspector인 줄의 url을 읽는다. platform, id, app, generation도 전달한다. 주소와 디버거 통신 내용은 세션 기록·logs·MCP에 저장하지 않는다. 표준 출력을 파일로 남기면 접근 권한을 제한한다. CLI 로그는 기존 인수 개수만 기록한다. profile의 JS 크기·해시는 인라인 맵이 포함된 본문 기준이다.
- CSS 전용 갱신이 성공하면 연결을 유지한다. 이 모드에서 JS 교체 또는 전체 재시작 시 이전 연결과 주소가 만료되고 React 상태도 초기화된다. 다음 inspector 주소에 다시 연결한다. 요청은 UTF-8 JSON 텍스트 한 건당 1 MiB, 앱의 미전송 응답 버퍼는 32 MiB까지다. 잘못된 프레임과 한도 초과는 연결을 끊을 수 있다.
- Android에서는 반복 프로파일의 함수명 손실을 피하려고 이 모드에서만 V8의 실행 중 루프 코드 교체를 끈다. 디버거용 타이머·계측·빌드 설정이 다르므로 성능 비교는 디버거를 끄고 진행한다. 첫 공식 지원 버전, 실기기, 시작 전 중단, heap snapshot은 검증 범위 밖이다.

## 문서 앱의 스타일 교체

위의 폼에서 입력한 뒤 App.css의 button 배경색을 바꾸고 저장한다. 직전 정상 빌드와 JS 및 소스맵이 같으면 화면과 컴포넌트를 유지하고 스타일만 갱신한다. 웹의 style-available은 새 스타일을 받을 수 있다는 뜻이고 모바일의 style-update는 교체된 장면을 제출했다는 뜻이다. 모바일에서 style-fallback이 오면 전체 리로드로 복구한 것이다. 레이아웃이 줄어들면 스크롤 위치가 새 범위 안으로 조정될 수 있다. [계약과 오류 처리](../internal/0114-style-reload.md) · [실행 결과](../internal/evidence/x07-style-reload-2026-12-28/README.md)

## 문서 앱의 React Fast Refresh

개발용 모듈 목록과 소스맵에서 교체 도우미는 `spinon/refresh/runtime.mjs`, `spinon/refresh/react.cjs`, `spinon/refresh/jsx.cjs`로 식별한다. 앱 파일의 경로는 프로젝트 기준으로 유지한다. Rspack은 교체 대상으로 확인한 앱의 .js 모듈을 ESM으로 처리한다. 이전 개발 기록과의 비교에서는 모듈 이름과 소스맵 해시가 달라질 수 있다. [경로 및 갱신 검사](../internal/evidence/x07-refresh-map-2026-12-28/README.md)

2026-12-28 개발 경로에 추가했다. 예제 프로젝트를 새 디렉터리에 복사하고 실행한다.

```sh
cp -R packages/cli/examples/form ./refresh-demo
node packages/cli/src/main.mjs dev --project ./refresh-demo --platform web --bundler vite
```

입력란에 97531을 입력하고 App.jsx의 Studio를 Orbit으로 바꿔 저장한다. 입력은 유지되고 새 제목이 표시된다. 새 훅을 추가하고 저장하면 앱이 다시 시작하고 입력란은 비워진다.

| 변경 | 동작 |
| --- | --- |
| 같은 구성의 App과 JSX·TSX 컴포넌트, 로컬 훅, 자기 수락 모듈과 PNG | 기존 React 상태로 모듈 교체 시도 |
| App.css만 변경 | 스타일 갱신 |
| 훅 순서·상태 초기값 변경, 외부 JS 모듈·판정할 수 없는 훅, JS와 CSS 동시 변경 | 전체 리로드 |
| 구문 오류 | 직전 정상 앱 유지 |
| 교체 실패·시간 초과 | 전체 리로드 후 다시 실패하면 실행 오류 표시 |

웹의 refresh-available은 현재 세대의 모듈 제공을 뜻한다. refresh-accepted는 브라우저의 수락 또는 모바일에서 새 장면을 제출한 뒤의 응답이다. refresh-fallback은 교체 실패 후 전체 재시작, refresh-reset은 이전 교체 가능 앱이 전체 리로드 경로로 전환됐음을 알린다. 두 경우 모두 입력이 초기화될 수 있다. [대상 함수와 수명](../internal/0116-react-refresh.md) · [Vite·Rspack 여섯 조합](../internal/evidence/x11-react-refresh-2026-12-28/README.md)

2026-12-28에 [여러 컴포넌트 파일](../internal/0116-react-refresh.md#여러-컴포넌트-파일)로 범위를 넓혔다. [예제](../../packages/cli/examples/components/App.jsx)를 복사해 실행하고 이름을 입력한 뒤 Add를 한 번 누른다. parts/Counter.tsx의 증가량을 3으로 바꾼 뒤 한 번 더 누르면 입력이 유지되며 4가 표시된다. [검증](../internal/evidence/x11-components-2026-12-28/README.md)

같은 날 [로컬 사용자 정의 훅](../internal/0116-react-refresh.md#로컬-사용자-정의-훅)도 추가했다. [훅 예제](../../packages/cli/examples/hooks/App.jsx)에서 1을 표시한 뒤 useStep.js의 곱셈 계수를 3으로 바꾸고 다시 누르면 4가 된다. [여섯 조합의 기록](../internal/evidence/x11-hooks-2026-12-28/README.md)

## 문서 트리 조회

모바일 개발 앱의 `inspect tree`와 `inspect node`에 [제출 장면의 크기](../internal/0113-document-inspect.md#제출-장면의-크기)가 있으면 `data.sceneSize.documentNodes`로 숨긴 자손과 셸을 포함한 노드 수를 읽는다. `renderBoxes`와 `images`는 같은 제출의 상자 수와 이미지 수다. 이전 앱과 웹 등에서 필드가 빠지면 수를 알 수 없다. [두 플랫폼의 CLI와 MCP 비교](../internal/evidence/e05-tap-window-2026-12-30/README.md)

모바일 개발 앱에서는 [접근성 정보](../internal/0113-document-inspect.md#모바일-접근성-정보)로 버튼 활성 상태와 이름 유무, 제목과 목록의 역할을 확인한다. 컨트롤이 없으면 accessibility가 null이고 제공하지 않는 보고에는 필드가 없다.

모바일 개발 앱에서는 트리와 노드의 [sceneKey](../internal/0113-document-inspect.md#제출-장면의-변경-번호)를 같은 revision의 document-frame 로그와 비교할 수 있다. 예를 들어 sceneKey.style은 인라인 높이만 바꿨을 때 0에서 1로 증가했다. 조회 조건에는 기존 revision을 쓴다. 웹과 예전 모바일 보고에는 이 필드가 없다.

[화면에서 직접 선택](../internal/0117-source-locations.md#화면-선택)하려면 문서 앱을 `node packages/cli/src/main.mjs dev --pick --project packages/cli/examples/components --platform web`으로 시작한다. 일반 탭은 선택에 쓰인다. 요소를 누르고 sessions에서 최신 번호를 받아 `node packages/cli/src/main.mjs inspect selected --session "$SESSION" --revision "$REVISION" --json`으로 조회한다. 선택 전·코드 교체 직후에는 STALE이다. 다른 종류의 앱에 --pick을 쓰면 USAGE다.

요소에 [스타일과 상자](../internal/0117-source-locations.md#스타일과-상자)가 있으면 computed.fontSize로 글자 크기를, boxModel.contentSize로 콘텐츠의 너비와 높이를 CSS 픽셀로 읽는다. boxModel.padding은 위·오른쪽·아래·왼쪽 순서다. 예를 들어 Android 2.625배에서 너비 280 CSS 픽셀은 bounds의 너비 735에 해당한다.

선택한 요소의 [declarations](../internal/0117-source-locations.md#선택한-요소의-css-선언)가 있으면 App.css의 행과 열에서 선언을 찾을 수 있다. 예를 들어 `{"file":"App.css","line":4,"column":10,"property":"color","important":false,"status":"overridden","reason":"order"}`는 같은 중요도·명시도에서 나중에 쓴 선언이 이겼다는 뜻이다.

[조건에 맞는 형제의 순번](../internal/0117-source-locations.md#형제의-순번)은 of 양옆에 공백이 있는 제한된 목록을 읽는다. 목록에 없는 문법을 만나면 시트의 선언 설명을 생략한다.

[여러 조건을 조합한 선택자](../internal/0117-source-locations.md#복합-선택자의-명시도)에서도 적용 결과를 볼 수 있다. [선택·교체 예제](../internal/evidence/x19-complex-2026-12-28/README.md)는 중요도를 제거한 뒤 같은 문단을 다시 선택한다.

[상속한 글자색과 글자 크기](../internal/0117-source-locations.md#텍스트-상속)의 출처는 inherited로 읽는다. 예를 들어 depth가 2인 항목의 from을 같은 revision에서 inspect node로 조회하면 두 단계 위의 출처 노드가 나온다.

[화면 조건](../internal/0117-source-locations.md#화면-조건)이 거짓인 선언은 status가 inactive다. 조건이 맞고 선택자가 다르면 unmatched다. [두 너비 기준 비교](../internal/evidence/x19-media-2026-12-28/README.md)를 참조한다.

2026-12-29 추가. inspect node와 inspect selected의 선택 인자 --styles는 해당 노드의 [CSS 값](../internal/0113-document-inspect.md#요소별-css-값)을 resolvedStyle로 반환한다. 예제의 NODE는 표시한 노드의 번호다. 입력값·태그의 원문·CSS 원문을 조회하지 않는다. 조사 가능한 요소여도 값이 없으면 해당 속성은 빠진다. 상세 정보가 없는 노드의 resolvedStyle은 null이다. 2026-12-29에 [키워드와 글꼴 굵기](../internal/0113-document-inspect.md#키워드와-글꼴-굵기)를 추가했다. 예를 들어 글꼴 굵기를 700으로 지정하면 "font-weight"가 "700"으로 표시된다. 웹과 두 모바일의 개발 세션에서 읽는다. 이전 앱이나 전송 한도 때문에 값이 없는 경우 해당 키를 생략한다.

실행 중인 dev와 같은 계정에서 sessions의 session과 revision을 읽는다. tree로 확인한 node 번호를 같은 revision과 함께 사용한다.

```sh
node packages/cli/src/main.mjs sessions --project packages/cli/examples/form --json
node packages/cli/src/main.mjs inspect tree --session "$SESSION" --revision "$REVISION" --json
node packages/cli/src/main.mjs inspect node "$NODE" --session "$SESSION" --revision "$REVISION" --json
node packages/cli/src/main.mjs inspect node "$NODE" --session "$SESSION" --revision "$REVISION" --styles --json
```

[개발 문서 조사](../internal/0113-document-inspect.md)는 main 아래의 구조·역할·범위와 단색 배경을 반환한다. source가 dom이면 브라우저 CSS 픽셀, gpu-submit이면 기기 표면 물리 픽셀로 bounds를 해석한다. 모바일은 그리기와 터치 판정 순서 및 제출 호출 시간도 보고한다. 이전 화면 번호·없는 노드·조회할 장면이 없을 때는 STALE(8)이다.

2026-12-28부터 [문서 앱의 원본 위치](../internal/0117-source-locations.md)를 확인한 노드는 location도 반환한다. [컴포넌트 예제](../../packages/cli/examples/components/App.jsx)의 버튼을 조회하면 `{"file":"parts/Counter.tsx","line":8,"column":5}`다. 행과 UTF-16 열은 1부터 센다. [React 호출 예제](../internal/evidence/x19-calls-2026-12-28/README.md)의 버튼은 parts/Counter.js 8행 5열에서 시작한다. 원본 태그나 호출을 확인할 수 없는 노드에는 필드가 없다. dev 전용 data-spinon-source 속성은 앱에서 사용하지 않는다. [세 플랫폼의 CLI·MCP 응답](../internal/evidence/x19-source-2026-12-28/README.md)

## 실행 범위

- [구현](../../packages/cli/src/main.mjs)은 web을 기본 대상으로 사용한다. devices와 doctor는 지정을 생략하면 세 대상을 조회한다. 기기 실행 시 준비된 대상이 정확히 하나여야 한다. 복수 대상은 `--device`로 한정한다. iOS는 `SPINON_SIM_DEVICE_SET`으로 별도 기기 집합을 선택할 수 있다.
- 모바일은 Apple Silicon macOS에 Xcode, 고정 V8 리비전과 대상별 정적 라이브러리, Rust 대상이 필요하다. Android는 SDK 36, 고정 NDK, JDK 17과 ARM64 에뮬레이터가 필요하다. doctor는 설치 확인용이며 컴파일·부팅·서명 성공까지 보장하지 않는다. 자동 설치하지 않는다.
- 설정과 옵션에 렌더러를 지정하지 않은 [기본 빌드](../../packages/cli/src/bundle.mjs) 결과는 app.js, app.js.map, report.json과 플랫폼별 index.html, Counter.apk 또는 Counter.app이다. 웹과 내장 V8이 App.jsx의 기본 내보내기를 각각 마운트한다. 모바일은 현재 [숫자 버튼](../internal/0099-counter-app.md) 한 개만 그린다. 0~999의 값이 클릭마다 갱신되어야 한다. 별도 CSS 파일과 청크·에셋 로드는 미지원이다. 모바일 JS는 8 MiB까지다. 화면 확인과 입력에는 CLI의 dev가 필요하다. build의 모바일 결과는 단독 배포용이 아니다.
- [개발 실행](../../packages/cli/src/dev.mjs)은 Vite의 파일 감시를 사용한다. 웹은 127.0.0.1에서만 서비스한다. Android·iOS는 각 실행에 임의 앱 ID를 만들고, 전체 리로드 때 앱 전용 파일을 교체하고 새 프로세스를 시작한다. 소스 빌드 오류는 현재 화면을 유지하고 파일·행·열을 보고한다. 다음 정상 빌드에서 스타일 교체 또는 전체 리로드를 한다. 네이티브 코드 변경은 재실행이 필요하다. 첫 빌드 실패나 OS의 앱 실행 실패는 명령을 종료한다. 생성 도중 실패하면 부분 결과가 남을 수 있다.
- [모바일 확인](../../packages/cli/src/native.mjs)은 전용 가상 기기의 OS 화면을 로컬 임시 경로에 캡처한다. 버튼과 프레임 표식을 검사한 뒤 PNG를 지운다. 다른 앱이나 알림이 가리면 확인이 늦어지거나 실패할 수 있다. 개발 화면에서만 [버튼 역할·현재 숫자·접근성 영역](../internal/0100-counter-accessibility.md)을 노출한다. 웹 버튼의 접근성 이름은 DOM 본문이다. SIGINT·SIGTERM으로 종료하면 서버와 현재 세션을 닫고 이번에 설치한 앱을 제거한다. 강제 종료·기기 연결 해제 시 정리가 남을 수 있다.

## 기계 판독 계약

- `--json`이면 stdout에 `{schemaVersion:1, version:"0.1.0", command, ok:true, data}` 또는 `{schemaVersion:1, version:"0.1.0", command, ok:false, error:{code,message,details}}`를 한 줄씩 기록한다. 명령 실패는 종료 코드와 함께 판단한다. dev 중 복구 가능한 빌드 오류는 build-error와 diagnostic 이벤트이며 명령은 유지된다. 진단의 행·열은 원본 위치가 없으면 null이다.
- 오류 코드는 차례로 INTERNAL(1), USAGE(2), PROJECT(3), TOOLCHAIN(4), DEVICE(5), BUILD(6), RUNTIME(7), STALE(8)이다. 사람이 읽는 출력은 실패 시 stderr를 쓴다. version은 패키지 버전, devices는 platform·id·state, doctor는 대상별 ready와 checks의 id·ok·오류 시 hint를 반환한다. build는 파일 이름·크기·SHA-256, JS 빌드 시간과 모바일 패키지 정보를 반환한다.
- [세션 조회](../../packages/cli/src/session.mjs)는 같은 로컬 계정과 임시 루트를 사용한다. 세션 조회 명령에 `--project <경로>`를 지정하면 정규화한 해당 프로젝트 경로로 제한한다. 생략하면 같은 계정의 모든 개발 프로젝트가 대상이다. spinon.json은 64 KiB 이하 일반 파일이어야 한다. 설정과 진입점의 심볼릭 링크를 허용하지 않는다. sessions는 session·platform·id·app·generation·revision 목록을 반환한다. logs, inspect, profile은 `--session`, `--platform`, `--device`의 교집합이 정확히 한 세션이어야 한다. generation은 성공한 번들 세대, revision은 현재 세션의 화면 순번이다. 별도 프로세스의 문서 번호와 다르다.
- inspect tree와 inspect node는 nodes 배열을 반환한다. 숫자 버튼 프로젝트에서는 node, role, value, source를 포함한다. 웹의 1은 이 개발 도구의 논리 ID다. 모바일은 Rust 노드·문서·렌더 번호와 표면 세대, 프레임, 물리 영역을 기록한다. 확인 대기 중 또는 `--revision`과 현재 버전이 다르면 STALE이다.
- logs의 events는 UTC 시각과 이벤트 종류, 화면 순번을 포함한다. 최근 100건 중 `--limit` 1~100건, 기본 30건이다. 원본 콘솔이나 임의 앱 문자열을 보관하지 않는다. profile의 builds는 최근 20회에 대해 세대, JS 빌드 종료 시각, 처리 시간(ms), JS 크기와 해시를 반환한다. GPU 프로파일은 아니다.
- [실행 근거](../internal/evidence/s13-developer-cli-2026-12-27/README.md)에는 실제 브라우저와 가상 기기의 두 번의 코드 변경이 있다. 실기기·공개 배포 버전은 미검증이다. 첫 계약이므로 이전 버전 이관 절차는 없다.

## 개발 중 콘솔과 예외

[콘솔 계약](../internal/0088-runtime-diagnostics.md)에 따라 인수를 변환하거나 기록하지 않는다. `console.warn("예시", 3)`은 개발 이벤트 type이 console, level이 warn, args가 2다. debug, log, info, warn, error를 세대당 최대 100건 기록한다. 전체 로그에는 기존 100건 순환 한도가 적용된다. 웹은 Chrome의 app.js 호출 위치와 error 이벤트를, 모바일은 개발 앱에서 V8이 실행한 번들의 호출 위치와 포착한 예외를 사용한다. 브라우저 자체 콘솔 동작은 유지한다.

이벤트의 generation은 마지막으로 성공한 빌드의 세대다. 세대별 app.js.map으로 file, line, column을 찾는다. 행과 열은 1부터 세며 내부 모듈 또는 매핑이 없는 위치는 null이다. 소스맵만 바뀌어도 진단 위치가 달라지므로 새 세대를 적용한다. 처리되지 않은 앱 예외가 전달되면 type이 runtime-error, code가 RUNTIME인 이벤트를 남기고 해당 화면의 inspect를 거부한다. 파일 감시는 유지하며 저장 후 다시 실행한다. 프로세스 강제 종료나 기기 연결 실패의 복구, 모든 비동기 거절, 콘솔 본문, 상태 유지 HMR은 범위 밖이다.

[세 대상의 원본 위치와 복구 검사](../internal/evidence/s12-preview-2026-12-28/README.md)

## 번들러 선택

2026-12-28에 build·dev의 선택 인자 `--bundler vite|rspack`을 추가했다. 기본값은 vite다. 저장소에 고정한 Vite 8.3.1 또는 Rspack 2.2.7로 같은 App.jsx를 빌드한다. 파일 감시는 두 경로 모두 Vite를 사용한다. 명령 예제는 저장소 루트 기준이다.

```sh
bun run spinon create sample
bun run spinon build --project sample --platform web --bundler rspack --out sample-web --json
bun run spinon dev --project sample --platform ios --bundler rspack --json
```

- [구현](../../packages/cli/src/rspack.mjs)은 가상 진입점, React 자동 JSX 변환과 실행 환경 검사를 사용한다. Rspack 설정 파일과 .swcrc는 실행하지 않는다. 첫 개발 조합은 웹의 React DOM, Android 에뮬레이터·iOS 시뮬레이터의 React Reconciler와 숫자 버튼 호스트다. 터치·접근성 및 앱 수명은 공통이다.
- Rspack은 Vue 컴포넌트의 로더를 찾은 다음 정렬에 쓰는 모듈 식별자에서 로더의 설치 경로를 고정 이름으로 바꾼다. 같은 파일 이름을 가진 하위 컴포넌트가 합쳐지지 않도록 요청한 파일 경로는 유지한다. Rspack의 단일 번들 보고서에서 modules는 앱·내장 모듈·외부 패키지의 표시 이름을 기준으로 정렬한다. 실행 순서는 이 목록에서 알 수 없다.
- [두 설치 위치의 비교](../internal/evidence/x03-vue-module-order-2026-12-30/README.md)는 같은 도구와 의존성 파일을 사용한다. 다른 버전이나 임의의 패키지 해석 규칙까지 같은 결과를 보장하지 않는다. 개발용 그래프는 내용이 같아도 생성할 때마다 snapshotId를 새로 발급한다.
- report.json과 build 출력은 bundler를 포함한다. profile의 scope와 각 빌드의 bundler도 vite 또는 rspack이다. app.js와 외부 app.js.map, 웹의 index.html, 모바일의 전용 시험 앱이라는 파일 계약은 같다. 컴파일러가 달라지면 생성 코드와 해시도 달라질 수 있다. buildMs는 네이티브 패키징 시간을 제외한 JS 빌드 경과 시간이다.
- 잘못된 번들러는 USAGE(2), 변환 실패와 별도 청크·에셋은 BUILD(6)다. Rspack의 컴파일러 경고도 현재 단일 번들 계약에서는 빌드 실패로 처리한다. 앱의 host-warning은 별도로 제공한다. 원본 위치를 확정할 수 없으면 행·열은 null이다. 사용자 설정, 프레임워크 교체, 일반 청크 그래프는 지원하지 않는다.

[두 번들러의 개발·비개발 실행과 차이](../internal/evidence/x03-rspack-cli-2026-12-28/README.md)

## 로컬 모듈 그래프

2026-12-28에 추가한 `graph`는 명세 `0.1.0-draft`의 개발 명령이다. 첫 공식 지원 버전은 미정이다. 저장소 루트에서 다음과 같이 실행한다.

```sh
node packages/cli/src/main.mjs create sample
node packages/cli/src/main.mjs graph --project sample --out graph-android \
  --platform android --app-id net.example.app --runtime-id runtime:test --json
node packages/cli/src/main.mjs graph --project sample --out graph-ios \
  --platform ios --app-id net.example.app --runtime-id runtime:test --bundler rspack --json
```

결과는 각각 새 디렉터리의 `manifest.json`, `objects/<SHA-256 소문자 64자리>`, `maps/<파일명>.map`과 [analysis.json](analysis.md#모바일-그래프-분석)이다. [구현](../../packages/cli/src/graph.mjs)은 React 19.2.8의 App.jsx에서 시작한다. production 모드로 빌드하고 첫 렌더링을 요청하는 모듈을 만든다. 기본 번들러는 Vite 8.3.1이다. Rspack 2.2.7은 modern-module을 사용한다. 기본 카운터의 그래프는 네이티브 도구 설치 없이 출력할 수 있다.

| 입력 | 형식과 판정 |
| --- | --- |
| `--project` | 기존 create 프로젝트. 기본값은 현재 디렉터리 |
| `--out` | 새 출력 경로. 필수 |
| `--platform` | 필수. android는 arm64-v8a, ios는 arm64다. 웹은 기존 build를 사용한다. |
| `--app-id`, `--runtime-id` | 호스트에 맞춰 지정한 문자열. 각 1~4,096 UTF-8 바이트. 양끝 공백과 제어 문자를 거부한다. 런타임 ID는 버전 범위로 해석하지 않는다. |
| `--bundler`, `--json` | 기존 선택과 출력 형식을 사용한다. |

- 성공 시 data는 platform, bundler, execution, diagnostics, 정수 graphSchemaVersion, 문자열 snapshotId·applicationId·runtimeId, 대상 target, 진입 기능 entry, 청크와 객체의 개수 chunks·objects와 분석 파일 이름 analysis를 포함한다. [형식 1](../internal/0103-local-graph.md)에서 main은 app.js로 시작한다. 빌드마다 새 snapshotId를 만든다. ID 연속성과 변경 범위를 보장하지 않는다.
- 원본 프로젝트에서 모듈 이름이 고정된 JS 요청을 받는다. 최종 JS를 다시 파싱해 동일 디렉터리의 정적·동적 참조와 재내보내기를 연결한다. 소스맵은 진단 파일로만 보관한다. 한도는 [세션의 JS 한도](../internal/0106-v8-modules.md)를 따른다. 노출된 외부 참조, 최상위 await, 지원하지 않는 import 속성, 도달 불가능한 청크, 누락된 맵과 별도 에셋은 BUILD(6)다.
- 인자 오류는 USAGE(2), 출력 경로 충돌·저장 오류는 PROJECT(3)다. 새 경로에 객체, 맵, 매니페스트, 분석 자료 순으로 쓴다. 명령을 중단하거나 쓰기 오류가 나면 일부 파일이 남을 수 있다. 다음 실행은 기존 경로를 덮어쓰지 않는다. 백그라운드 작업이나 취소 핸들을 남기지 않는다.
- [재현 예제](../internal/evidence/x01-cli-graph-2026-12-28/README.md)는 실제 두 번들러와 React 버튼으로 [동적 import](js-modules.md)를 확인한다. 모바일에서는 세션의 합성 입력을 사용했다. graph는 기기에 설치하지 않는다. 기존 build·dev의 단일 번들 경로, 접근성·터치 동작은 그대로다. 문서 앱은 아래의 별도 옵션으로 내장 그래프를 사용한다.

## 문서 앱의 청크 빌드

**0.1.0-draft** · React 19.2.8 문서 앱 · [내부 계약](../internal/0124-embedded-graph.md) · [실행 근거](../internal/evidence/x01-embedded-2026-12-28/README.md)

```sh
node packages/cli/src/main.mjs create notes --renderer document
node packages/cli/src/main.mjs build --chunks --project notes --platform web --out notes-web
node packages/cli/src/main.mjs graph --embed --project notes --platform android --out notes-android --app-id dev.example.notes --runtime-id runtime:0.1.0
node packages/cli/src/main.mjs graph --embed --project notes --platform ios --out notes-ios --app-id dev.example.notes --runtime-id runtime:0.1.0 --bundler rspack
```

App.jsx에서 `import('./record.js')`처럼 고정한 이름으로 요청한다. [독립 플러그인과 dev --chunks](plugins.md)는 React 문서 앱의 청크를 다룬다. 웹의 build --chunks는 모듈 스크립트를 사용하는 index.html과 청크별 JS·맵, report.json과 analysis.json을 쓴다. 같은 디렉터리를 HTTP로 제공한다. 모바일의 graph --embed는 문서 앱의 그래프와 소스맵·분석 자료, 설치용 Spinon.apk 또는 Spinon.app과 preview.json을 만든다. 설치나 실행은 하지 않는다. 그래프 ID는 매 실행의 임시 설치 패키지 ID와 독립적이다.

모바일에서 `import icon from './icon.png'`로 가져와 `<img src={icon} />`에 쓰면 [프로젝트 내 PNG](../internal/0125-graph-png.md)는 별도 객체가 된다. 파일마다 1 MiB까지 받는다. 크기 초과, 잘못된 PNG 서명과 외부 파일 링크, 쿼리와 조각이 붙은 요청은 BUILD(6)다. 웹에서는 계속 인라인으로 묶는다.

2026-12-30 추가. 문서 청크에서 모듈 옆의 icon.png 주소를 다음처럼 읽을 수도 있다.

```jsx
const icon = new URL('./icon.png', import.meta.url).href;
export default function App() {
  return <img alt="아이콘" src={icon} />;
}
```

[모듈 기준 PNG 주소](../internal/0125-graph-png.md#모듈-기준-png-주소)는 고정 문자열 또는 보간 없는 템플릿으로 작성한다. 웹은 이미지가 JS에 들어가고 모바일은 기본 가져오기처럼 독립 PNG 자원이 된다. projectGraph.imports에는 kind가 url로 기록된다. 프로젝트 밖의 경로, 링크, 쿼리·조각이나 href에 대한 대입은 BUILD(6)다. 이 문법은 동적 주소나 모바일의 일반 URL 객체 동작을 보장하지 않는다.

모바일 graph --embed의 [App.css](../internal/0131-graph-css.md)는 진입 청크에 연결된 app.css 객체다. App.css가 없거나 비어 있고 JS에서도 스타일을 가져오지 않으면 생략한다. 글꼴 선언, 배경 PNG와 하위 스타일이 없는 웹 앱은 HTML 안에 스타일을 넣는다. 두 번들러의 [여백 변경 결과](../internal/evidence/x01-css-2026-12-28/README.md)를 확인할 수 있다.

App.jsx에 `import './theme.css'`를 넣으면 [JS에서 가져온 전역 스타일](../internal/0134-style-import.md#js에서-가져오는-전역-스타일)이 두 번들러의 웹과 모바일 청크에 포함된다. 정적 의존성을 따라 처음 가져온 순서로 적용하며, 자동으로 읽는 App.css가 마지막에 온다. App.css도 직접 가져오면 그 위치에서만 적용한다. 경로는 해당 모듈의 위치를 기준으로 정한다. [하위 폴더의 스타일](../internal/0134-style-import.md#하위-폴더의-스타일)을 쓰면 `styleSources`에 하위 원본의 `file`과 웹 또는 모바일에서 사용하는 `resourceId`가 기록된다. [지연 JS에서 같은 스타일을 다시 가져오면](../internal/0134-style-import.md#지연-js에서-스타일을-재사용할-때) 진입점이 먼저 적용한 파일을 한 번만 사용한다. [웹 지연 모듈의 전용 스타일](../internal/0134-style-import.md#웹-지연-모듈의-전용-스타일)은 해당 JS 실행 직전에 적용한다. 보고서의 `deferredStyles`에서 대상 청크와 순서를 확인할 수 있다. [모바일 전용 스타일 적용 시점](../internal/0134-style-import.md#모바일-지연-모듈의-전용-스타일)도 해당 모듈의 평가 전이다. `import('./panel.js')`의 대상에서 `import './panel.css'`를 쓰면 청크의 `resourceIds`에 연결된다. 새 바이너리와 OTA 묶음에는 같은 새 `--runtime-id`를 지정한다. 전역 CSS의 값 바인딩과 CSS 파일 자체의 동적 import는 BUILD(6)다.

### 원본에서 출력 파일 찾기

**0.1.0-draft** · 2026-12-30 · [기록 범위](../internal/0105-bundler-graph.md#원본과-출력의-대조) · [여섯 빌드의 결과](../internal/evidence/c02-project-graph-2026-12-30/README.md)

React 문서 앱에서 웹 build --chunks와 모바일 graph --embed의 --json 응답은 data.projectGraph에 원본과 청크를 기록한다. 웹은 report.json의 projectGraph에서도 읽을 수 있다. 패널을 가져온 곳과 실제로 패널이 포함된 JS 파일을 확인하는 예다.

```js
import {readFileSync} from 'node:fs';

const {projectGraph} = JSON.parse(readFileSync('notes-web/report.json', 'utf8'));
const panel = 'ui/panel/show.js';
console.log(projectGraph.imports.filter(row => row.target?.file === panel));
console.log(projectGraph.modules.find(row => row.file === panel)?.outputChunkIds);
```

- `imports`는 앱의 JS·TS에서 요청을 작성한 파일 file, 행 line과 열 column, 종류 kind, 지정자 specifier와 해석 대상 target을 기록한다. 행과 열은 1부터 세고 열은 UTF-16 단위다. 같은 파일을 세 번 요청하면 세 위치가 남는다. 변환 중 사라져 해석을 확인할 수 없으면 target은 null이다.
- `modules`의 outputChunkIds가 비어 있으면 번들러가 읽은 모듈의 소속을 출력에서 찾지 못한 경우다. 사용하지 않아 제거된 모듈이 한 예다.
- `styles`에서 각 스타일의 원본 file, 출력 resourceId와 그 안의 imports를 읽는다. 스타일 가져오기, 클래스 조합, 배경 PNG와 로컬 TTF 주소를 구분한다. HTML 안에 들어간 스타일처럼 독립 출력이 없으면 resourceId는 null이다.
- `chunks`에는 빌드가 끝난 JS의 id와 실제 dependencies가 있다. 동적 요청이 한 청크로 합쳐지거나 스타일 로더가 새로 생기면 원본의 요청 목록과 달라진다. 이 목록과 원본 위치는 서명 매니페스트에 추가하지 않는다.

같은 파일의 같은 지정자가 여러 대상으로 해석되면 BUILD(6)로 중단한다. 가져올 모듈이 없고 해당 요청을 식별할 수 있으면 error.details에 원본 파일과 위치를 표시한다. 예제에서 routes.js의 두 번째 줄에 `export const load=()=>import('./missing.js')`를 쓰면 따옴표가 있는 30열을 가리킨다.

### 동적으로 여는 기능

0.1.0-draft · React 문서 앱 · Vite와 Rspack의 웹·Android·iOS 청크

예를 들어 App.jsx에서 `import('./ui/panel/show.js')`로 패널을 열 때, 다음처럼 spinon.json에 기능 이름과 원본 파일을 지정할 수 있다.

```json
{
  "schemaVersion": 1,
  "entry": "App.jsx",
  "renderer": "document",
  "featureEntries": [
    { "id": "panel", "entrySourceKey": "ui/panel/show.js" }
  ]
}
```

앱은 항상 main에서 시작한다. 목록을 생략하거나 빈 배열을 쓰면 기존처럼 main만 사용한다. 기능을 추가하면 build --chunks, graph --embed와 [독립 플러그인](plugins.md)의 결과에 다음 두 목록이 생긴다. dev --chunks는 내부에서 같은 정보를 사용하며 콘솔에는 빌드 요약을 보낸다.

- `featureEntries`는 선언 순서대로 id, entrySourceKey와 번들러가 만든 실제 entryChunkId를 기록한다.
- `featureDependencies`는 main부터 각 기능의 id, entryChunkId, 도달할 수 있는 청크 목록 chunkIds와 자원 목록 resourceIds를 기록한다. 동적으로 여는 하위 기능까지 포함한다. 웹은 별도로 출력한 JS·CSS·이미지·글꼴의 파일명, 모바일은 그래프의 자원 ID를 쓴다. 자세한 규칙은 [기능별 의존성](../internal/0105-bundler-graph.md#문서-앱의-기능별-의존성)을 따른다.

기능은 1,023개까지 추가할 수 있다. id는 앞뒤 공백과 제어 문자가 없는 비어 있지 않은 UTF-8 문자열로 4,096바이트까지 허용한다. main과 App.jsx는 예약되어 있다. 같은 이름이나 경로를 두 번 지정할 수 없다. entrySourceKey는 프로젝트 루트 기준 JS·TS 원본 파일 경로다. 대소문자 또는 실제 경로가 다르거나 심볼릭 링크, node_modules, 빈 경로 조각, `.`과 `..` 조각이 있으면 PROJECT(3)다. 정적으로도 가져오는 모듈, 사용하지 않는 모듈, 별도 청크에 대응하지 않는 모듈은 BUILD(6)다.

앱은 [기능별 스타일](../internal/0134-style-import.md#모바일-지연-모듈의-전용-스타일)을 해석하는 바이너리와 일치하도록 새 runtimeId를 지정해야 한다. 이 설정만으로 OTA 공개 범위나 다운로드 시점을 바꾸지 않는다.

### 문서 청크의 배경과 클래스

[로컬 PNG 배경](../internal/0134-style-import.md#로컬-png-배경)은 프로젝트 루트에 tile.png를 놓고 App.css에 `.tile { background: url("./tile.png") center / cover no-repeat }`를 쓴다. `url(tile.png)` 또는 `URL( './tile.png' )`로도 같은 파일을 참조한다. [하위 폴더의 그림](../internal/0134-style-import.md#그림과-글꼴의-상대-주소)은 `url(images/panel/tile.png)`처럼 쓴다. 웹에서는 app.css와 PNG를 폴더 구조까지 유지해 배포한다. 모바일은 스타일이 참조한 그래프의 파일을 읽는다. 프로젝트 밖으로 나가는 이동, 심볼릭 링크, 원격 주소, 파일당 1 MiB 초과와 서명 오류는 BUILD(6)다. 전체 디코드 검사는 모바일에서 해당 배경을 배치할 때 한다.

[CSS Modules](../internal/0134-style-import.md#css-modules의-로컬-클래스)는 프로젝트 루트에 card.module.css 파일을 만들고 `.card { color: green }`을 적는다. App.jsx에서 `import styles, { card } from './card.module.css'`로 가져오면 `<p className={styles.card}>`와 `<p className={card}>`가 같은 클래스를 가리킨다. 별도 파일의 card에는 다른 이름이 붙는다.

[선택자 안의 전역 클래스](../internal/0134-style-import.md#선택자-안의-전역-클래스)는 `:global(.open) > :local(.card) { color: green }`처럼 쓴다. 부모에는 `className="open"`을 주고 자식에는 `className={styles.card}`를 준다. 괄호 안에는 클래스 하나만 쓴다. 각 선택자에 로컬 클래스가 없으면 BUILD(6)다.

[같은 파일의 클래스 조합](../internal/0134-style-import.md#같은-파일의-클래스-조합)은 `.box { height: 32px } .card { composes: box; color: green }`처럼 쓴다. `styles.card`에 두 클래스 이름이 들어간다. 정의되지 않은 키, 자기 참조, 순환과 전역 조합은 BUILD(6)다. 웹과 모바일 모두 조합 값은 JS에 담고 CSS에는 일반 선언을 남긴다.

[다른 파일의 클래스 조합](../internal/0134-style-import.md#다른-파일의-클래스-조합)은 `.card { composes: box ink from "./base.module.css" }`처럼 쓴다. 프로젝트 루트의 base.module.css가 내보내는 두 이름을 card에 붙인다. 가져오는 파일을 먼저 한 번만 적용한다. 여러 경로에서 같은 파일을 참조하면 Vite의 전처리 결과와 선언 순서가 달라질 수 있다. `ui/panel/card.module.css`에서 `../shared/card.module.css`의 클래스도 조합할 수 있다. 프로젝트 이탈과 심볼릭 링크는 BUILD(6)다.

[로컬 스타일 가져오기](../internal/0134-style-import.md)를 쓰려면 App.css의 첫 줄에 `@import "./theme.css";`를 넣고 같은 폴더에 theme.css를 둔다. `@import 'theme.css';`와 `@import url(theme.css);`도 가능하다. [주소 표기별 비교](../internal/evidence/c02-import-addresses-2026-12-30/README.md)에서 웹은 원문을 유지했고 모바일은 기존 표기와 같은 객체를 생성했다. `@import "./ui/panel/theme.css";`로 가져온 파일 안의 `@import "parts/theme.css";`는 `ui/panel/parts/theme.css`를 가리킨다. 웹에서는 app.css와 자식 파일을 폴더 구조까지 유지해 배포한다. 모바일에서는 같은 스냅샷에서 읽는다. 최대 32개, 합계 1 MiB로 제한한다. App.css 또는 자식 파일 한 곳에서 마지막 가져오기 뒤에 [로컬 TTF](../internal/0132-graph-fonts.md)를 한 번 선언할 수 있다. 웹 배포에는 글꼴 파일도 포함한다. 조건부 참조, 외부 주소, 순환과 중복, 글꼴 선언 두 개 이상은 BUILD(6)다. 그래프에서는 가져오기·글꼴·배경에서 허용한 URL 함수 이외의 주소와 역슬래시 표기를 거절한다. [여백과 로딩 순서](../internal/evidence/x01-import-2026-12-28/README.md)를 확인했다.

모바일 결과에는 native, renderer, embedded도 포함한다. 대상 플랫폼의 네이티브 도구가 필요하다. 설정 파일에 renderer가 document로 명시된 React 앱에서만 --embed를 받는다. 다른 대상과의 조합은 USAGE(2), 네이티브 도구 누락은 TOOLCHAIN(4), 직렬화한 그래프의 8 MiB 초과는 BUILD(6)다. 기본 단일 번들과 dev는 그대로 사용한다. 부팅에 사용한 그래프를 실행 중에 교체하거나 OTA 설치본으로 대체하는 동작은 포함하지 않는다.

## 서명한 문서 앱 시작

**0.1.0-draft** · Android ARM64 AVD와 iOS ARM64 시뮬레이터 · [호스트 내부 계약](../internal/0133-ota-gpu.md)

[개발용 대상 설정](ota-recovery.md#개발용-서명-예제)과 같은 모양의 target.json을 준비한다. 먼저 공개키를 결정하고, 내장 앱 빌드가 끝난 다음 이 출력의 manifest.json을 기준으로 후보를 서명한다. 설치한 앱은 유지한 채 갱신 파일만 바꾼다.

```sh
node packages/cli/src/main.mjs graph --embed --ota-preview ./target.json --max-wire-bytes 131072 --max-staging-bytes 2097152 --project notes --platform android --out builtin --app-id net.example.app --runtime-id runtime:test
```

- 선택 인자 --max-wire-bytes는 이 앱이 시작할 때 읽는 [서명된 전송 파일 한 개](../internal/0133-ota-gpu.md#앱별-파일-한도)의 최대 바이트 수다. 예시는 128 KiB다. 생략하면 264 MiB를 유지한다. 1~276824064의 십진 정수만 허용한다. --embed와 --ota-preview가 모두 필요하다. 이 한도는 앱에 넣으며 공유하는 target.json 파일에는 쓰지 않는다.
- 2026-12-30부터 --max-staging-bytes로 [후보 한 건을 설치할 때 새로 쓸 공간](../internal/0133-ota-gpu.md#앱별-설치-공간)을 정할 수 있다. 예시는 전송 파일 128 KiB, 추가 기록 2 MiB다. 각 한도는 독립적이다. --embed와 --ota-preview를 함께 지정하고 0~18446744073709551615 사이의 십진 정수를 공백·부호·선행 0 없이 한 번만 쓴다. 잘못된 인자는 USAGE(2), 공유 대상 설정에 maxStagingBytes를 넣으면 PROJECT(3)다.
- 생략하면 기기의 여유 공간 검사와 기존 형식 한도만 적용한다. 0이면 업데이트 설치에 필요한 상태 파일도 새로 기록할 수 없어 새 후보를 설치하지 않는다. 내장 앱, 승인한 버전의 재시작과 복구는 계속 가능하다. 바이트 한도를 바꾸려면 앱을 다시 빌드한다.
- 새 객체와 그래프, 교체할 상태 파일별로 디스크 블록 단위로 올려 계산한다. [그대로 재사용할 수 있는 파일](../internal/evidence/d04-staging-limit-2026-12-30/README.md)은 새 쓰기에서 제외한다. 이미 받은 전송 파일과 전체 앱 사용량은 별개다. pack-local --dry-run만으로 기기마다 필요한 저장량을 알 수 없다.
- 앱에서 허용한 크기보다 큰 파일은 적용하지 않고 기존 부팅 순서를 따른다. 파일을 기기로 옮기기 전에는 [pack-local --dry-run](#ota-변경-파일-전송)에 같은 한도를 지정해 확인할 수 있다. 미리보기 앱은 이미 기기에 복사된 파일을 사용하므로 이 설정만으로 네트워크 사용량을 제한할 수 없다.
- iOS에서는 platform을 ios, architecture를 arm64로 설정하고 명령에도 --platform ios를 준다. 출력 경로는 새 디렉터리를 쓴다. 대상, 채널, 데이터 버전, 키 ID와 공개키만 허용한다. 개인키를 넣지 않는다. 검증 설정은 링크를 거치지 않는 최대 32 KiB UTF-8 JSON 일반 파일이다. [JSON 입력 규칙](ota-recovery.md#json-입력을-고칠-때)에 어긋나는 BOM, 중복 필드와 공개키 숫자 표기 오류도 PROJECT로 거부한다. 앱과 대상 불일치, 정수 32바이트 이외의 공개키, 추가 필드는 PROJECT 오류다.
- 네트워크, 일반 설정 저장소, 플랫폼 상태와 링크가 꺼진 React 문서 앱에서만 선택한다. 앱이 필수 기능을 준비한 뒤 텍스트가 있는 `<p id="spinon-ota-ready">` 하나를 렌더링해야 한다. 갱신본은 이 신호를 매번 확인한다. 시작 도중 앱을 종료하면 다음 시작에 복구한다.
- [pack-local](#ota-변경-파일-전송)의 결과를 정지한 앱의 전용 경로에 임시 이름으로 복사하고 같은 폴더에서 spinon-update.spu로 교체한다. Android는 files, iOS는 Library/Application Support다. 앱을 시작하면 파일을 확인하고, 서명된 후보가 유효할 때만 시험 실행한다. [두 플랫폼에서 반복하는 전체 예제](../../packages/cli/scripts/check-ota-app.mjs)는 검증 마지막에 자기 앱의 상태를 손상시켜 내장 복구를 확인한 뒤 설치한 테스트 앱을 지운다. 전용 가상 기기에서 실행한다.

## 로컬 OTA 발행과 수신

**개발 명령** `0.1.0-draft` · macOS 개발 호스트에서 검증 · Node 24와 저장소의 Rust 도구 필요

[서명 예제](ota-recovery.md#개발용-서명-예제)의 내장 그래프, 서명된 후보와 신뢰 설정으로 실행한다. graph로 만든 같은 대상의 두 빌드가 필요하다.

```sh
node packages/cli/src/main.mjs publish-local --store ./registry --config ./target.json --base ./builtin --graph ./candidate --max-wire-bytes 1048576 --json
node packages/cli/src/main.mjs pull-local --store ./registry --config ./target.json --base ./builtin --out ./received --json
```

- 두 명령 모두 저장소와 기준 디렉터리, 신뢰하는 로컬 JSON 설정 파일을 명시한다. 설정은 applicationId·platform·architecture·runtimeId·feature·channel·keyId·dataVersion 문자열과 publicKey 32바이트 정수 배열을 받는다. 설정은 64 KiB 이하의 일반 파일이다. 개인 키를 전달하지 않는다.
- 저장소의 [채널 이름이 중복된 이력](../internal/0110-local-publisher.md#채널-이름이-중복된-이력)을 읽으면 발행, 수신과 정리는 PROJECT(3)와 error.details.reason 값 State를 반환한다. 같은 대상을 서로 다른 JSON 이스케이프로 표기한 경우도 포함한다. 이력이 손상되었다면 신뢰하는 원본과 대조해 복원한 뒤 다시 시도한다.
- publish-local의 선택 옵션 --max-wire-bytes는 해당 발행 한 번에만 적용한다. 예시는 1 MiB다. [저장 전 크기 확인](../internal/0118-ota-stream.md#저장-전-크기-확인)과 같은 기준과 후보, 같은 한도를 지정한다. 1~276824064의 10진 정수만 허용하며 잘못된 표기는 USAGE(2)다. 묶음이 한도와 같으면 허용하고 초과하면 저장소를 열기 전에 PROJECT(3), error.details.reason 값 Size로 중단한다. 정확한 초과량은 pack-local --dry-run으로 확인한다. 생략 시 발행 전에 별도 압축이나 크기 비교를 하지 않는다. 앱의 한도는 따로 설정한다. [발행과 재시도 확인](../internal/evidence/d03-publish-wire-2026-12-29/README.md)
- 발행은 현재 기준과 서명·실제 파일이 일치해야 한다. 성공 응답에는 baseSnapshotId, snapshotId, sequence, writtenObjects, reusedObjects, affectedScope가 있다. 잠금 경합 시 다시 조회한다. 기준이 달라졌다면 새 기준과 후보를 준비해야 한다.
- 수신은 새 폴더에 [설치기](ota-recovery.md)가 읽는 다음 버전 하나를 쓴다. updated가 true이면 snapshotId와 기준에서 재사용한 reusedObjects, 저장소에서 읽은 fetchedObjects를 반환한다. 최신이면 updated는 false, snapshotId는 null이고 폴더를 만들지 않는다. 자동 설치하지 않는다.
- 필수 옵션 누락은 USAGE(2), 설정·서명·파일 오류는 PROJECT(3), Rust 도구 실행 실패는 TOOLCHAIN(4), 기준·순번·잠금·만료 오류는 STALE(8)이다. [저장소 제약](../internal/0110-local-publisher.md)과 [실행 결과](../internal/evidence/d03-local-publisher-2026-12-28/README.md)를 참조한다.

[도구 응답의 UTF-8 검사](../internal/0110-local-publisher.md#응답의-utf-8-원문)는 잘못된 바이트를 포함한 Cargo 출력에 `BuildReport`, 발행기 응답에 `InvalidJson`을 반환한다. 예를 들어 `pull-url`에서 응답의 스냅샷 이름이 깨졌으면 종료 코드 4와 `TOOLCHAIN`을 보고하고 결과 폴더를 공개하지 않는다. 정상적으로 인코딩된 대체 문자 U+FFFD는 이름에 그대로 남는다.

로컬 OTA 명령은 빌드한 발행기를 명령별 임시 디렉터리에 복사해서 실행한다. 실행 가능한 임시 저장 공간이 필요하다. 병렬 빌드 중 원본이 잠시 사라지면 [실행 전 복사](../internal/0110-local-publisher.md#실행-전-복사)만 최대 네 번 더 시도한다. 임시 폴더 생성 실패, 공간 부족이나 권한 오류는 즉시 Prepare로 보고한다. 발행 도구의 응답과 종료 상태가 맞아야 성공한다. 도구 응답이 비었거나 잘못된 경우 등에는 [실행 오류의 세부 분류](../internal/0110-local-publisher.md#발행-도구의-응답-판정)를 `error.details.reason`에 담는다. 이미 저장했을 수 있어 자동으로 재실행하지 않는다. [실패와 정상 응답 비교](../internal/evidence/d03-publisher-reports-2026-12-30/README.md)

## 로컬 발행 저장소 정리

개발 중 발행을 중단해 남은 파일을 조사한다. [발행 이력의 보존 기준](../internal/0110-local-publisher.md#미참조-파일-정리)에 따라 발행 대상 각각의 공개 키 설정을 준비한다. targets.json은 예를 들어 `["stable.json","beta.json"]`이다. 상대 경로의 기준은 목록 파일이 있는 폴더다. 각 파일은 위 target.json 형식을 사용한다. 목록과 각 설정은 파일마다 최대 64 KiB이고 목록 길이는 1~256이다.

```sh
node packages/cli/src/main.mjs gc-local --store ./registry --targets ./targets.json --json
node packages/cli/src/main.mjs gc-local --store ./registry --targets ./targets.json --apply --json
```

2026-12-30 · 0.1.0-draft · [정리 중 파일 교체](../internal/0119-ota-storage.md#정리-목록을-만든-뒤-파일이-바뀌면)를 검사한다. 예를 들어 목록을 만든 뒤 같은 이름의 객체 내용이 바뀌어 삭제 직전 검사에서 불일치하면 PROJECT와 종료 코드 3을 반환한다. 이미 정리한 그래프는 복원하지 않는다. 이력과 파일을 점검한 뒤 --apply를 빼고 다시 조회한다.

기본은 조회다. --apply를 붙인 명령은 잠금 안에서 다시 검사해 정리한다. 결과는 적용 여부 applied, 대상 수 targets, 그래프 수 graphs, 객체 수 objects, 파일 길이 합 logicalBytes다. 잠금 충돌은 STALE과 종료 코드 8, 목록·저장소·서명·파일 오류는 PROJECT와 3이다. 진행 도중 입출력 오류가 발생하면 다시 조회한다. 개발용 발행 경로에서만 사용한다. [검사 결과](../internal/evidence/d03-publisher-storage-2026-12-28/README.md)

## OTA 변경 파일 전송

**개발 명령** `0.1.0-draft` · [전송 규칙](../internal/0118-ota-stream.md) · [재현 결과](../internal/evidence/d04-stream-2026-12-28/README.md)

```sh
node packages/cli/src/main.mjs pack-local --config ./target.json --base ./builtin --graph ./candidate --dry-run --max-wire-bytes 1048576 --json
node packages/cli/src/main.mjs pack-local --config ./target.json --base ./builtin --graph ./candidate --out ./next.spu --max-wire-bytes 1048576 --json
node packages/cli/src/main.mjs pull-url --config ./target.json --base ./builtin --url "$UPDATE_URL" --out ./received --timeout-ms 30000 --max-wire-bytes 1048576 --json
```

- 두 명령에 선택 인자 --max-wire-bytes를 지정하면 해당 묶음 한 개의 최대 본문 크기를 바이트로 제한한다. 예시는 1 MiB다. 생략하면 264 MiB다. 선행 0, 부호, 소수점이나 공백 없이 1~276824064의 정수로 지정한다. 서명과 그래프도 포함하며 원본 객체는 압축된 경우 압축 뒤 길이로 센다. HTTP 헤더와 재시도 트래픽은 포함하지 않는다.
- [상한 검사](../internal/0118-ota-stream.md#개발-명령의-전송량-상한)는 길이가 같은 경우 성공할 수 있다. 초과하면 PROJECT, details.reason이 Size이고 종료 코드는 3이다. 옵션 오류는 USAGE와 2다. 기존 출력에 덮어쓰지 않는다.
- pack-local의 --dry-run은 저장할 묶음의 크기를 미리 확인한다. --out과 함께 쓰면 USAGE로 거부한다. 기준, 서명과 후보를 검증하고 실제와 같은 압축을 실행한다. 묶음 파일을 만들거나 채널을 갱신하지 않는다. 결과에는 dryRun이 true로 표시되며 maxWireBytes와 남는 바이트 수 remainingBytes를 추가한다.
- [크기 내역](../internal/0118-ota-stream.md#전송량-세부-내역)은 --dry-run의 data.sizes에서 읽는다. metadataBytes에 객체 본문의 payloadBytes를 더하면 전송량이다. targetBytes는 재사용한 원본까지 포함하며 reusedBytes와 gzipSavingsBytes는 각각 재사용한 원본과 압축으로 줄인 용량이다. 앱 한도 초과로 실패하면 같은 내역을 error.details.sizes에서 확인한다.
- 예를 들어 [측정한 묶음](../internal/evidence/d03-measure-2026-12-29/README.md)이 99,285바이트이고 지정한 한도가 99,284바이트면 종료 코드는 3이다. error.details에 reason이 Size, wireBytes가 99285, maxWireBytes가 99284, excessBytes가 1로 나온다. 형식 한도 이내에서 측정을 마친 경우에만 초과량을 계산한다. 실제 저장은 상한을 넘기기 전에 멈춘다.
- [출력 보존과 공간 부족](../internal/evidence/d03-publish-output-2027-01-01/README.md) · macOS와 Linux에서 `pack-local`과 `pull-local`은 출력과 같은 상위 경로에서 준비를 마치고 이름을 확보한다. 이미 같은 이름이 있으면 교체하지 않는다. 파일 시스템이 덮어쓰기 없는 이동을 지원해야 한다. `pull-url`은 검증기 저장 이후에도 응답과 보고서 확인을 끝내야 결과를 옮긴다.
- JSON 응답에서 전송량 한도는 `Size`, 발행기가 보고한 저장 공간 부족이나 수신 폴더 생성·이동 중의 할당량 초과와 공간 부족은 `InsufficientSpace`다. 두 경우 모두 PROJECT(3)이다. 실행 도구를 임시 폴더에 준비할 공간이 부족하면 TOOLCHAIN(4), `Prepare`와 임시 저장 공간 안내를 반환한다. 전송량을 늘려도 저장 공간 문제는 해결되지 않는다.
- pack-local은 기존 [서명](ota-recovery.md#개발용-서명-예제)과 기준을 확인한 뒤 변경된 객체를 새 파일에 묶는다. 채널 발행과 서버 업로드는 별도다.
- pull-url의 [로컬 검증 도구](../internal/0110-local-publisher.md#수신-도구의-출력-크기)가 8 MiB를 넘는 결과를 출력하면 수신을 중단한다. TOOLCHAIN(4)과 `error.details.reason`의 `OutputLimit`은 검증 도구를 확인해야 한다는 뜻이다. `--max-wire-bytes`를 높여도 이 한도는 바뀌지 않는다.
- 2026-12-31 · macOS와 Linux에서 위 pull-url 명령의 수신을 Ctrl+C로 중단하거나 프로세스에 SIGINT, SIGTERM 또는 SIGHUP을 보내면 [검증기와 임시 폴더를 정리](../internal/0118-ota-stream.md#수신-명령을-직접-취소할-때)한 뒤 처음 받은 신호로 종료한다. --json을 지정해도 이때는 응답이 없다. 이동 직전에 취소를 확인하면 결과를 공개하지 않는다. 이동 요청 뒤에는 완료된 파일이 남을 수 있다. 재시도 전에는 --out 경로를 확인한다.
- 검증기가 업데이트를 거부하면 `error.message`에 [확인할 항목](../internal/evidence/d03-download-entry-2027-01-01/README.md)을 표시한다. 예를 들어 스냅샷 또는 앱 진입점이 맞지 않으면 PROJECT(3)과 `error.details.reason`의 `Incompatible`을 유지한다. 채널·키 ID·데이터 버전 등 다른 조건도 같은 사유가 될 수 있다. `Graph(Incompatible)`는 앱 ID·플랫폼·아키텍처·런타임 ID를 대조할 때 발생한다. 서명은 `Signature`, 매니페스트의 지문은 `Integrity`, 객체의 길이·지문은 `Graph(Integrity)`로 구분한다. 자동 처리는 메시지 문구 대신 사유를 사용한다.
- pull-url은 [수신이 중단되면](../internal/0118-ota-stream.md#수신을-중단할-때) 해당 검증기를 종료하고 임시 폴더를 정리한다. 기한 초과는 Timeout, 본문이 끝나기 전 연결이 끊기면 Interrupted다. 먼저 확인한 크기 초과나 서명 거절 사유는 유지한다. 검증기 실행 파일이 없거나 실행 권한이 없으면 TOOLCHAIN(4)의 Unavailable이다. 실패한 뒤 해당 경로에 파일이나 폴더가 없으면 같은 경로로 다시 요청할 수 있다. 자동으로 다시 받지 않는다.
- pull-url에서 [전송량 한도로 수신을 멈추면](../internal/0118-ota-stream.md#수신-중단-시점의-크기) error.details에 reason이 Size로 표시된다. maxWireBytes는 적용한 한도다. source가 content-length이면 declaredBytes는 서버의 선언값이며 안전한 정수로 표시할 수 있을 때만 제공한다. source가 body이면 observedBytes는 한도를 넘긴 조각까지 확인한 본문 크기다. 예를 들어 7바이트 한도로 8바이트를 확인했다면 최종 파일 길이는 아직 알 수 없다.
- pull-url은 환경 변수 UPDATE_URL에 지정한 묶음 한 개를 받아 기준의 객체와 합친다. 신뢰 설정과 기준은 로컬에서 지정한다. 인증 정보·조각이 없는 HTTPS와 시험용 127.0.0.1 또는 [::1]의 HTTP만 받는다. HTTP 200과 원본 전송만 허용한다. 부분 응답·리디렉션·HTTP 수준 압축은 거부한다. 제한 시간은 기본 30,000밀리초이며 1~300,000 사이 정수다. Rust 도구 빌드 시간은 별도다. 전송과 검증이 끝나면 새 폴더에 설치 원본을 공개한다. 이미 사용 중인 출력 경로는 [요청 전 확인](../internal/0118-ota-stream.md#수신-경로-확인)에서 PROJECT와 종료 코드 3으로 거절한다. 수신 도중 같은 경로가 생겨도 덮어쓰지 않는다. 자동 활성화하지 않는다.
- 응답에는 snapshotId, 전송 바이트 수 wireBytes, 수신 객체 수 fetchedObjects, 재사용 수 reusedObjects, gzipObjects와 수신 객체의 원본 크기 합 fetchedBytes가 있다. 주소·옵션은 USAGE(2), 전송·파일·검증 실패는 PROJECT(3), 도구 빌드는 TOOLCHAIN(4), 만료는 STALE(8)로 구분한다.

### JS 모듈 수락과 정리

0.1.0-draft · 비공개 React 문서 개발 앱 · Vite와 Rspack · 웹, Android, iOS

```sh
cp -R packages/cli/examples/hot ./hot-demo
node packages/cli/src/main.mjs dev --project ./hot-demo --platform web --bundler rspack
```

버튼을 한 번 누르고 [label.js](../../packages/cli/examples/hot/label.js)의 version을 A에서 B로 바꿔 저장한다. A→B A 수락 1이 보인다. D로 바꾸면 이전 처리기가 예외를 던져 전체 재시작하고 D 0이 된다. 웹에서는 페이지를 다시 열고 모바일에서는 앱 프로세스를 다시 시작한다. 교체는 일반 React 렌더링을 거치며 별도 접근성 이벤트를 추가하지 않는다.

의존성 없는 상대 경로 js·ts 파일의 이름 지정 내보내기를 사용한다. 파일 최상위의 `if (import.meta.hot) { ... }`에서 `import.meta.hot.dispose(data => { ... })`와 `import.meta.hot.accept(next => { ... })`를 직접 한 번씩 등록한다. 두 함수는 동기이며 반환값을 사용하지 않는다. 정리할 때 받은 객체는 다음 평가의 `import.meta.hot.data`와 같다. 수락할 때는 새 내보내기를 받는다. CSS만 고치면 두 함수 모두 실행되지 않는다. [입력과 실패 경계](../internal/0116-react-refresh.md#js-모듈-수락과-정리) · [검증 기록](../internal/evidence/x11-hot-2026-12-28/README.md)

## 문서 앱의 글꼴

0.1.0-draft · React · Vite와 Rspack · 웹 청크 및 Android·iOS 내장 그래프

```sh
node packages/cli/src/main.mjs create font-demo --renderer document
cp tests/fixtures/resources/c15/Ahem.ttf font-demo/face.ttf
printf '%s\n' '@font-face { font-family: "Ahem"; src: url("./face.ttf") format("truetype"); }' 'p { font-family: "Ahem"; font-size: 20px; }' >font-demo/App.css
printf '%s\n' 'export default function App() {return <p>XXXX</p>}' >font-demo/App.jsx
node packages/cli/src/main.mjs build --chunks --project font-demo --platform web --out font-web
node packages/cli/src/main.mjs graph --embed --project font-demo --platform android --app-id dev.spinon.notes --runtime-id runtime:0.1.0 --out font-android
```

웹 폴더를 HTTP로 제공하면 app.css와 face.ttf를 읽는다. 모바일은 시작할 때 내장 글꼴을 등록한다. 네 글자가 합쳐진 띠의 폭은 약 80 CSS px다. 테스트 글꼴은 검증용이며 일반 앱에는 배포 가능한 파일을 준비한다. 프로젝트 안의 1 MiB 이하 TTF 한 개만 지정하고 실제 계열명을 그대로 사용한다. `src: url(assets/fonts/face.ttf)`도 허용한다. [지연 스타일에만 선언한 예](../internal/evidence/c02-asset-paths-2026-12-30/README.md)에서는 첫 화면에 app.css가 필요 없다. 지원 범위를 벗어난 선언, 심볼릭 링크, 읽기 실패와 이름 불일치는 BUILD(6)다. 모바일에서 등록 실패 시 앱을 시작하지 않는다. [형식과 수명](../internal/0132-graph-fonts.md) · [분석](analysis.md#웹-청크와-별도-글꼴) · [동작 근거](../internal/evidence/x01-font-2026-12-28/README.md)

## 위치 지정 선언 검사

0.1.0-draft · 비공개 개발 명령 · [위치 검사 구현](../../packages/cli/src/check-css.mjs) · [SC-DIAG-001 실행 결과](../internal/evidence/s08-css-diagnostic-2026-12-28/README.md)

```sh
node packages/cli/src/main.mjs check-css --file App.css --platform android --json
node packages/cli/src/main.mjs check-css --file unsupported-sticky.css --platform ios --profile RuntimeBlockPositioningV1 --json
```

check-css는 원본 스타일 규칙 또는 선언 목록 한 파일을 읽는다. 플랫폼을 지정한다. 웹은 browser, Android와 iOS는 RuntimeRootHtmlTextPaintV1을 기본으로 쓴다. 모바일은 RuntimeBlockPositioningV1을 명시할 수도 있다. 이 선택은 검사 대상에만 적용된다. 파일은 UTF-8 일반 파일 1 MiB 이하로 제한하고 파일 자체가 심볼릭 링크이면 거부한다.

검사 범위는 position에 직접 쓴 static, relative, absolute, fixed, sticky다. RuntimeBlockPositioningV1에서 sticky는 CSS_POSITION_UNSUPPORTED로 보고한다. 조건에 따라 달라지는 값이나 다른 키워드는 CSS_POSITION_UNKNOWN이다. 원본에 쓰인 선언을 모두 확인하므로 실제로 일치하지 않는 규칙과 뒤에서 덮어쓴 값도 보고한다. 다른 속성의 의미, 선택자 일치, 최종 계산값, sticky가 움직일 수 있는 조상 조건과 화면은 판단하지 않는다.

성공 시 종료 0이며 data에 platform, profile, file, sourceSha256, declarations, positions, diagnostics를 담는다. 오류 시 종료 6과 BUILD를 반환하며 같은 항목을 error.details에 둔다. 진단은 id, severity 값 error, 파일명, 1부터 센 line과 column, message를 포함한다. 열은 UTF-16 단위다. 미지원 위치 값은 property와 value도 담는다. 구문 오류는 CSS_SYNTAX, [검사 가능한 선택자](../../packages/cli/src/css-rules.mjs) 범위 밖은 CSS_SELECTOR, 중첩·at-rule과 두 입력 형식 혼용은 CSS_STRUCTURE, 속성 이름의 이스케이프 등은 CSS_PROPERTY다. 256개를 넘으면 truncated가 참이고 첫 256개만 보낸다. 잘못된 대상은 USAGE, 읽을 수 없는 파일은 PROJECT다.
