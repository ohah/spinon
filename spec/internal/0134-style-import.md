# 0134 · 문서 그래프의 로컬 CSS 참조

**0.1.0-draft** · X01·C02 · [계획](../../plan/x01-style-import.md) · [CLI](../api/cli.md#문서-앱의-청크-빌드) · [비교 자료](evidence/x01-import-2026-12-28/README.md)

## 입력

React 문서 앱의 프로덕션 청크에서 [기존 전역 스타일](0131-graph-css.md)을 여러 파일로 나눌 수 있다. App.css와 같은 디렉터리에 있는 일반 파일을 다음과 같이 참조한다.

```css
@import "./base.css";
@import "./theme.css";
p { color: #162b49; }
```

- [빌드 시 검사](../../packages/cli/src/graph-import.mjs)는 파일의 첫 부분에서 공백, 탭과 CSS 줄바꿈을 건너뛰고 지시문을 순서대로 읽는다. 소문자 `@import` 뒤에 공백 문자를 하나 이상 넣고 주소와 세미콜론을 쓴다. 주소와 세미콜론 사이에도 공백 문자를 둘 수 있다.
- `@import 'theme.css';`, `@import url(./theme.css);`, `@import URL( "theme.css" );`도 같은 파일을 가리킨다. 문자열은 작은따옴표나 큰따옴표로 감싼다. url 함수 이름은 ASCII 대소문자를 구분하지 않으며 괄호 안에 공백 문자를 넣거나 따옴표를 생략할 수 있다. 파일 이름은 소문자 ASCII 영문·숫자·하이픈·밑줄 1~64자 뒤에 .css를 붙인다. 루트의 app.css는 진입점 전용이다. [하위 폴더](#하위-폴더의-스타일)도 참조할 수 있다.
- 웹은 주소 표기를 유지한다. 모바일은 각 지시문을 `@import "./theme.css";` 형태로 바꾼 뒤 해시를 계산한다. 원문에서 위치를 검사하므로 변환 길이가 달라도 뒤의 그림과 글꼴 위치가 밀리지 않는다. [브라우저와 네 가지 모바일 출력](evidence/c02-import-addresses-2026-12-30/README.md)을 대조했다.
- 자식도 같은 규칙으로 가져올 수 있다. 루트를 포함해 최대 32개이고 원본과 웹·모바일 변환본마다 합계 최대 1 MiB로 제한한다. 중복과 순환을 허용하지 않는다. 경로 이탈, 심볼릭 링크, 읽을 수 없는 파일, 잘못된 UTF-8, 빈 자식과 잘못된 지시문은 BUILD(6)다. 파일의 BOM은 제외한다. App.css 자체의 기본 파일 검사는 기존 PROJECT(3) 규칙을 따른다.
- 그래프의 CSS는 단일 파일인 경우에도 허용한 가져오기, TTF 참조와 배경 PNG를 분리한 뒤 역슬래시, url·image·image-set·src 함수 표기를 허용하지 않는다. 가져오기 뒤에는 루트와 자식 전체에서 [최상위 @font-face](0132-graph-fonts.md)를 한 번만 선언할 수 있다. 조건부 가져오기와 나머지 @ 지시문은 거절한다. 문자열이나 주석 속 표기도 거절할 수 있다. PostCSS로 구조를 읽고 원문과 지시문 수와 순서를 대조한다. 이 검사가 모든 CSS 속성의 구현을 보장하지 않는다.

## 하위 폴더의 스타일

```js
// ui/panel/show.js
import './theme.css'
import { icon } from './card.module.css'
export const view = { title: 'Ready', icon }
```

```css
/* ui/panel/theme.css */
@import url("parts/theme.css");
```

```css
/* ui/panel/card.module.css */
.icon { composes: icon from "../shared/card.module.css"; height: 48px }
```

- [주소 해석](../../packages/cli/src/style-assets.mjs)은 요청을 작성한 파일의 폴더에서 시작한다. JS의 정적 import와 클래스 조합은 ./ 또는 하나 이상의 ../로 시작한다. CSS 가져오기, 그림과 글꼴 주소는 ./를 생략할 수 있다. 위 예에서 가져온 전역 스타일은 ui/panel/parts/theme.css이고 조합한 모듈은 ui/shared/card.module.css다.
- 각 폴더에는 소문자 ASCII 영문, 숫자, 하이픈과 밑줄만 쓴다. ../는 시작 부분에서만 쓴다. 프로젝트 밖으로 나가는 이동, 중간의 점 구간, 빈 구간, node_modules, 인코딩, 링크와 실제 이름의 대소문자 불일치는 BUILD(6)다. CSS에서 가져온 파일을 읽지 못하면 details.file에 대상 경로를, details.importer에 참조 원본의 file, line과 column을 기록한다. 합성한 행은 빼고 원본 위치를 1부터 센다.
- 웹은 폴더와 전역 스타일 이름을 유지한다. 모듈은 원래 폴더에 `spm-이름.css`로 저장한다. 모바일은 형식 1의 단일 파일명 규칙을 지킨다. 루트 아래 폴더에 있는 CSS는 원본의 프로젝트 상대 경로를 슬래시로 연결한 UTF-8 바이트의 SHA-256에서 앞 60개의 소문자 16진수를 취해 `sps-접두값.css`로 만든다. 모바일 가져오기와 청크 소유권에는 이 이름을 쓴다. 파일 내용의 해시는 별도로 계산한다.
- 하위 모듈은 웹과 모바일 모두 `spm_nested_접두값_키`를 내보낸다. 루트 파일의 기존 이름은 유지한다. 다른 파일의 출력 이름과 겹치면 거부한다. JS가 다른 경로 표기로 같은 파일을 다시 요청하면 첫 참조를 유지한다. CSS 가져오기 경로가 중복되거나 순환하면 거부한다.
- 하위 폴더에 있는 스타일이 하나라도 있으면 빌드와 개발 청크 보고서에 선택 필드 `styleSources`를 넣는다. 각 항목의 file은 하위 원본 경로, resourceId는 대상별 출력 이름이다. CSS 지시문으로만 가져온 파일도 포함한다. 실제 적용 순서는 참조와 청크 목록을 따른다.
- [웹·모바일과 업데이트 비교](evidence/c02-style-folders-2026-12-30/README.md)에서 같은 이름의 스타일과 조합한 두 클래스, 다른 폴더의 그림과 글꼴, 한 선언을 바꾼 전송량을 확인했다.

## JS에서 가져오는 전역 스타일

React 문서 앱의 프로덕션 청크와 같은 방식으로 다시 빌드하는 개발 청크에서 사용할 수 있다. App.jsx 또는 정적으로 연결된 프로젝트 모듈에 `import './theme.css'`를 쓴다. src/part.jsx에서 같은 파일은 `import '../theme.css'`로 가져온다.

- [정적 의존성 수집](../../packages/cli/src/script-styles.mjs)은 Vite의 모듈별 importedIds와 Rspack의 순서 있는 ESM 가져오기·재내보내기 연결을 따른다. App.jsx에서 시작해 깊이 우선으로 검사한다. 순환 모듈은 다시 방문하지 않는다. 같은 CSS의 JS 참조가 여럿이면 첫 위치에 한 번만 넣는다.
- 출력 보고의 선택 필드 `styleImports`에 첫 참조의 프로젝트 상대 file, 1부터 센 line·column, specifier와 resourceId를 적용 순서대로 기록한다. 열은 경로 문자열의 여는 따옴표 위치다. 이 정보는 모바일 매니페스트의 스키마를 바꾸지 않는다.
- 진입 스타일 app.css의 첫 부분에 자식 파일을 순서대로 가져오는 지시문을 만든다. 자동으로 읽는 App.css는 마지막에 적용한다. 명시적으로 가져오면 그 위치에만 적용하고, 뒤에 다른 JS 스타일이 있을 때만 App.css의 자원 이름으로 spinon-entry.css를 예약한다. App.css가 없어도 자식 참조가 있으면 진입 파일을 만든다.
- 생성된 지시문도 기존 파일 수와 합계 한도에 포함한다. CSS 안의 중복·순환 참조는 계속 거부한다. 파일명은 위의 규칙과 App.css만 허용한다. 별칭이나 쿼리, 패키지에서 가져오는 CSS, 전역 CSS의 값 바인딩과 CSS 자체의 동적 요청은 지원하지 않는다. 빌드 시 검증할 수 없는 스타일 연결은 BUILD(6)다.
- [기준 화면과 두 번들러](evidence/c02-js-style-2026-12-30/README.md)에서 같은 클래스의 마지막 색과 각 파일이 정한 크기·위치를 대조했다. 모바일은 그래프와 변경된 객체를 비교했다.

## 지연 JS에서 스타일을 재사용할 때

```js
// App.jsx
import './base.css'
import './box.module.css'
const open = () => import('./src/labels.js')

// src/labels.js
import '../base.css'
import {btn} from '../box.module.css'
export {btn}
```

- [정적 의존성의 첫 적용](../../packages/cli/src/script-styles.mjs)에서 두 파일이 이미 들어갔다. 지연 모듈의 정적 import도 같은 루트 파일로 해석될 때만 이를 공유한다. 진입 JS의 CSS Modules가 composes로 가져온 모듈도 포함한다. 스타일 적용 순서와 첫 위치는 유지한다. 모바일에서 이렇게 공유한 스타일은 진입 청크가 소유한다.
- 자동으로 읽은 App.css나 CSS 안의 @import만으로는 JS의 첫 참조가 성립하지 않는다. 내용이 같아도 경로가 다르면 별도 파일이다. CSS 자체의 동적 import와 CSS 파일에서 직접 export하는 구문은 세 플랫폼에서 모두 BUILD(6)다.
- 기존 JS 바인딩을 다른 JS에서 가져갈 수 있다. Vite의 소스맵은 `spinon/sheet/box.module.css.js`, Rspack은 `box.module.css`에 생성한 JS를 기록한다. Vite의 내부 주소는 앱에서 직접 참조할 수 없다. [두 번들러와 기준 HTML](evidence/c02-shared-styles-2026-12-30/README.md)에서 버튼을 두 번 누르는 동안 적용 순서를 대조했다.

## 웹 지연 모듈의 전용 스타일

```js
// App.jsx
import './base.css'
const open = () => import('./panel.js')

// panel.js
import './base.css'
import './panel.css'
export const color = getComputedStyle(document.querySelector('button')).color
```

- 웹 문서 청크에서 base.css는 처음부터, panel.css는 open을 호출할 때만 요청한다. 보고서의 `styleImports`에는 base.css만 기록한다. 선택 필드 `deferredStyles`의 각 항목에는 출력 JS의 `chunkId`와 같은 형식의 참조 목록 `imports`를 기록한다. 진입 스타일이 없으면 app.css를 만들지 않는다.
- [의존성 순회](../../packages/cli/src/style-order.mjs)는 지연 진입점의 정적 연결과 클래스 조합을 따라가고 이미 진입점에 있는 파일을 제외한다. 모든 CSS를 합쳐 기존 한도를 지킨다. 생성한 가져오기 지시문과 진입 파일 한 자리도 포함한다. 최종 JS에서 지연 요청을 확인할 수 없거나 정적 경로가 먼저 같은 청크를 실행할 수 있으면 BUILD(6)다.
- [웹 로더](../../packages/cli/src/web-style-loader.mjs)는 같은 출력 폴더에서 처음 요청한 순서로 link를 두고 해당 묶음의 CSS가 모두 준비된 뒤 적용한다. 그 다음 JS를 가져온다. 동시 요청은 같은 파일을 공유한다. 이미 적용한 스타일은 페이지에 남으며 다음 요청에서 순서를 바꾸지 않는다.
- 스타일을 읽지 못하면 해당 import의 Promise를 거부한다. 성공한 파일은 재사용하고 다음 호출에서 실패한 link만 같은 자리에 교체한다. 이미 적용한 다른 묶음의 스타일은 유지한다. 스타일 적용 뒤 JS 실행 자체가 실패한 경우의 스타일 취소나 이미지·글꼴의 디코드 완료는 보장하지 않는다.
- [브라우저 확인](evidence/c02-web-lazy-css-2026-12-30/README.md)에서 두 번들러의 대기, 실패, 재시도와 모듈 평가 시점을 비교했다.

## 모바일 지연 모듈의 전용 스타일

0.1.0-draft · C02 · [계획과 실패 사례](../../plan/c02-mobile-lazy-css.md) · [모바일 실행과 서명 앱](evidence/c02-mobile-lazy-css-2026-12-30/README.md)

위의 panel.js를 Vite 또는 Rspack으로 빌드하면 [그래프 작성기](../../packages/cli/src/graph.mjs)가 동적 요청 대상의 resourceIds에 panel.css를 넣는다. 이 파일이 가져온 자식은 stylesheet-import로만 연결한다. 번들러에서 확인한 정적 자식의 CSS도 같은 묶음에 첫 참조 순서대로 둔다. 지연 모듈만 CSS를 쓰면 app.css를 생략한다.

- 소유 청크는 최종 ESM에서 동적 요청의 대상이어야 한다. main과 정적 요청의 대상은 제외한다. [기능으로 등록한 진입점](0105-bundler-graph.md#문서-앱의-기능별-의존성)은 main에서 도달할 수 있고 동적으로만 요청될 때 소유 청크가 될 수 있다. 같은 루트는 여러 지연 청크가 공유할 수 있다. 한 청크에서 중복되거나 CSS 안의 가져오기와 겹치면 허용하지 않는다. 조건이 맞지 않는 빌드는 BUILD(6)다. 앱은 모든 스타일의 연결과 원문, 32개와 1 MiB 합계를 JS 실행 전에 다시 검사한다. 묶음을 합칠 때 넣는 줄바꿈을 포함한 문서 본문에도 1 MiB 한도를 적용한다.
- [런타임](../../crates/spinon-runtime/src/session/modules/styles.rs)은 처음 쓰는 루트만 기존 본문 뒤에 순서대로 한 번에 붙인다. 문서 변경이 실패하면 적용 목록을 바꾸지 않는다. [V8](0106-v8-modules.md)은 동적 모듈과 그 정적 자식의 평가를 [현재 장면 제출](0142-layout-read.md)까지 미룬다. 같은 청크의 동시 요청은 평가를 공유한다. 이후 모듈이 예외를 던져도 적용된 스타일은 유지한다. 개발 시 지연 스타일이 있으면 전체 청크를 다시 로드한다.
- 지연하는 동작은 스타일 적용과 JS 평가다. [서명 앱](0133-ota-gpu.md)에서도 실행 중 서버로부터 파일을 추가로 받지 않는다. 그래프 형식은 숫자 1로 유지한다. 이전 바이너리는 이 연결을 해석하지 못하므로 빌드와 배포 시 [새 runtimeId](0013-r15-ota-chunk-compatibility.md#runtimeid-호환-규칙)를 함께 사용한다. 기능 진입점에도 지연 스타일을 지정하는 [시험 앱](evidence/c02-feature-entries-2026-12-30/README.md)은 runtime:0.1.0:feature-styles를 쓴다. 종전의 시험용 runtime:0.1.0:chunk-styles와 구별한다. 모바일 앱은 main에서 시작한다. Rust 세션이 별도 기능을 직접 시작하는 경우 첫 JS 평가 전에 공통 본문과 선택한 그룹을 한 번에 적용한다. 실패하면 적용 상태를 바꾸지 않는다.

## CSS Modules의 로컬 클래스

같은 정적 경로에서 `import styles, { featured } from './card.module.css'`와 `import { card as row } from './row.module.css'`를 지원한다. JSX에서는 `styles.card`, `featured`, `row`로 사용한다. 두 번들러에 공통 ESM 바인딩을 제공하므로 번들러 기본 설정의 내보내기 방식에 의존하지 않는다.

- 입력은 프로젝트 안의 `이름.module.css`다. 이름은 소문자 ASCII, 숫자, 하이픈과 밑줄 1~60자다. 루트 파일의 생성 자원은 `spm-이름.css`다. 같은 ID를 다른 스타일에서 쓰면 거부한다. 기존 스타일 파일 수와 합계 제한을 함께 적용한다.
- 클래스 이름은 ASCII 영문 또는 밑줄로 시작하고 뒤에 영문·숫자·하이픈·밑줄을 쓴다. `default`와 `__proto__`는 사용할 수 없다. 같은 파일의 키는 기본 객체와 이름별 내보내기에서 같은 값을 갖는다. styleImports에는 해당 파일의 원래 키에서 생성 이름으로 가는 classes 객체도 담긴다.
- [클래스 변환](../../packages/cli/src/css-classes.mjs)은 일반 선언을 가진 최상위 클래스 규칙과 빈 규칙을 처리한다. 클래스 조합과 목록, 자손·자식·인접·후속 형제 결합자 및 active, focus, hover, disabled, checked, first-child, last-child 의사 클래스를 허용한다. 선택자를 인식하는 것과 각 런타임에서 상태 변화를 제공하는 범위는 별개다.
- Lightning CSS로 선택자별 내보내기를 추출해 루트에서는 `spm_이름길이_이름_키`를 확인하고 선택자의 로컬 클래스를 치환한다. 아래 조합 지시문을 제외한 선언은 원문을 따른다. 이름으로 가져온 키가 없거나 외부 참조, 가져오기 지시문, 이스케이프, 중첩 규칙, 가져온 전역 클래스의 조합, 괄호가 없는 global·local 전환을 쓰면 BUILD(6)다. 기본 객체의 속성 접근은 JS에서 평가한다.
- [같은 이름을 쓰는 두 파일](evidence/c02-style-modules-2026-12-30/README.md)의 Chrome 결과, Android·iOS 그래프와 서명 파일을 대조했다. 선언 값만 수정하면 나머지 파일의 해시는 바뀌지 않는다.

## 선택자 안의 전역 클래스

```css
:local(.tag) { color: red }
:global(.open) > :local(.tag) { color: green }
.tag:global(.active) { margin-left: 20px }
```

- [선택자 변환](../../packages/cli/src/css-classes.mjs)에서 일반 클래스와 :local 안의 클래스는 같은 파일의 같은 키다. 이 예제의 tag만 내보내며, open과 active는 그대로 CSS에 남는다. JSX에서 쓰는 전역 클래스 이름은 `className="open"`처럼 직접 지정한다. 전역 이름과 같은 로컬 키가 다른 선택자에 있으면 로컬 키에는 파일별 이름이 붙는다.
- 소문자 :global과 :local의 괄호 안에는 클래스 하나만 받는다. 쉼표로 나눈 각 선택자에 로컬 클래스가 하나 이상 있어야 한다. 괄호 생략, 중첩과 복합 인자, 전역 클래스만 있는 선택자, 전역 이름을 로컬 키처럼 가져오는 코드는 BUILD(6)다. composes의 대상에는 :local로 명시한 단일 클래스도 쓸 수 있다.
- [선택자와 상태별 화면](evidence/c02-style-scope-2026-12-30/README.md)은 전역 클래스와 두 모듈이 같은 이름을 쓰는 예제다. 이 규칙은 모듈에서 선택자를 만드는 범위를 정한다. 임의의 CSS 선택자에 대한 모바일 지원을 추가하지 않는다.

## 같은 파일의 클래스 조합

```css
.box { height: 32px; color: red }
.ink { color: green }
.card { composes: box ink }
.featured { composes: card; margin-left: 9px }
```

- [로컬 클래스 변환](../../packages/cli/src/css-classes.mjs)은 card.module.css에서 featured를 `spm_4_card_featured spm_4_card_card spm_4_card_box spm_4_card_ink`로 내보낸다. 기본 객체의 속성, 이름별 내보내기와 styleImports의 classes 값이 같다. 조합은 JS에서 클래스 이름을 나열한다. 웹과 모바일 CSS에서는 composes 선언만 빼고 규칙과 나머지 선언의 순서를 유지한다. 같은 우선순위의 색은 CSS의 선언 순서가 결정한다.
- 소문자 composes의 값은 같은 파일에서 앞서 선언한 키를 공백으로 나열한다. 조합 대상은 클래스 하나 또는 각각 클래스 하나인 선택자 목록이다. 이미 조합한 키를 가져오면 그 키가 내보내는 전체 값을 이어 붙인다. 여러 선언과 여러 경로의 중복 이름도 나타난 순서대로 유지한다.
- 선언되지 않은 키, 자기 참조와 순환, 다른 조합이 이미 가져간 클래스에 다시 composes 추가, 같은 목록 안의 키를 서로 참조, 전역 이름, 복합 선택자, 중요 표시와 compose-with는 BUILD(6)다. 조합 대상이나 값을 거부하면 파일·줄·열을 보고한다. 입력 CSS와 변환한 CSS는 각각 기존 합계 한도를 지킨다. 조합으로 추가한 ASCII 이름과 구분 공백은 전체 모듈에서 합계 1 MiB까지 펼친다.
- [Vite, Chrome과 서명 그래프 비교](evidence/c02-style-composes-2026-12-30/README.md)에서 기본 클래스의 선언만 바꾸면 CSS 객체만 달라지고, 조합 대상만 바꾸면 JS에 반영되는 것을 확인했다.

## 다른 파일의 클래스 조합

```css
/* base.module.css */
.box { height: 32px }
.ink { color: green }

/* card.module.css */
.card { composes: box ink from "./base.module.css"; margin-left: 9px }
```

- card의 내보내기는 `spm_4_card_card spm_4_base_box spm_4_base_ink`다. box와 ink는 base의 내보내기로 남는다. from 뒤에 작은따옴표 또는 큰따옴표로 감싼 `./이름.module.css` 같은 상대 주소를 쓴다. 같은 파일의 조합과 같은 선택자와 이름 규칙을 따른다.
- [정적 의존성 순회](../../packages/cli/src/script-styles.mjs)에서 조합할 파일을 선언 순서로 먼저 방문하고 해당 파일을 한 번만 추가한다. 여러 경로의 중복 이름은 JS에 남긴다. styleImports의 첫 참조는 JS 또는 CSS에 나타날 수 있다. CSS에서 처음 만난 경로도 해당 파일의 여는 따옴표 위치를 기록한다.
- 두 파일의 키 이름이 같아도 파일별로 구분한다. 없는 파일과 키, 링크, 순환, 프로젝트 이탈, 패키지 이름, URL과 생성 자원 이름 충돌은 BUILD(6)다. 간접 파일도 기존 파일 개수와 전체 크기 한도를 공유한다.
- [두 번들러와 Chrome 대조](evidence/c02-compose-files-2026-12-30/README.md)에서 theme과 card가 함께 base를 가져오면 base, theme, card 순서로 적용했다. Vite 8.3.1의 개별 CSS 전처리와 순서가 달라질 수 있다. 같은 우선순위의 선언이 겹치면 나중에 적용한 파일의 값이 남는다.

## 로컬 PNG 배경

```css
.tile {
  width: 80px;
  height: 60px;
  background: url("./tile.png") center / cover no-repeat;
}
```

- React 문서 앱의 App.css, 가져온 전역 CSS와 CSS Modules에서 [background 또는 background-image 선언](../../packages/cli/src/graph-background.mjs)의 로컬 PNG를 읽는다. 함수 이름 url의 ASCII 대소문자는 구별하지 않는다. 파일명은 소문자 ASCII 영문·숫자·밑줄·하이픈 1~64자와 .png로 쓴다. `url(tile.png)`, `URL( './tile.png' )`도 허용한다. 앞의 ./와 따옴표 한 쌍은 생략할 수 있고 작은따옴표와 큰따옴표를 모두 지원한다. 괄호 안에서 주소를 감싸는 CSS 공백만 허용한다. 루트와 [하위 폴더](#그림과-글꼴의-상대-주소)의 일반 파일을 지원한다. 링크, 경로 이탈, 외부 주소, 쿼리, 조각, 이스케이프와 잘못된 서명은 BUILD(6)다. 가져오기와 같은 지시문 제한을 적용한다.
- [주소 표기와 오류 위치 비교](evidence/c02-png-urls-2026-12-30/README.md)에서 CSS Modules의 선택자 이름과 조합 선언이 바뀌어도 파일이 없는 PNG의 원본 위치를 보고한다. 표기만 바뀌면 모바일 스타일의 바이트와 그림 참조는 같다.
- 웹은 스타일 원문에 상대 경로를 남기고 같은 경로의 파일을 한 번만 출력한다. 개발 청크의 응답 형식은 image/png다. 모바일에서는 [PNG 주소와 파일 한도](0125-graph-png.md)를 공유한다. 원문에서 주소만 `url("spinon:///images/…png")` 형태로 바꾼다. 파일별 첫 사용 순서로 가져오기 뒤에 asset-url을 한 번씩 쓴다. 글꼴이 있으면 마지막에 기록한다. 변환 전후에 각각 CSS 합계 1 MiB 한도를 적용한다.
- 내장 앱과 OTA 앱은 스타일의 참조 순서, 누락, 중복과 경로를 검사한다. [문서 그래프 실행](../../crates/spinon-runtime/src/session/modules.rs)에서 스타일을 JS보다 먼저 적용하고, 실행에 성공하면 이미지와 글꼴을 등록해 한 번에 배치에 제출한다. PNG 미등록 또는 디코드 실패는 invalid_root_html_background_png로 배치를 거부한다. 별도 네트워크 요청은 보내지 않는다.
- [문서 이미지 캐시](../../crates/spinon-image/src/snapshot/inline_png.rs)는 같은 주소의 픽셀을 공유한다. img 요소와 배경 층은 합계 4,096개, 디코드 후 64 MiB까지 각각 사용 횟수만큼 센다. 배경은 요소의 고유 크기에 영향을 주지 않는다. [크기와 색 계산](../../crates/spinon-render/src/runtime/background/bitmap.rs)은 원본 크기, 한 축 자동 비율, cover·contain, 반복과 위치, 투명도를 곱한 보간과 기존 층 합성을 사용한다.
- [비교 입력과 결과](evidence/c02-background-png-2026-12-30/README.md)는 모바일 그래프 생성, 런타임과 macOS GPU를 각각 확인했다. 원격 이미지, 다른 형식, 임의 배율의 픽셀 일치, 앱 패키지와 실기기에서의 동작은 이번 확인 범위 밖이다.

## 그림과 글꼴의 상대 주소

```css
@font-face { font-family: "Ahem"; src: url(assets/fonts/face.ttf); }
#tile { background-image: URL( ./images/panel/tile.png ); }
```

- 원본 CSS가 있는 폴더를 기준으로 그림과 [글꼴](0132-graph-fonts.md)을 가리킨다. [경로 검사](../../packages/cli/src/style-assets.mjs)는 각 폴더 이름에 소문자 ASCII 영문, 숫자, 밑줄과 하이픈을 허용한다. 폴더 구분은 슬래시를 쓴다. 빈 구간, 중간의 점 또는 두 점, node_modules, 인코딩한 이름과 심볼릭 링크는 BUILD(6)다. 디스크상의 대소문자와 일치해야 한다. [선두의 상위 이동](#하위-폴더의-스타일)은 프로젝트 안에서만 허용한다.
- 웹은 하위 폴더를 유지하고, 개발 서버는 해당 세대의 목록에 있는 주소만 제공한다. 모바일의 PNG 주소에는 폴더까지 포함한 상대 경로를 사용한다. 같은 이름의 두 그림도 폴더가 다르면 다른 주소다. JS와 배경이 같은 그림을 쓰면 주소가 같다. 글꼴 주소는 기존 계열명 기준을 유지한다.
- [기준 HTML·청크·전송량·모바일 화면](evidence/c02-asset-paths-2026-12-30/README.md)에서 진입 CSS가 없는 지연 스타일의 동작을 비교했다.

## 실행

- [웹 출력](../../packages/cli/src/graph.mjs)은 진입 스타일이 있을 때 HTML의 link로 app.css를 연결한다. 외부 HTTP 서버가 출력 폴더를 제공하면 브라우저가 하위 CSS 상대 주소를 해석한다. 개발 청크에서는 같은 세대의 파일만 제공한다.
- 모바일의 형식 1은 파일별 이름, stylesheet, text/css, SHA-256 객체와 원문 순서의 stylesheet-import 참조를 기록한다. app.css가 있으면 main의 진입 청크만 이 파일을 한 번 직접 참조한다. 지연 전용 루트는 위의 동적 청크에 직접 연결한다.
- [가져오기와 글꼴](../../plan/c02-import-font.md)을 함께 쓰면 웹은 TTF와 CSS 원문을 사용한다. 모바일은 선언이 있는 파일에만 가져오기와 이미지 참조 뒤에 글꼴 asset-url 하나를 넣고 원문의 선언 범위만 글꼴 주소 주석으로 바꾼다. 변환 후의 CSS 합계도 1 MiB 이하여야 한다. 같은 주석이 이미 있으면 BUILD(6)다. 모바일은 이 주석이 참조한 파일에 한 번만 있는지 대조한다.
- [모바일 해석기](../../crates/spinon-ffi/src/runtime_gpu/ffi/embedded/style.rs)는 검증된 스냅샷에서 지시문과 그래프가 일치하는지 다시 확인한다. 자식 파일을 순서대로 방문하고 각 본문 사이에 줄바꿈을 넣은 후 부모 본문을 붙인다. 모든 스타일을 한 번씩 방문한 경우에만 진입 스타일을 첫 JS 실행 전에 문서에 적용한다. 기기에서 경로를 열거나 추가 네트워크 요청을 보내지 않는다.
- [서명 앱](0133-ota-gpu.md)도 이 해석기를 사용한다. 잘못된 스타일 참조는 후보 실행을 중단한다. 재사용 단위는 파일의 내용 해시다. 자식 변경으로 이미 전달한 부모 파일을 다시 보내지 않는다. 다른 런타임이 이 기능을 제공하는지는 앱의 runtimeId 관리자가 확인한다.
