# 앱 내부 위치와 방문 기록

**제안 0.1.0-draft** · 저장소 전용 `@spinon/router` 0.1.0 · 첫 공식 지원 버전 미정

선택형 JS 모듈이다. [실행 소스](../../packages/router/src/index.mjs)와 [타입](../../packages/router/src/index.d.mts)은 UI 프레임워크에 의존하지 않는다. 검증한 호스트는 React 19.2.8의 CLI 숫자 버튼, Chrome과 Android 에뮬레이터·iOS 시뮬레이터다. Vite와 Rspack을 사용했다.

```js
import {createMemoryRouter} from '@spinon/router';
const router = createMemoryRouter({routes:['/feed','/feed/42'],initial:'/feed?q=a&q=b#top'});
const stop = router.subscribe(location => console.log(location.href));
router.push('/feed/42?tab=comments');
router.replace('/feed/42?tab=summary');
router.back();
const tags = new URLSearchParams(router.current().search).getAll('q');
stop();
router.close();
```

위 예제에서 tags는 a와 b를 순서대로 담는다. [실행 가능한 App.jsx](../../packages/router/examples/App.jsx)는 웹에서 createBrowserRouter를 쓰며 React의 useSyncExternalStore로 두 환경의 위치를 구독한다.

## 입력과 결과

- createMemoryRouter는 routes 배열과 선택 인자 initial(기본 `/`)을 받는다. createBrowserRouter는 routes와 선택 인자 browser(기본 현재 창)를 받아 현재 URL에서 시작한다. 기존 기록에 다른 소유자가 있으면 덮어쓰지 않는다. 두 함수는 Router를 반환한다.
- routes에는 서로 다른 앱 내부 절대 경로를 등록한다. 쿼리나 해시가 있는 등록은 거부한다. 이동 대상은 `/`로 시작하는 문자열이다. 외부 URL, 역슬래시, 이중 슬래시로 시작하는 주소, 잘못된 퍼센트 표기는 거부한다. [모바일 URL 구현](../internal/0093-url.md) 또는 브라우저 URL로 정규화해 pathname이 일치해야 한다.
- current()는 변경 전까지 같은 읽기 전용 객체를 반환한다. pathname, search, hash, href, key가 있다. href는 출처를 제외한 주소이며 search와 hash는 구분자를 포함하거나 빈 문자열이다. key는 한 방문을 식별하며 인증이나 영구 저장용이 아니다.
- push(to)는 새 항목, replace(to)는 현재 항목을 대체하는 새 키를 만든다. 두 메서드는 방문 기록을 갱신하고 구독자에게 새 위치를 통지한 뒤 그 위치를 반환한다. back()은 이전 앱 항목이 없으면 false, 이동을 요청하면 true를 반환한다. 모바일의 메모리 기록은 즉시 갱신한다. 웹에서는 popstate 수신 시 위치가 바뀌며 그 전에는 다시 이동할 수 없다. GPU 표시 완료는 별도로 확인한다.
- subscribe(fn)은 해제 함수를 반환한다. 초기 호출은 없으며 이동 시 등록 순서대로 호출한다. 해제는 여러 번 해도 된다. 구독자의 예외는 다른 구독자 호출 후 AggregateError로 전달하고 확정된 기록은 유지한다. close()는 구독과 기록 소유권을 해제한다. 웹 브라우저의 방문 기록은 지우지 않는다.
- RouterError.code는 경로 오류 INVALID_URL·ROUTES·UNREGISTERED, 브라우저·소유권 오류 BROWSER·OWNER, 구독자 오류 SUBSCRIBER, 이동 중 BUSY, 종료 후 CLOSED다. 브라우저 기록 쓰기 자체가 실패하면 원래 예외를 전달한다. 다른 소유자의 기록으로 popstate가 발생하면 라우터를 닫고 오류를 알린다.

## 웹에서 기록 저장을 취소한 경우

2026-12-31 · `0.1.0-draft` · [Chrome 전후 비교](../internal/evidence/u10-history-write-2026-12-31/README.md)

브라우저의 `navigate` 처리기가 이동을 취소하면 History 호출은 예외 없이 끝날 수 있다. createBrowserRouter는 첫 기록 생성과 push·replace 후에 현재 URL, 소유자, 방문 키와 깊이를 다시 읽는다. 같은 URL을 다시 방문해도 새 키가 저장되어야 한다.

```js
import {createBrowserRouter, RouterError} from '@spinon/router';

const router = createBrowserRouter({routes: ['/', '/feed']});
const before = router.current();
try {
  router.push('/feed');
} catch (error) {
  if (!(error instanceof RouterError) || error.code !== 'BROWSER') throw error;
  console.assert(router.current() === before);
}
```

- 저장 결과가 요청과 다르면 BROWSER를 던진다. 앱의 현재 위치를 유지하고 구독자에게 알리지 않는다. 시작할 때 실패하면 소유권을 해제한다. 원래 기록이 남아 있다면 다시 시도할 수 있다. 브라우저가 직접 던진 예외는 그대로 전달한다.
- 기록은 한 라우터가 전용으로 쓴다. 정해진 필드 외에 다른 정보가 섞이면 복원이나 다음 쓰기 전에 OWNER로 거부한다. 연결 중에는 저장된 방문 정보와 현재 항목이 일치하는지도 검사한다. 다른 코드의 변경을 되돌리지 않는다. popstate의 방문 정보와 실제 기록이 다르면 라우터를 닫는다.
- 동기 쓰기 중에는 중첩 이동이 BUSY이고 canBack은 false다. 이때 직접 보낸 popstate는 무시한다. 기록을 쓰는 동안 닫힌 라우터는 CLOSED를 던진다. 뒤로 가기 요청 후 popstate를 받기까지의 대기 계약은 그대로다.

## Android 시스템 뒤로 가기

2026-12-28 · `0.1.0-draft` · [예제](../../packages/cli/examples/history/App.jsx) · [두 번들러와 대조군](../internal/evidence/u13-android-back-2026-12-28/README.md)

`router.canBack(): boolean`은 현재 앱이 돌아갈 수 있는 이전 방문 항목이 있는지 반환한다. 이동 후 구독자에서도 읽을 수 있다. 웹에서 popstate 대기 중에는 false다. 종료 뒤에는 CLOSED, 브라우저 기록 소유권이 달라지면 OWNER다. 화면을 구독 중인 React 컴포넌트에서 반환값으로 버튼을 제어한다.

```jsx
{router.canBack() && <button data-spinon-back="true" onClick={() => router.back()}>목록으로</button>}
```

모바일 문서 어댑터는 button의 문자열 true와 클릭 처리기를 확인한다. 지정하지 않으려면 속성을 생략하거나 null을 쓴다. 잘못된 값이나 처리기 누락은 TypeError다. 웹에서는 기존 History를 사용한다. Android는 현재 컨트롤 중 지정한 활성 버튼이 하나이고 화면 영역이 남을 때 콜백을 등록한다. 중복 지정, 비활성 버튼만 있는 경우, 선택 모드와 미지정 상태는 OS 기본 동작을 따른다. 앱이 첫 위치에서 버튼을 해제한다. 앱 일시 중지나 표면 제거 때는 콜백을 해제한다.

내부 C 인터페이스 [spinon_runtime_gpu_host_system_back](../../crates/spinon-ffi/include/spinon_ffi.h)은 controls의 backSequence와 해당 버튼의 id를 받는다. 제출한 화면과 대상이 일치할 때만 클릭 처리기를 한 번 실행하고 다음 장면을 준비한다. 잘못된 인자 또는 지난 화면의 요청은 거부한다. 새 화면은 호스트가 그린 뒤에 표시된다. [대상 재검사](../../crates/spinon-ffi/src/runtime_gpu/ffi/controls/back.rs)에서 버튼의 중앙 좌표나 별도 방문 스택을 사용하지 않는다.

## iOS 왼쪽 가장자리

2026-12-28 · `0.1.0-draft` · [비교 실행](../internal/evidence/u13-ios-back-2026-12-28/README.md)

iOS 문서 앱은 위와 같은 버튼과 현재 장면의 번호를 사용한다. 앱 표면의 왼쪽 0~16포인트에서 시작한 한 손가락 이동 중 오른쪽이 우세하고, 손을 놓을 때 가로 변위가 화면 너비의 1/4 이상이면서 세로 변위보다 크면 뒤로 가기를 요청한다. 중앙에서 시작하거나 짧은 수평 이동, 취소한 제스처, 이전 장면과 비활성 앱은 처리하지 않는다. 세로 이동은 문서 스크롤이 맡는다. 버튼을 지정하지 않은 루트는 유지된다. iOS 내비게이션 컨트롤러의 전환 애니메이션은 포함하지 않는다.

## 앱 링크 받기

2026-12-28 · 0.1.0-draft · [설정과 예제](../../packages/cli/examples/incoming/spinon.json) · [실행 소스](../../packages/cli/examples/incoming/App.jsx) · [비교 결과](../internal/evidence/u13-incoming-2026-12-28/README.md)

모바일 문서 앱에서 [linkScheme 설정](cli.md#모바일-문서-앱의-링크)을 넣고 다음처럼 링크를 받을 라우터를 지정한다. 예제 주소는 `spinon-feed://app/feed/42?tab=comments`다. 웹은 같은 경로와 쿼리를 브라우저 주소로 사용한다.

```js
const routes = ["/", "/feed", "/feed/42", "/missing"]
const router = createMemoryRouter({ routes, links: { notFound: "/missing" } })
```

- 기본값은 수신하지 않는다. links를 지정하면 등록된 경로 notFound가 필요하다. 잘못된 설정에는 ROUTES 또는 UNREGISTERED, 다른 수신자가 있으면 OWNER 오류를 낸다. close()가 소유권을 반환한다. 설정만으로 앱의 버튼이나 구독자가 생기지 않는다.
- 모바일 호스트는 앱 빌드에 등록한 스킴, 정확한 `://app/`과 인코딩한 주소 전체 2,048바이트까지 받는다. 공백과 비ASCII 입력은 퍼센트 인코딩을 사용한다. 일치하지 않는 스킴·호스트, 길이 초과와 원시 제어 문자는 라우터에 전달하지 않는다. 운영체제가 주소를 먼저 변환할 수 있다.
- 받은 내부 경로가 미등록이거나 파싱할 수 없으면 notFound를 사용한다. 인코딩된 제어 문자, 경로의 인코딩된 슬래시·역슬래시·퍼센트, 점 한 개나 두 개의 경로 조각도 거절한다. 쿼리와 해시는 기존 내부 경로 규칙을 따른다.
- 링크 시작은 첫 위치를 교체한다. 실행 중에는 현재 href와 같으면 키를 유지하고 다른 주소면 추가한다. 표면이 없을 때는 마지막 유효 입력 한 개를 다음 배치에서 전달한다. Android는 VIEW 인텐트, iOS는 시작 옵션과 앱 열기 콜백을 받는다. 시스템이 같은 주소를 거듭 전달해도 연속한 동일 주소가 쌓이지 않는다.
- 사용자 정의 스킴의 발신자와 소유자는 검증하지 않는다. 앱은 들어온 경로에 인증·권한 검사를 따로 적용한다. 민감한 내용을 URL에 넣지 않는다. 이 계약은 React 19.2.8 문서 앱의 두 번들러로 검사했다. 공개 도메인 연결·타사 라우터와 기기 간 복원은 확인하지 않았다.

## 화면 제목

2026-12-28 · 0.1.0-draft · [화면 이동 예제](../../packages/cli/examples/history/App.jsx) · [상태별 동작 근거](../internal/evidence/u10-title-2026-12-28/README.md)

모바일 문서 앱이 현재 화면의 제목 문단에 id로 spinon-screen-title을 지정한다. 웹은 같은 문구로 문서 제목을 설정하고 접근성 역할을 선언한다.

```jsx
const web = typeof window !== "undefined"
useLayoutEffect(() => {
  if (web) window.document.title = title
}, [title, web])
return <p id="spinon-screen-title" {...(web ? {role:"heading","aria-level":1} : {})}>{title}</p>
```

| 실행 환경 | 표면과 수명 |
| --- | --- |
| Chrome 159 | 예제 앱의 현재 위치를 구독해 document.title과 단계 1 제목을 갱신한다. |
| Android 문서 앱 | [제목 요소와 화면 영역 이름](https://developer.android.com/reference/android/view/View)을 갱신한다. 이전 문단을 재사용해도 지정이 사라지면 역할을 제거한다. |
| iOS 문서 앱 | 현재 제목에 [제목 특성](https://developer.apple.com/documentation/uikit/uiaccessibilitytraits/header)을 지정하고 뷰 컨트롤러 제목을 갱신한다. 활성 화면에서 제목이 바뀌고 해당 요소가 보이면 [화면 변경 알림](https://developer.apple.com/documentation/uikit/uiaccessibility/notification/screenchanged)을 요청한다. |

모바일의 [화면 컨트롤](../../crates/spinon-ffi/src/runtime_gpu/ffi/controls.rs)은 레이아웃 상자가 있는 문단 중 하나만 지정돼 있고 접근성 이름이 공백이 아니면 해당 항목에 screenTitle을 true로 보낸다. 이름은 aria-label 또는 문단 내용이다. 지정이 없거나 중복·공백이면 제목을 해제한다. 화면에서 벗어난 컨트롤은 OS 탐색에서 제외한다. [C 인터페이스](../../crates/spinon-ffi/include/spinon_ffi.h)의 반환 버퍼는 기존과 같이 렌더 큐에서 읽고 한 번 반납한다. 기존 앱에서 이 id를 다른 의미로 사용했다면 이름을 바꾼다. 앱의 소리 출력이나 포커스 위치를 보장하지 않는다.

## 외부 링크

2026-12-28 · 0.1.0-draft · [빌드 설정](cli.md#외부-주소-열기) · [입력 예제](../../packages/cli/scripts/external-input.jsx) · [세 환경의 결과](../internal/evidence/u13-external-2026-12-28/README.md)

```json
{
  "schemaVersion": 1, "renderer": "document", "entry": "App.jsx",
  "externalLinks": ["https://example.org/help?topic=feed#top"]
}
```

```jsx
<a href="https://example.org/help?topic=feed#top">피드 도움말</a>
```

- 등록 주소는 2,048바이트 이하, 공백 없는 ASCII 문자열로 정규화된 HTTPS URL이다. 사용자 정보, 잘못된 퍼센트 표기와 제어 문자는 거절한다. 로컬 시험에서는 명시적 포트가 있는 http://127.0.0.1도 허용한다. 정규화한 URL에서 생략되는 기본 포트와 0은 사용할 수 없다.
- 웹에서는 브라우저의 기본 링크 정책을 사용한다. 모바일 문서 앱에서 externalLinks가 있으면 링크를 탭한 장면의 href와 등록 주소를 문자열 전체로 대조한다. 경로·쿼리·해시까지 같아야 한다. 확인창의 취소는 현재 화면을 유지한다. 목록에 없는 주소는 거절 안내를 표시한다. 이 두 경우와 열기 모두 외부 링크의 앱 클릭 처리기를 중복 호출하지 않는다. 해시·검색 조건 또는 단일 슬래시로 시작하는 내부 주소는 앱의 처리기를 사용한다.
- 열기를 선택하면 Android는 [브라우저로 처리할 수 있는 인텐트](https://developer.android.com/training/basics/intents/sending), iOS는 [UIApplication 열기](https://developer.apple.com/documentation/uikit/uiapplication/open(_:options:completionhandler:))를 사용한다. 처리 가능한 앱이 없을 때는 오류 안내를 요청한다. 브라우저 설정과 운영체제의 앱 선택, 목적지의 다른 주소로 이동은 앱이 제어하지 않는다. URL에 비밀이나 자격 증명을 넣지 않는다.
- [렌더 큐의 조회](../../crates/spinon-ffi/src/runtime_gpu/ffi/controls/link.rs)는 실제 제출한 장면과 같은 문서의 연결된 요소부터 링크 조상까지 확인한다. [C 인터페이스](../../crates/spinon-ffi/include/spinon_ffi.h)의 link_at은 물리 픽셀 좌표 두 개를 받는다. 대상이 없거나 장면이 바뀌면 null이다. 잘못된 값에는 빈 문자열을 반환할 수 있다. 반환한 문자열은 controls_free로 한 번 반납한다. 네이티브 호스트는 빌드에 포함한 값만 열기에 사용한다.
- 기존 앱이 외부 주소 클릭 처리기로 화면을 변경했다면 externalLinks를 켜기 전에 그 동작을 별도 버튼으로 옮긴다. 현재 확인한 범위는 React 19.2.8 문서 앱, Vite와 Rspack, Chrome 및 두 모바일 가상 장치다.

## Svelte 컴포넌트

2026-12-28 · 0.1.0-draft · Svelte 5.63.0 · [전체 예제](../../packages/cli/examples/incoming-svelte/App.svelte) · [빌드와 화면 근거](../internal/evidence/x17-svelte-2026-12-28/README.md)

```svelte
<script>
  import { onDestroy } from 'svelte';
  import { createMemoryRouter, createBrowserRouter } from '@spinon/router';
  import { routeStore, routeLink } from '@spinon/router/svelte';

  const routes = ['/', '/feed'];
  const router = typeof window === 'undefined'
    ? createMemoryRouter({routes})
    : createBrowserRouter({routes});
  const route = routeStore(router);
  const to = '/feed?q=1&q=2#list';
  const follow = routeLink(router, to);
  onDestroy(router.close);
</script>
<p>{$route.href}</p>
<a href={to} onclick={follow}>목록 열기</a>
{#if $route.canBack}
  <button data-spinon-back="true" onclick={()=>router.back()}>이전 화면</button>
{/if}
```

- [routeStore](../../packages/router/src/svelte.mjs)는 기존 라우터 하나의 위치와 canBack을 동결된 값으로 전한다. [Svelte 스토어의 구독 규약](https://svelte.dev/docs/svelte/stores#Store-contract)에 따라 subscribe는 현재 값을 즉시 통지하고 해제 함수를 반환한다. 최초 통지에서 예외가 나면 구독을 제거한 뒤 예외를 전달한다. Svelte의 자동 구독이 끝나도 라우터의 수명은 생성자가 관리한다. 루트에서 생성했다면 파괴 시 닫는다.
- routeLink(router, to, {replace})는 앵커 클릭 처리기를 만든다. 기본은 push, replace가 true이면 현재 항목 교체다. href에도 같은 등록 경로를 넣는다. 일반 클릭은 기본 동작을 막고 이동한다. 웹에서는 다른 창, 다운로드, 수정 키, 기본 동작이 이미 취소된 이벤트, 보조 버튼을 가로채지 않는다. [모바일의 승인된 탭](../internal/0144-button-click.md#내부-링크와-처리기-인자)에서도 이미 취소한 클릭은 이동하지 않는다. 이전의 인자 없는 호출은 유지한다. 잘못된 경로·종료된 기록은 기존 RouterError 규칙을 따른다.
- Vite와 Rspack의 Chrome, Android AVD, iOS 시뮬레이터에서 확인했다. 앱 링크는 [수신 설정](#앱-링크-받기)과 같은 방식이다. 이 모듈은 Svelte 컴포넌트의 구독과 내부 링크를 제공한다. SvelteKit의 파일 경로, 서버 처리, load, $app/navigation과 별도 라우팅 라이브러리는 포함하지 않는다.

## React Router 연결

2026-12-28 · 0.1.0-draft · React 19.2.8과 React Router 7.18.4 · [중첩 경로와 로더 예제](../../packages/cli/examples/incoming-react-router/App.jsx) · [검사 결과](../internal/evidence/x17-react-router-2026-12-28/README.md)

React 문서 앱에서 프로젝트 의존성으로 react-router 7.18.4를 설치한다. 앱이 만든 데이터 라우터 한 개를 [connectReactRouter](../../packages/router/src/receiver.mjs)에 넘긴다. 모바일에는 [createMemoryRouter](https://reactrouter.com/api/data-routers/createMemoryRouter), 웹에는 createBrowserRouter를 사용한다. [RouterProvider](https://reactrouter.com/api/data-routers/RouterProvider)는 react-router에서 가져온다. react-router/dom 진입점과 ReactDOM은 모바일에 포함하지 않는다.

```jsx
import {createMemoryRouter, RouterProvider, useLocation} from 'react-router';
import {connectReactRouter} from '@spinon/router';

function Page() {
  const {pathname} = useLocation();
  return <div>
    <p>{pathname}</p>
    <a {...bridge.link('/feed')}>목록</a>
    {bridge.canBack() && <button data-spinon-back="true" onClick={bridge.back}>이전 화면</button>}
  </div>;
}
const routes = ['/', '/feed', '/missing'];
const data = createMemoryRouter(routes.map(path=>({path,element:<Page/>})));
const bridge = connectReactRouter(data,{routes,links:{notFound:'/missing'},
  onError() { console.error('이동 실패'); }});
export default function App() { return <RouterProvider router={data}/>; }
```

- [타입](../../packages/router/src/index.d.mts)의 routes는 허용한 최종 경로 목록이다. 예제의 feed/:id는 /feed/42만 열도록 등록했다. 검색과 조각을 보존한다. 모바일의 links는 [수신 설정](#앱-링크-받기)을 따른다. 웹에서는 links를 생략한다. 초기 위치는 새 기록의 단일 항목으로 둔다.
- 기존 React Router가 위치와 키, 기록을 소유한다. 연결은 위치 state에 __spinon_depth_v1 숫자만 추가한다. 다른 state와 혼용하지 않는다. current()는 현재 위치, canBack()은 대기 중이 아니고 이 앱이 추가한 이전 항목이 있는지 반환한다. back()은 이동 요청 여부를 반환한다. push와 replace는 React Router의 비동기 탐색을 반환한다. 요청 완료와 컴포넌트 표시 완료는 다르다.
- link(to, {replace})는 href와 onClick을 제공한다. 같은 주소의 반복 클릭은 무시하고 기본은 새 방문이다. replace가 true이면 현재 항목을 바꾼다. 수정 키와 보조 버튼, 다운로드, 다른 창은 가로채지 않는다. 로딩 중에 명시적으로 push나 replace를 요청하면 BUSY가 발생하고, 일반 링크 입력은 무시한다. OS에서 수신한 주소는 마지막 하나를 남겨 로딩 완료 뒤 적용한다.
- 등록되지 않은 이동은 UNREGISTERED, 다른 state와 중복 소유는 OWNER다. 호스트 이동의 비동기 실패를 onError로 전달한다. 로더에서 발생한 오류는 React Router의 오류 경계로 처리한다. close()는 수신·구독과 대기 주소를 해제한다. 이후 연결 호출은 CLOSED다. 외부 데이터 라우터는 소유자가 별도로 dispose한다.
- 두 번들러의 Chrome과 Android AVD, iOS 시뮬레이터에서 로컬 GET 로더의 경로 매개변수, 중복 검색 조건, 이동을 확인했다. 사용자 state, 어댑터를 통하지 않은 탐색, 임의의 하위 경로, 리다이렉트, 차단기, 네트워크 로더, 폼 제출, 스크롤 복원과 실기기는 이 범위에 없다.

## Vue Router 연결

2026-12-28 · 0.1.0-draft · Vue 3.5.48 · Vue Router 4.6.5 · [실행 예제](../../packages/cli/examples/incoming-vue-router/App.vue) · [시나리오 결과](../internal/evidence/x17-vue-router-2026-12-28/README.md)

Vue 문서 프로젝트에 vue 3.5.48과 vue-router 4.6.5를 설치한다. 앱마다 history와 router를 새로 한 번 만든다. 앱 루트에서 첫 이동을 연결에 맡기고 subscribe로 화면을 갱신한다.

```vue
<script setup>
import { onUnmounted, shallowRef } from 'vue'
import { createMemoryHistory, createWebHistory, createRouter } from 'vue-router'
import { connectVueRouter } from '@spinon/router'

const paths = ['/', '/feed']
const mobile = typeof window === 'undefined'
const history = mobile ? createMemoryHistory() : createWebHistory()
const routes = paths.map(path=>({path, component:{render:()=>null}}))
const router = createRouter({history,routes})
const route = shallowRef(null)
const failed = () => { route.value = null }
const bridge = connectVueRouter(router,{routes:paths,onError:failed})
const off = bridge.subscribe(next=>{route.value=next})
const link = bridge.link('/feed')
bridge.ready.catch(failed)
onUnmounted(()=>{off(); bridge.close(); history.destroy()})
</script>
<template>
  <div v-if="route">
    <p>{{route.href}}</p>
    <a :href="link.href" @click="link.onClick">목록</a>
    <button v-if="route.canBack" data-spinon-back="true" @click="bridge.back()">이전 화면</button>
  </div>
</template>
```

- [어댑터](../../packages/router/src/vue-router.mjs)는 Vue Router가 제공한 [메모리 또는 브라우저 기록](https://router.vuejs.org/guide/essentials/history-mode.html)을 사용한다. __spinon_vue_v1에 방문 키·내부 주소와 앱 기록 깊이만 보존한다. routes는 최종 허용 경로다. 모바일에서 links를 사용하려면 [앱 링크 설정](#앱-링크-받기)을 추가한다. 기록을 중복 소유하면 OWNER다.
- ready는 메모리의 루트 또는 기존 웹 주소로 첫 replace가 성공하면 해당 위치로 이행한다. 첫 위치가 정해지기 전 current()는 BUSY다. 구독자는 첫 확정부터 위치와 canBack을 받는다. 위치가 이미 있으면 구독과 동시에 전달한다. subscribe의 반환 함수를 호출하면 해제된다. close()는 연결에 속한 콜백과 보류한 링크만 정리한다. 이후 연결을 사용하면 CLOSED다. 앱이 소유하는 기록은 별도로 해제한다.
- push와 replace는 Promise를 반환한다. 이동하면 true, 동일 경로 중복이나 [가드의 이동 거부](https://router.vuejs.org/guide/advanced/navigation-failures.html)는 false다. 가드 예외가 발생하면 onError로 전달하고 호출의 Promise도 거절한다. 시작 거절은 연결을 정리한다. 대기 중 추가 명령은 BUSY이고 OS에서 수신한 마지막 주소를 보류한다. back은 요청 여부를 반환하며 이전 항목의 원래 키와 주소를 복원한다. link는 href와 onClick을 제공하고, 일반 링크 클릭에서만 앱 이동을 요청한다.
- 두 모바일 번들러는 [고정 ESM 검사](../../packages/cli/src/router-memory.mjs)를 거쳐 Vue Router의 document 유무 판정을 false로 바꾼다. 스피논 문서와 window, history 전역은 변경하지 않는다. 해당 모듈의 SHA-256이 다르면 BUILD다. 다른 배포 파일과 버전에는 적용을 보장하지 않는다. 웹에는 이 변환을 적용하지 않는다.
- Vue Router의 [판정 결과와 타입](../../packages/router/src/index.d.mts)을 이용해 앱이 화면을 직접 그린다. RouterView 설치, 다른 라이브러리와의 state 공유, 리다이렉트, 동적 라우트 추가, SSR, 스크롤 복원과 실기기는 이 판정에 포함하지 않는다.

## TanStack Router 연결

2026-12-28 · 0.1.0-draft · 비공개 React 문서 앱 · [전체 예제](../../packages/cli/examples/incoming-tanstack-router/App.jsx) · [타입](../../packages/router/src/index.d.mts) · [검증](../internal/evidence/x17-tanstack-router-2026-12-28/README.md)

React 19.2.8, @tanstack/react-router 1.172.1, @tanstack/history 1.162.6과 router-core 1.173.1을 사용한다. ReactDOM은 설치 시 필요한 동료 의존성이다. 웹 앱은 ReactDOM으로 그린다. 모바일 앱에서는 ReactDOM을 번들에 넣지 않는다.

```jsx
import { useSyncExternalStore } from 'react';
import { createRouter } from '@tanstack/react-router';
import { createBrowserHistory, createMemoryHistory } from '@tanstack/history';
import { connectTanStackRouter, tanStackSearch } from '@spinon/router';

const mobile = typeof window === 'undefined';
const history = mobile ? createMemoryHistory() : createBrowserHistory();
const router = createRouter({
  routeTree, history, ...tanStackSearch, isServer: false,
  origin: mobile ? 'https://spinon.invalid' : undefined, scrollRestoration: false,
});
const bridge = connectTanStackRouter(router, {
  routes: ['/', '/feed', '/feed/42', '/missing'],
  links: mobile ? {notFound: '/missing'} : undefined,
  onError: report,
});
function Page() {
  const item = useSyncExternalStore(bridge.subscribe, bridge.current);
  if (!item) return <p>준비 중</p>;
  return <div>
    <p>{item.status === 'success' ? item.data : '로더 오류'}</p>
    {item.canBack && <button data-spinon-back="true" onClick={bridge.back}>이전 화면</button>}
    <a {...bridge.link('/feed?q=1&q=2#list')}>목록 열기</a>
  </div>;
}
```

- routeTree는 앱이 작성한 트리다. 이 예제의 말단 로더는 문자열을 반환하고 report는 오류를 받아 처리한다. 앱 시작 시 한 번만 새 [방문 기록](https://tanstack.com/router/latest/docs/framework/react/guide/history-types)을 연결한다. 기록을 다른 구독자와 공유하면 OWNER다. 모바일의 origin은 주소 해석용이며 네트워크를 열지 않는다.
- [어댑터](../../packages/router/src/tanstack.mjs)가 history 구독과 router.load를 맡는다. ready는 첫 로드 시도가 끝나면 이행한다. current()는 첫 게시 전 null이고 이후 확정한 위치, 방문 키, canBack, 상태와 말단 데이터를 반환한다. subscribe는 게시 시 인자 없이 호출하며 반환 함수로 구독을 해제한다. 오류가 있는 경로는 status가 error이고 data가 없다. onError로 원인을 알린다. 방문 키 불일치 등 기록을 신뢰할 수 없는 오류는 연결을 닫는다.
- push, replace, back은 이동 요청 여부를 반환한다. 같은 주소는 재사용한다. 이동 중 push와 replace는 BUSY, back은 false이고 OS 수신은 마지막 하나를 보류한다. link는 href와 일반 클릭 처리기를 준다. 조합 키, 보조 버튼, 다운로드, 새 창은 가로채지 않는다. [앱 링크 설정](#앱-링크-받기)을 사용하면 시작 주소를 교체하고 실행 중에는 항목을 추가한다. close() 이후에는 CLOSED이며 이미 시작한 로더의 결과를 게시하지 않는다. 앱은 마지막에 history.destroy()로 기록을 정리한다.
- [검색 조건 변환](https://tanstack.com/router/latest/docs/framework/react/guide/custom-search-param-serialization)은 문자열과 같은 이름의 연속된 문자열을 보존한다. 등록하지 않은 경로는 UNREGISTERED다. 예를 들어 q=1&x=2&q=3처럼 재직렬화할 때 순서나 인코딩이 달라지면 INVALID_URL이다. [명시적 사전 로드](https://tanstack.com/router/latest/docs/framework/react/guide/preloading)는 await bridge.preload(to)로 요청한다. 일치 결과가 모두 성공하면 true다. 화면이나 주소는 변경하지 않는다.
- 모바일은 [고정 ESM 검사](../../packages/cli/src/router-memory.mjs)를 거쳐 개발 도구가 self에 라우터를 보관하는 구문만 제거한다. 지문이 다르면 BUILD다. [자동 스크롤 복원](https://tanstack.com/router/latest/docs/framework/react/guide/scroll-restoration)과 이동 차단기는 ROUTES로 거절한다. DOM에 의존하는 RouterProvider, Link, 해시 스크롤과 자동 프리패치, 리다이렉트, Solid, 서버 로더와 실기기는 범위 밖이다.

## 복원과 제한

방문 항목 복원 대상은 주소와 키다. 같은 창에서 보존된 History 상태는 새로고침 뒤 재사용한다. 정적 배포 호스트에서는 내부 경로를 앱 진입점에 연결해야 한다. 모바일의 기록은 앱 세션과 함께 사라진다. 스크롤·폼·인증·접근성 포커스는 앱이 별도로 관리한다. 기본 라우터의 경로 목록에는 동적 경로 패턴을 넣지 않는다. 타사 라우터는 위의 별도 연결 규칙을 따른다. CLI 개발 서버의 /version, /app.js, /app.js.map은 개발 파일 경로다.

[세 플랫폼의 동작 근거](../internal/evidence/u10-location-history-2026-12-28/README.md) · 2026-12-28 첫 계약, 이전 절차 없음.
