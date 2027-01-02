# 0081 · C04.12 기본 root HTML runtime 렌더링

**계약 버전:** `0.1.0-draft` · 출시 전 숫자 버전 고정<br>
**상태:** 일반 root HTML GPU runtime의 제한된 블록·Flex·인라인 텍스트·문서에 포함된 PNG 및 초기 page-scale mapping slice 구현 중 · C04.12/C15/C16/C19 미완료 · 공개 API 아님

## 목적과 경계

`RuntimeSession::new_runtime_gpu_with_root_html(source)`와 `spinon_runtime_gpu_host_new_with_root_html()`은 앱이 전달한 HTML bytes를 기존 HTML5 parser로 한 번 파싱하고, 그 document를 V8 session의 `HostDocument`, Stylo cascade, Taffy layout, Parley shaping/raster와 WGPU `RuntimeRenderSnapshot`에 연결한다. 별도의 fixture DOM이나 tag/id/text를 선택하는 paint route를 만들지 않는다. 앱 예제의 C04.12 launch argument는 같은 일반 host 생성자의 데모 진입점이다.

이 계약은 첫 제품 경로의 지원 subset과 실패 원자성을 고정한다. 일반 browser compatibility, 전체 C04.12 문서 환경, C15/C16 텍스트, C19 색/painter 지원 완료를 뜻하지 않는다.

## 입력과 환경

- C ABI 입력은 NUL 종료가 필요 없는 UTF-8 bytes이며 최대 길이는 1,048,576 bytes다. malformed UTF-8, 빈/과대 입력, HTML parse/session 생성 실패는 host 생성 실패로 반환한다. source는 호출 중 읽히며 parsed document가 입력 buffer 수명에 의존하지 않는다.
- root element는 HTML namespace의 `html`이어야 하며 HostDocument의 generation/document/render-tree revision이 cascade, layout, raster, scene key와 일치해야 한다.
- viewport와 device scale factor는 runtime environment API로 전달한다. Android/iOS 데모는 `320×240 CSS px`를 사용하고, OS light/dark scheme 변경 때 환경 revision과 계산 scene을 갱신한다. 캡처한 화면은 meta viewport, meta color-scheme, CSS `color-scheme` 및 `prefers-color-scheme` cascade를 같은 parsed source에서 확인한다.
- `<meta name="viewport">`에서 얻은 layout viewport와 visual viewport를 분리해 유지한다. 이 기본 root HTML GPU host는 환경 snapshot의 `device_scale_factor`와 초기 `page_scale`을 environment revision에 묶어 root HTML render scene에 적용한다. scene revision이 snapshot과 다르거나 mapping이 없으면 scene publish를 거부한다. CSS layout, media query, scene CSS viewport와 hit-test frame은 CSS px로 남는다.
- 화면 text는 Parley/Fontique Android system-font 또는 Apple CoreText backend를 사용한다. 테스트 fixture의 Ahem/Noto payload를 기본 artifact로 복사하지 않는다. 실제 선택 family와 glyph metrics는 대상 OS/font database에 따라 달라진다. Android의 `sans-serif`와 `system-ui`는 Roboto, `monospace`는 Droid Sans Mono를 쓴다. 시스템의 `fonts.xml`에 적힌 글꼴과 같다.

## 문단의 색 글자

0.1.0-draft · U04. [문서 앱](../api/cli.md#문단의-방향)의 방향과 줄바꿈은 조판할 때 결정한다. 색 글자는 [Parley가 배치한 원점과 기준선](../../crates/spinon-text-layout/src/engine/raster.rs)을 사용한다. 회전하지 않은 시스템 글꼴 경로에서 COLR·sbix·CBDT 표가 있고 한 글리프로 조판한 [이모지](../../crates/spinon-text-layout/src/engine/emoji.rs)라면 앱의 렌더 스레드가 [Android Canvas](../../packages/cli/native/SpinonEmoji.java) 또는 [iOS CoreText](../../packages/cli/native/ios_emoji.h)를 호출한다. 테스트용 글꼴을 앱에 넣지 않는다.

[등록 함수](../../crates/spinon-ffi/src/runtime_gpu/ffi/emoji.rs)는 프로세스 수명의 콜백 하나를 최초 한 번 받는다. 입력 문자는 UTF-8 기준 최대 128바이트이고 함수에는 UTF-16 주소와 단위 수를 준다. 크기는 물리 픽셀로 0보다 크고 512 이하다. 투명하게 초기화한 정사각형의 한 변은 글자 크기의 두 배를 올림한 값이다. 원점과 기준선을 받으며 호출 중에만 읽고 쓰고 0xAARRGGBB를 남긴다. 등록하지 않았거나 그리지 못하면 기존 Swash 경로로 돌아간다. 해당 경로에서 그림을 얻지 못하면 빈자리가 생길 수 있다. 글꼴·복합 문자·회전별 전체 호환은 미검증이다.

[장면](../../crates/spinon-render/src/runtime/text.rs)은 단색 마스크 또는 알파를 곱하지 않은 sRGB RGBA를 저장한다. 잘못된 길이와 크기를 거부한다. 배경을 글자로 오릴 때는 알파만 쓴다. [GPU 저장 공간](../../crates/spinon-render-wgpu/src/renderer/glyphs/atlas.rs)은 단색 문단에서 픽셀당 1바이트, 색 글자가 있는 문단에서 4바이트이며 64 MiB 한도를 유지한다. 같은 줄의 단색 글자는 지정한 색, 색 글자는 본래 색으로 그리며 글자색의 알파와 잘림은 두 경우 모두 반영한다. [GPU 읽기와 앱 화면](evidence/u04-document-type-2026-12-29/README.md)에서 혼합 줄을 대조했다.

## 지원 subset

- visible namespace는 HTML만 허용한다. visible `display:block` element는 기존 Block/paint profile을 사용한다. `display:none` subtree는 layout/paint에서 제외한다. 쓸 수 있는 요소와 기본 스타일은 [요소의 기본 스타일](#요소의-기본-스타일)에서 정한다.
- block-owned direct text와 nested inline run은 실제 HostDocument source order, UTF-16 source ranges, computed style, Taffy available width, Parley shaping과 glyph raster snapshot을 따른다.
- computed `font-family`, positive `font-size`, numeric `font-weight`, `font-style: normal|italic|oblique`, `line-height: normal|<0 이상의 px>`를 사용한다. `normal` line height는 선택된 font metrics를 사용한다. 글줄은 화면의 배율에 맞춰 [기기의 픽셀](0070-c15-1-inline-text-layout.md#줄이-놓이는-자리)에 놓는다.
- paragraph flow subset은 [`white-space`·`word-break`·`overflow-wrap`](#줄바꿈), `direction: ltr|rtl`, `line-break:auto`, [`text-align`](#글자-정렬), [`text-transform`](#줄임-속성과-초기값), `writing-mode:horizontal-tb`, [`letter-spacing`·`word-spacing`·`text-indent`](#글자-간격과-들여쓰기)다.
- text color는 gamut mapping 후 encoded 8-bit sRGB에 정확히 놓여야 한다. display, text style/color, layout frame, font lookup, glyph raster, source mapping 또는 revision 검증이 실패하면 부분 render scene을 게시하지 않는다.

### 요소의 기본 스타일

`section`, `header`, `figure`, `pre` 같은 요소를 따로 꾸미지 않아도 Chrome과 같은 여백과 글꼴로 보인다. [규칙](../../crates/spinon-style/resources/ua/root-html-v0.css)은 UA origin에 들어가므로 작성자의 스타일이 언제나 이긴다.

```html
<figure>
  <img src="data:image/png;base64,…" alt="" style="display:block; width:100%">
  <figcaption><small>호수 <var>A</var> 지점</small></figcaption>
</figure>
<pre><code>let step = 2;
walk(step);</code></pre>
<aside id="notice" hidden>비가 와서 길이 미끄럽다.</aside>
```

| 쓰임 | 요소 |
| --- | --- |
| 블록 | `address` `article` `aside` `blockquote` `dd` `div` `dl` `dt` `figcaption` `figure` `footer` `h1`~`h6` `header` `hgroup` `main` `nav` `p` `hr` `pre` `search` `section` |
| 글 사이의 상자 | `button` `img` |
| 인라인 | `abbr` `b` `big` `cite` `code` `data` `del` `dfn` `em` `i` `ins` `kbd` `label` `mark` `s` `samp` `small` `span` `strike` `strong` `sub` `sup` `time` `tt` `u` `var`, 이름에 `-`가 있는 사용자 정의 요소 |

- `font-family`가 `monospace` 하나뿐이면 글자 크기의 기본값은 13px다. `monospace, serif`처럼 다른 글꼴을 함께 쓰면 16px다.
- 인라인 요소는 512단계까지 겹칠 수 있다. 초기 HTML은 문서 전체의 깊이가 256단계까지다. 인라인 요소의 배경과 테두리, 여백은 [따로 정한다](#인라인-요소의-배경과-테두리).
- `hidden` 속성이 있는 요소는 자리를 차지하지 않는다. 작성자가 `display`를 지정하면 다시 보인다. `dir="rtl"`은 블록과 그 안의 글을 오른쪽에서 시작한다.
- 기본 모양을 아직 그리지 못하는 요소가 화면에 보이면 `unsupported_visible_root_html_element` 또는 `unsupported_visible_root_html_inline_element`로 보고한다. `a`, `wbr`, `q`, `details`, 폼 컨트롤이 여기에 속한다. 인라인이 기본인 요소는 `display:block`을 지정하면 받지만 줄이나 배경 같은 기본 모양은 그리지 않는다.
- `dir="auto"`, 인라인 요소의 `dir`, `hidden="until-found"`, `title`이 있는 `abbr`, `hr`의 `align`, `color`, `noshade`, `size`, `width`는 `unsupported_visible_root_html_attribute`로 보고한다. `property`에는 `dir: auto`처럼 속성과 값을 담는다.
- 글자 크기는 화면 픽셀의 1/64 단위로 반올림해 글자와 줄 높이에 쓴다. `em`으로 적은 다른 길이는 반올림하지 않은 크기를 따른다. `font-size:large`처럼 이름으로 정한 크기에 비율을 곱한 뒤 `monospace`로 바꾸면 Chrome보다 크게 보인다.

[요소의 조합 2,102개](evidence/root-html-elements/README.md)에서 상자와 줄, 글자의 자리와 글꼴을 Chrome과 비교했다.

### 글 사이의 이미지와 상자

`img`와 `button`, `display`가 `inline-block`, `inline-flex`, `inline-grid`인 요소는 글 사이에 한 글자처럼 놓인다. 안쪽은 블록이나 Flex, Grid로 배치한다.

```html
<p>
  <img src="data:image/png;base64,…" alt="" style="width:16px; height:16px"> 물을 아껴 주세요.
  <span style="display:inline-block; padding:2px 12px; border-radius:14px">반그늘</span>
  <button>담기</button>
</p>
```

- 상자의 양옆에서는 문장 부호가 있어도 줄을 나눌 수 있다. 문단보다 넓은 상자도 한 줄에 둔다.
- 너비를 정하지 않으면 내용에 맞추되 문단의 너비를 넘지 않는다. 백분율은 문단의 너비로 계산한다.
- 상자 앞의 줄바꿈 없는 공백이나 여는 괄호, 따옴표는 내용의 너비를 잴 때만 상자와 붙인다.
- 줄에서는 기준선을 맞춘다. 다른 자리에 놓으려면 [`vertical-align`](#줄-안에서-위아래로-맞추기)을 쓴다.

| 상자 | 글의 기준선에 맞추는 자리 |
| --- | --- |
| `inline-block` | 마지막 줄. 넘친 내용을 자르면 바깥 여백의 아래쪽 끝 |
| `inline-flex` `inline-grid` | 첫 줄 |
| `button` | 마지막 줄. 글이 없으면 안쪽 여백 위의 끝 |
| `img`, 글이 없는 상자 | 바깥 여백의 아래쪽 끝 |

- 상자는 앞의 글 위에 그리고, 뒤의 글은 상자 위에 그린다. `position:relative`, `z-index`, `opacity`는 블록에 쓸 때와 같다.
- 바깥 요소의 밑줄은 상자 안의 글에 이어지지 않는다.

[글과 상자를 섞은 문단 779개](evidence/root-html-inline-block/README.md)의 자리와, 겹친 상자 260가지의 픽셀과 입력을 Chrome과 비교했다.

### 버튼의 기본 모양

`button`은 꾸미지 않아도 Chrome의 기본 단추로 보인다. 크기와 글꼴, 안쪽 여백, 글자색, 그림자만 정하면 이 모양이 남는다. 배경이나 테두리, 둥근 모서리를 하나라도 정하면 CSS로 그린 상자가 된다.

```html
<button>더하기</button>
<button disabled>준비 중</button>
<button style="border:0; border-radius:10px; background-color:#244878; color:#fff">결제하기</button>
```

| 버튼 | 면 | 선 | 글자 |
| --- | --- | --- | --- |
| 밝은 화면 | `#efefef` | `#767676` | `#000000` |
| 어두운 화면 | `#6b6b6b` | 면과 같음 | `#ffffff` |
| 밝은 화면에서 `disabled` | 반투명한 `#efefef` | 반투명한 `#767676` | `#101010`의 30% |
| 어두운 화면에서 `disabled` | `#363636` | 면과 같음 | `#ffffff`의 30% |

- 기본 글꼴은 `13.3333px sans-serif`이고 바깥의 글꼴과 줄 높이를 이어받지 않는다. 안쪽 여백은 `1px 6px`, 테두리는 `2px outset`이다. 기본 모양의 선은 1px이지만 배치에는 2px 테두리를 쓴다.
- `background-color`와 `background-image`, `border-color`처럼 배경과 테두리에 속한 속성을 쓰면 기본 모양이 사라진다. `background-repeat`만 예외다. 기본값과 같은 값을 써도 사라지고, `revert`로 되돌리면 다시 나온다.
- `appearance:none`은 기본 모양만 없앤다. 회색 배경과 돌출된 테두리는 남는다. `auto`와 `button` 같은 컨트롤의 이름도 받는다.
- `appearance`가 `none`이 아니면 `display:inline`은 `inline-block`으로, `table`과 `list-item`은 `block`으로 배치한다.
- `disabled`는 값과 관계없이 속성이 있으면 적용한다. 선택자에는 `:disabled`와 `:enabled`를 쓴다. `removeAttribute()`가 아직 없어서 V8 코드로 속성을 지울 수는 없다.
- 어두운 화면의 모양은 버튼이나 바깥 요소의 `color-scheme`을 따른다.
- 누르고 있거나 포커스가 있을 때의 모양은 아직 그리지 않는다.

[버튼을 놓은 문서 150가지의 픽셀과 입력, 스크롤 범위](evidence/root-html-buttons/README.md)를 Chrome과 비교했다.

### 줄 안에서 위아래로 맞추기

글 사이의 상자와 인라인 요소에 `vertical-align`을 쓴다. `sub`와 `sup`는 기본으로 한 단계 작은 글자를 아래와 위에 놓는다.

```html
<p>
  <img src="data:image/png;base64,…" alt="" style="width:48px; height:48px; vertical-align:middle">
  H<sub>2</sub>O 300<sup>mL</sup>
  <span style="display:inline-block; vertical-align:top">새 잎</span>
</p>
```

| 값 | 맞추는 자리 |
| --- | --- |
| `baseline` | 부모의 기준선 |
| `middle` | 부모의 기준선에서 `x` 높이의 절반만큼 위 |
| `sub` `super` | 부모 글자 크기의 1/5만큼 아래, 1/3만큼 위. 화면의 1픽셀을 더 옮긴다 |
| `text-top` `text-bottom` | 부모 글꼴의 위쪽 끝과 아래쪽 끝 |
| 길이, 백분율 | 부모의 기준선에서 그만큼 위. 음수이면 아래. 백분율은 자신의 `line-height`에서 잰다 |
| `top` `bottom` | 줄의 위쪽 끝과 아래쪽 끝 |

- 옮긴 글과 상자가 들어가도록 줄이 높아진다. 줄보다 높은 상자를 `top`이나 `bottom`에 맞추면 반대쪽으로 줄을 넓힌다.
- 바깥 요소의 밑줄은 옮긴 글 아래에서도 똑바로 이어진다. 윗줄과 취소선은 옮긴 글을 따라간다.
- 블록과 Flex, Grid의 항목에서는 효과가 없으므로 어떤 값이든 받는다.
- `middle 5px`처럼 기준을 둘 이상 쓴 값과 `first`, `center`는 `unsupported_computed_value`로 보고한다. Chrome은 이런 선언을 버린다. `min()`과 `max()`에 백분율을 섞은 값도 아직 받지 않는다.
- `img`의 `align`, `border`, `hspace`, `vspace` 속성은 `unsupported_root_html_image`로 보고한다.

[위아래로 옮긴 문단 477개](evidence/root-html-vertical-align/README.md)의 자리와, 겹친 카드 240가지의 픽셀과 입력을 Chrome과 비교했다.

### 반투명한 묶음

`opacity`를 쓴 요소는 자손까지 하나로 합친 뒤 뒤에 있는 그림과 섞는다. 겹친 자손끼리는 비치지 않는다.

```html
<article style="position:relative; opacity:.45">
  <div></div>
  <p style="position:absolute; top:4px; left:48px">품절</p>
</article>
```

- 새 쌓임 맥락을 만든다. `position`이 없어도 `z-index: 0`인 층으로 그린다. `0`이어도 입력을 받는다. 흐리게 하지 않고 층만 묶으려면 `isolation:isolate`를 쓴다. 음수 층으로 놓은 자손이 이 요소의 뒤로 가지 않는다.
- `html`의 불투명도는 페이지로 번진 배경까지, `body`의 불투명도는 자신의 상자와 내용까지 적용한다.
- 여덟 단계보다 깊게 겹친 묶음은 거부한다. 인라인 요소에 쓰는 방법은 [따로 정한다](#줄-안의-요소-옮기기).

[묶음을 섞은 문서 240가지](evidence/root-html-opacity/README.md)의 픽셀과 입력을 Chrome과 비교했다.

### 기준 상자와 화면에 붙인 상자

`position:absolute`는 `position`을 정한 가장 가까운 조상에, `position:fixed`는 화면에 상자를 붙인다. 흐름에서 자리를 차지하지 않으므로 다른 상자는 움직이지 않는다.

```html
<section style="position:relative; height:120px">
  <p style="position:absolute; top:-8px; right:10px">새 사진</p>
  <p style="position:absolute; inset:auto 0 0">물안개 낀 호수</p>
</section>
<footer style="position:fixed; right:16px; bottom:16px">지도 보기</footer>
```

- 마주 보는 두 위치를 정하고 크기를 `auto`로 두면 그 사이를 채운다. 하나만 정하면 내용만큼 줄어든다. `margin:auto`로 가운데에 놓을 수 있다.
- 위치를 정하지 않으면 원래 있던 자리에 놓는다. 원래 인라인이던 요소는 앞 글자의 바로 뒤에, 블록이던 요소는 그 줄의 아래에 놓는다. 블록이던 요소가 줄의 맨 앞에 있으면 줄의 위쪽 끝에 놓는다. 앞뒤의 글은 이어진다.
- 백분율은 기준 상자의 안쪽 여백 상자에서 계산한다. 높이를 내용으로 정한 기준 상자도 된다. [줄 안의 요소](#줄-안의-요소에-붙인-상자)도 기준이 된다.
- `overflow:hidden`은 기준 상자이거나 그 조상일 때만 자른다. `fixed`는 잘리지 않는다. 조상을 [옮기거나 키웠으면](#옮기고-키운-상자) 화면이 아니라 그 조상에 붙고 함께 잘린다.
- `fixed`는 `z-index`가 없어도 자손의 층을 자기 안에 가둔다. Flex와 Grid에 직접 넣은 절대 위치 요소는 `order`를 0으로 보고 쌓는다.

[절대 위치 상자 318가지의 픽셀과 입력, 글 사이의 자리 868가지](evidence/root-html-absolute/README.md)를 Chrome과 비교했다.

### 옮긴 상자와 겹치는 순서

`position:relative`와 `top`, `right`, `bottom`, `left`로 상자를 옮긴다. 원래 자리는 비워 두므로 다른 상자는 움직이지 않는다. 겹친 상자의 위아래는 `z-index`로 정한다.

```html
<section style="position:relative; z-index:0">
  <article>호수 산책길</article>
  <article style="position:relative; left:-20px; z-index:1; margin-top:-24px">공원 놀이터</article>
</section>
<aside style="position:relative; top:-14px">모두 세 곳</aside>
```

- `z-index`는 `position`을 정한 요소와 Flex, Grid의 항목에 적용한다. 다른 요소에서는 받고 무시한다. 정수이면 자손의 층을 자기 안에 가두고, `auto`이면 가두지 않는다.
- 음수 층은 부모의 배경 위, 흐름을 따라 놓인 상자의 아래에 그린다. 값이 같으면 문서에서 뒤에 있는 요소가 위에 있다. 입력도 위에 그린 요소가 받는다.
- 부모의 높이가 정해지지 않으면 백분율로 쓴 `top`과 `bottom`은 `auto`와 같다.
- 쌓임 맥락을 만든 상자에 바로 놓인 글에서는, 줄의 빈 곳보다 음수 층이 먼저 입력을 받는다.
- 인라인 요소는 [줄 안에서 옮긴다](#줄-안의-요소-옮기기). 상자를 만들지 않는 `display:none` 요소에서는 받고 무시한다.

[겹친 상자 274가지의 픽셀과 점 328,800개의 입력](evidence/root-html-position/README.md)을 Chrome과 비교했다.

### 줄 안의 요소 옮기기

인라인 요소에도 `position:relative`와 `opacity`를 쓴다. 제목 옆의 표시를 조금 올리거나, 문장에서 품절된 이름만 흐리게 할 때 쓴다. 널리 쓰는 초기화 CSS도 `sub`와 `sup`를 이 방법으로 옮긴다.

```html
<h1>오늘의 커피<span style="position:relative; top:-8px; left:4px">신규</span></h1>
<p>원두 20g<sup style="position:relative; top:-.5em; line-height:0; vertical-align:baseline">1</sup></p>
<p>아메리카노 <span style="opacity:.35">품절</span></p>
```

- 줄은 옮기기 전의 자리로 나눈다. 앞뒤의 글은 움직이지 않고 줄도 높아지지 않는다. 요소 안에 있는 글과 배경, 이미지와 `inline-block`은 함께 옮긴다. 겹쳐 쓰면 거리를 더한다.
- 백분율은 문단을 담은 블록의 안쪽 크기에서 구한다. 블록의 높이가 내용에 달렸으면 백분율로 쓴 `top`과 `bottom`은 `auto`와 같다. `left`와 `right`를 모두 쓰면 글을 시작하는 쪽을 따른다.
- 요소는 문단의 나머지 글과 따로, [층의 순서](#옮긴-상자와-겹치는-순서)대로 그린다. `z-index`도 쓸 수 있다. 바깥 요소가 그은 밑줄은 옮기지 않고, 윗줄과 취소선은 글을 따라간다. 바깥 요소를 두르는 선은 옮긴 요소까지 두른다.
- `text-overflow`로 넣은 줄임표는 제자리에 있다. 줄임표에 가려진 상자 안에서도 옮긴 글은 보인다. 스크롤 범위에는 옮긴 자리도 들어간다.
- 옮긴 요소 안에 `position:absolute`를 쓰면 [그 요소를 기준으로 상자를 놓는다](#줄-안의-요소에-붙인-상자).

[옮기고 겹친 문서 150가지의 픽셀과 입력, 스크롤 범위](evidence/root-html-inline-relative/README.md)를 Chrome과 비교했다.

### 줄 안의 요소에 붙인 상자

인라인 요소에 `position:relative`를 쓰면 안에 놓은 `position:absolute` 상자의 기준이 된다. 글자 옆의 숫자나 고른 갈래의 밑줄, 낱말 아래의 풀이처럼 글자의 너비를 따라가는 장식에 쓴다.

```html
<style>
  .on { position:relative; }
  .on::after { content:""; position:absolute; left:0; right:0; bottom:-6px; height:3px; background:#244878; }
</style>
<h1><span style="position:relative">받은 소식<b style="position:absolute; left:100%; top:-4px">3</b></span></h1>
<p><span class="on">전체</span> <span>주문</span></p>
```

- 기준은 요소의 테두리 안쪽이다. 안쪽 여백은 기준에 들어간다. 요소가 여러 줄에 걸치면 첫 줄이 시작하는 쪽의 위에서 마지막 줄이 끝나는 쪽의 아래까지가 기준이고, 끝이 시작보다 앞에 있으면 너비는 0이다.
- 요소를 옮기면 상자도 함께 간다. `z-index`를 정하면 자손의 층도 요소 안에 가둔다. `position:fixed`는 줄 안의 요소가 아니라 화면에 붙는다.
- 상자의 크기와 위치, 원래 자리를 정하는 방법은 [기준 상자에 붙인 상자](#기준-상자와-화면에-붙인-상자)와 같다. 앞의 글이 줄을 넘쳤고 바로 뒤에서 줄이 나뉘면 원래 자리는 다음 줄이다.
- 여백이 있는 요소가 이런 상자로 끝나고 바로 뒤가 문단의 끝이나 글 사이의 상자이면, 줄에 들어가지 않은 닫는 여백만 다음 줄로 넘어간다. Chrome의 줄바꿈을 따른다.

[줄 안의 요소에 붙인 문서 240가지의 픽셀과 입력, 스크롤 범위](evidence/root-html-inline-absolute/README.md)를 Chrome과 비교했다.

### 옮기고 키운 상자

`transform`과 `translate`, `scale`로 상자를 그 자리에서 옮기거나 키운다. 창을 한가운데에 놓거나, 누른 단추를 조금 줄이거나, 화면 밖의 판을 밀어 넣을 때 쓴다.

```html
<div style="position:absolute; left:50%; top:50%; transform:translate(-50%,-50%)">쿠폰을 쓸까요?</div>
<article style="transform:scale(.96)">에티오피아 원두 200g</article>
<div style="transform:translateY(100%)">받는 곳을 골라 주세요</div>
```

- 배치는 옮기기 전의 자리로 한다. 앞뒤의 상자는 움직이지 않는다. 스크롤 범위와 입력을 받는 자리는 옮긴 자리를 따른다.
- `translate`의 백분율은 요소의 테두리 상자에서 구한다. `translate`, `scale` 속성은 `transform`보다 먼저 적용하고, `transform-origin`을 중심으로 키운다.
- 변환한 상자는 [층](#옮긴-상자와-겹치는-순서)을 가두고, 안에 있는 `absolute`와 `fixed` 상자의 기준이 된다. `will-change`에 변환이나 `filter`, `contain`의 이름을 적어도 같다. `opacity`나 `position`처럼 층만 가두는 이름은 기준을 만들지 않는다.
- 글과 이미지, 테두리와 그림자는 바뀐 크기로 다시 그린다. 옮긴 거리가 정수 픽셀이 아니면 상자의 가장자리가 흐려진다. 스크롤 상자를 옮기면 그 안의 내용은 가장 가까운 픽셀에 맞춘다.
- 줄 안의 요소에는 적용하지 않는다. `inline-block`과 이미지에는 적용한다.
- 변환한 상자 안에서 글 사이의 요소에 놓은 그러데이션은 요소와 속성을 밝혀 거부한다.

[옮기고 키운 문서 299가지와 스크롤한 문서 79가지의 픽셀과 입력](evidence/root-html-transform/README.md)을 Chrome과 비교했다.

### 돌리고 기울이고 뒤집은 상자

`rotate`로 화살표를 돌리고 `skewX`로 줄무늬를 기울인다. `scaleX(-1)`은 상자와 그 안에 그린 것을 함께 좌우로 뒤집는다.

```html
<div style="width:8px;height:8px;border:solid;border-width:0 2px 2px 0;transform:rotate(45deg)"></div>
<div style="width:12px;height:16px;background:#2f855a;transform:skewX(-28deg)"></div>
<article style="transform-origin:50% 50%;transform:scaleX(-1)">거울</article>
```

- `translate`, `rotate`, `scale` 속성과 `transform` 목록을 이 순서로 합성한다. `matrix()`와 원근이 없는 3차원 함수는 한 요소 안에서 합성한 뒤 화면에 투영한다. 원점의 세 번째 값은 깊이다. 자식은 부모의 평면 위에 그린다.
- `RuntimePixelMap`은 기기의 픽셀에 맞춘 상자의 점을 화면으로 옮긴다. 배치와 쌓임 순서는 [옮기고 키운 상자](#옮기고-키운-상자)와 같다. 스크롤 범위에는 변환한 네 꼭짓점을 담는 사각형을 반영한다. 입력은 화면의 픽셀을 되돌려 보이는 부분에서 찾는다. 넓이가 0이 된 상자는 자리를 차지하지만 그리지 않고 입력도 받지 않는다.
- 테두리, 그림자, 둥근 모서리로 자르는 영역, 이미지와 글도 함께 변환한다. 변환된 영역 안에서 불투명한 자손이 배경 전체를 가리면 가장자리에 부모의 색이 비치지 않도록 해당 배경을 생략한다. 네 단계 아래까지만 확인한다.
- 앱이 주는 거리와 `scroll_state_on_screen`이 돌려주는 위치와 양 끝은 화면의 기기 픽셀이다. `drag`는 이동 방향과 거리를 상자의 축과 배율에 맞추고, 상자의 정수 픽셀 위치와 다음 이동에 쓸 나머지를 장면에 보관한다. 양 끝을 넘긴 거리는 버린다. `scroll_state`와 `set_scroll_px`는 상자 안의 좌표를 쓴다. 새 장면으로 이어받을 때는 같은 요소의 정수 위치만 새 범위에 맞춰 옮긴다.
- Android와 iOS는 관성 이동의 양 끝을 축마다 따로 받는다. 직각이 아닌 변환에서는 가장 가까운 직각으로 끌 방향을 정하고 각 축의 길이로 거리를 환산한다. 비스듬히 움직이는 손가락과 내용이 정확히 겹친다는 보장은 없다.
- `perspective` 속성과 함수, 원근이 있는 `matrix3d()`, `transform-style:preserve-3d`는 `unsupported_computed_value`로 요소와 속성을 알려 준다.

[Chrome 159 비교와 두 앱의 실행 기록](evidence/root-html-turned/README.md)에는 기울인 글과 도형의 가장자리 차이, 화면과 목록 안에서 각각 잰 이동 거리가 있다.

### 요소와 자손의 색상 필터

겹쳐 그린 요소와 자손을 하나로 합친 뒤 `filter`를 적용한다. 아래 예에서는 카드와 그 안의 글이 모두 회색조로 바뀐 뒤 대비가 커진다.

```html
<article style="filter:grayscale(1) contrast(120%); background:#3089c4">
  <p style="color:#fff">지난 주문</p>
</article>
```

- `brightness()`, `contrast()`, `grayscale()`, `hue-rotate()`, `invert()`, `opacity()`, `saturate()`, `sepia()`와 `none`을 받는다. sRGB에서 각 함수를 적용한 직후 채널을 표시 범위로 제한한다. 투명한 픽셀은 반전해도 투명하다.
- `ComputedElementStyle.color_filters`의 순서가 `RuntimePaintCommand::FilterGroup`의 순서다. 이 명령은 열린 묶음의 끝에서 `EndGroup` 바로 앞에 연속으로 놓인다. 묶음 밖의 함수, 잘못된 수치와 순서는 `InvalidPaintCommands`로 거부한다.
- 필터는 쌓임 맥락을 만들고 문서 루트를 제외하면 절대 위치와 고정 위치 자손의 기준이 된다. `opacity(0)`으로 가려도 입력 대상은 그대로다. 페이지 전체에 퍼진 배경에는 `html`의 필터만 적용한다.
- 목록은 16개까지 받는다. `blur()`나 `drop-shadow()`가 섞이거나 목록이 더 길면 계산한 `filter` 전체를 `UnsupportedComputedProperty`로 거부한다. `opacity`와 필터를 함께 쓴 요소는 한 단계로 센다. 여덟 단계보다 깊으면 그리는 순서를 만들 때 `UnsupportedComputedValue`로 거부한다. 뒷배경 필터와 SVG 필터는 지원 범위에 포함하지 않는다.

[Chrome 159, Android와 iOS에서 비교한 색과 입력](evidence/root-html-color-filters/README.md)에는 검사한 지점과 기기별 차이가 있다.

### 도형으로 자른 상자

다음 상자에서는 왼쪽으로 치우친 원 안에 든 부분만 보인다. 원 바깥을 눌러도 이 상자나 안에 있는 글이 입력을 받지 않는다.

```html
<div style="width:104px; height:64px; background:#2e7197; clip-path:circle(25% at 30% 50%)">
  <p>오늘</p>
</div>
```

- 일반 HTML 상자에서 `clip-path:none`, `inset()`과 그 안의 `round`, `circle()`, `ellipse()`를 받는다. 기준 상자는 테두리 상자다. 폭과 높이가 정해지면 `ComputedClipPath::resolve_css_px`가 기준 상자의 왼쪽 위에서 잰 사각형과 모서리 네 곳의 반지름을 돌려준다. 원의 백분율 반지름은 대각선 길이를 √2로 나눈 값을 기준으로 한다. 타원은 각 축의 길이를 쓴다.
- 도형은 쌓임 맥락을 만든다. 배치나 위치 기준은 바꾸지 않는다. `RuntimeRoundedClip`으로 도형 안에서만 상자와 자손을 그리며 `absolute`와 `fixed` 자손에도 같은 도형을 적용한다. 기존 `overflow` 영역과 도형이 겹친 부분만 보인다. 너비나 높이가 0이면 그림과 입력이 모두 사라진다.
- 지원하지 않는 도형과 다른 기준 상자, 글줄에 걸친 일반 인라인은 `UnsupportedComputedProperty`에서 `clip-path`를 보고한다. 문서 루트의 도형은 그리는 범위를 구할 때 `UnsupportedComputedValue`로 거부한다. 다각형, SVG 경로와 마스크는 이 범위에 포함하지 않는다.
- 기기 픽셀에 경계를 맞추므로 곡선 가장자리의 색과 입력이 Chrome과 다를 수 있다. [비교한 지점과 두 앱의 화면](evidence/root-html-clip-path/README.md)에 제외 기준을 적었다.

### 값이 바뀌는 동안의 전환

누른 단추의 색을 서서히 바꾸거나 접어 둔 내용을 펼칠 때 `transition`을 쓴다. 아래 카드는 클래스가 바뀌면 0.2초 동안 흐려지고, 내용의 높이가 늘어나는 만큼 다음 카드가 밀려난다.

```html
<style>
  .card { transition: opacity .2s, transform .2s ease-out; }
  .card.done { opacity: .4; transform: translateX(24px); }
  .more { overflow: hidden; max-height: 0; transition: max-height .3s linear; }
  .open .more { max-height: 120px; }
</style>
```

- 계산값을 보간할 수 있고 이 화면에 그리는 속성이면 배치와 그리기를 가리지 않고 전환한다. `@property`로 등록한 사용자 지정 속성도 형식에 따라 보간한다. `text-align`처럼 중간값이 없는 속성은 `allow-discrete`를 적은 때만 가운데에서 바뀐다. `width:auto`에서 길이로 바꾸는 것처럼 보간할 수 없는 값은 바로 바뀐다.
- 직전에 게시한 화면의 계산값이 출발점이다. 처음 나타난 요소와 `display:none`이던 요소, 게시하기 전에 다시 바뀐 값에서는 시작하지 않는다. 진행 중에 되돌리면 지나온 만큼만 걸린다.
- 중간값은 캐스케이드의 전환 단계에 들어가 `!important`보다 앞선다. `em`으로 적은 길이와 상속한 값, 배치를 함께 다시 계산한다. `rgb()` 계열끼리는 sRGB에서, 다른 색이 섞이면 Oklab에서 섞는다.
- `compute_runtime_root_html_text_paint_cascade_with_transitions`가 직전 화면의 `StyleTransitions`와 시각을 받아 이번 화면의 것을 돌려준다. 화면을 게시하지 않았으면 부른 쪽이 그 결과를 버린다. 시각은 세션을 만든 때부터 흐른 초이고, 프레임에서는 [OS가 알린 프레임의 시작](0122-gpu-frames.md#진행-중인-전환)이다.
- 시간 함수가 0과 1을 벗어나면 불투명도와 크기, 여백, 글자의 굵기, Grid의 트랙은 쓸 수 있는 범위의 끝에서 멈춘다. 자리와 변환은 더 멀리 갔다가 돌아온다.
- 부모와 자식이 같은 상속 속성을 각각 전환하면 Chrome처럼 부모의 값이 바뀔 때마다 자식의 전환을 다시 시작한다. 중간값은 프레임의 간격에 따라 달라진다.
- 문서 전체를 프레임마다 다시 계산한다. 요소가 많은 문서는 한 프레임 안에 끝나지 않을 수 있으며, 그러면 그리는 횟수가 줄고 걸리는 시간은 그대로다.
- `@keyframes`와 `animation`, `@starting-style`, `getAnimations()`는 지원하지 않는다.

[Chrome의 사례 77가지와 세 환경의 중간 화면](evidence/c24-transitions-2027-01-02/README.md)을 비교했다.

### 전환의 이벤트

2027-01-02 · C24.2 · [비교 기준](../../plan/c24-2-transition-events.md) · [앱에서 받기](../api/html-observations.md#전환의-시작과-끝) · [실행 근거](evidence/c24-transition-events-2027-01-02/README.md)

전환의 단계가 바뀌면 그 요소에서 문서까지 `transitionrun`, `transitionstart`, `transitionend`, `transitioncancel`을 보낸다.

- `StyleTransitions::take_events`가 직전에 게시한 화면과 이번 화면의 전환을 견줘 이벤트를 만든다. 게시하지 않은 계산은 이벤트도 버리고 다음 계산에서 다시 정한다.
- 시각이 흘러 생긴 이벤트를 예정한 시각 순서로 먼저 보내고, 스타일이 바뀌어 생긴 취소와 시작을 그다음에 보낸다. 같으면 요소, `::before`, `::after`, 자손 순서이고 그다음은 속성 이름 순서다. Chrome은 함께 시작하거나 취소한 전환끼리의 순서를 정하지 않는다.
- 프레임이 늦어 여러 단계가 한꺼번에 지나도 빠뜨리지 않는다. 지연 중에 끝날 시각까지 지났으면 `transitionstart`와 `transitionend`를 차례로 보낸다.
- `propertyName`은 물리적인 개별 속성의 이름이다. `margin`을 바꾸면 네 방향의 이벤트가 따로 온다. `elapsedTime`은 지연을 뺀 초이며 마이크로초까지 남긴다.
- 지웠거나 그리지 않게 된 요소의 전환은 취소한다. 문서에서 지운 요소의 이벤트는 분리된 나무 안에서만 올라간다.
- `TransitionEvent`에 `animation`과 `pseudoTarget`은 없고, `webkitTransitionEnd`로 바꾸어 부르지 않는다.

### 방향이 섞인 글

`dir`이나 `direction`으로 문단의 방향을 정한다. 방향이 다른 글자와 숫자, 문장 부호가 섞이면 유니코드 양방향 알고리즘의 순서로 놓는다.

```html
<p dir="rtl">
  حافلة 12 (الميناء)<br>
  Airport <img src="data:image/png;base64,…" alt="" style="width:12px; height:12px">
</p>
```

- `br`이나 보존한 줄바꿈 문자로 줄을 바꾸면 줄마다 순서를 따로 정한다. 줄 끝의 문장 부호와 상자는 다음 줄의 글자에 영향을 받지 않는다.
- 인라인 요소에 `direction`만 쓰면 글자의 차례는 그대로이고, 요소가 여러 줄에 걸칠 때 처음과 끝의 여백과 테두리가 놓이는 쪽만 바뀐다. `rtl`인 요소는 첫 줄의 오른쪽에서 시작해 마지막 줄의 왼쪽에서 끝난다. [카드 499가지](evidence/root-html-bidi-text/README.md#요소의-방향과-여백)의 픽셀과 입력을 Chrome과 비교했다.
- `dir`은 블록에 쓴다. 인라인 요소의 `dir`과 `dir="auto"`는 `unsupported_visible_root_html_attribute`, `bdi`와 `bdo`는 `unsupported_visible_root_html_element`, `unicode-bidi`는 `unsupported_computed_value`로 보고한다.

[문단 832개](evidence/root-html-bidi-text/README.md)에서 글자가 놓인 순서를 Chrome과 비교했다.

### 글의 방향을 따르는 크기와 여백

`margin-inline`과 `padding-block`, `border-inline-start`, `inline-size`처럼 글이 시작하는 쪽과 끝나는 쪽으로 크기와 여백, 테두리를 정한다. 줄임 속성과 최소·최대 크기도 받는다.

```html
<section dir="rtl">
  <article style="max-inline-size:200px; padding-inline:14px 10px; border-inline-start:5px solid #244878">호수에서 만나요.</article>
  <article style="max-inline-size:200px; margin-inline-start:auto">네, 곧 갈게요.</article>
</section>
```

- 방향은 요소 자신의 `direction`으로 정한다. 물리 속성과 함께 쓰면 나중에 쓴 선언이 이긴다.
- `position`이 `static`이면 `inset-inline`과 `top`은 받고 무시한다.

[상자 180개의 픽셀](evidence/root-html-logical-properties/README.md)을 배율 1과 2.625에서 Chrome과 비교했다.

### 줄임 속성과 초기값

`font`와 `background`는 쓰지 않은 하위 속성까지 초기값으로 되돌린다. 지원하지 않는 속성도 초기값으로만 쓰면 화면을 바꾸지 않으므로 받는다. 스타일시트와 `style` 속성에 같은 규칙을 쓴다.

```html
<style>
  body { font: 16px/1.5 sans-serif; background: var(--page, #edf2f7); }
  h2 { font: 600 13px/20px sans-serif; text-transform: uppercase; }
  button { border: 0; outline: none; transition: none; font: inherit; }
</style>
```

- `contain`, `backdrop-filter`처럼 지원하지 않는 속성도 같다.
- 값이 초기값인지는 스타일을 계산한 뒤에 확인한다. 초기값이 아니면 `unsupported_computed_value`와 함께 요소의 번호와 `opacity: 0.5` 같은 속성과 값을 알려 준다. 그리지 않는 `display:none` 요소는 확인하지 않는다.
- `::marker`와 `::first-letter`는 거부한다. `::before`와 `::after`는 [상자를 덧붙이는 데](#요소의-앞뒤에-상자-덧붙이기) 쓴다.
- `-moz-`, `-ms-`, `-o-`, `-khtml-`로 시작하는 속성과 값, 선택자는 Chrome도 읽지 않으므로 무시한다. `-moz-osx-font-smoothing`이 있는 초기화 스타일을 그대로 쓸 수 있다.
- `-webkit-text-stroke`나 `-webkit-box-reflect`처럼 Chrome이 그리는 `-webkit-` 속성은 화면이 같은 값일 때만 받는다. 다른 값이면 스타일시트에서는 `cascade_failed`, `style` 속성에서는 `cascade_diagnostics`와 함께 적힌 자리를 알려 준다. 요소마다 기본값이 다른 `-webkit-margin-before` 같은 옛 이름은 언제나 거부한다. `-webkit-font-smoothing`처럼 휴대전화의 화면에 영향이 없는 속성은 받고 무시한다.
- `text-transform`은 `none`, `uppercase`, `lowercase`, `capitalize`를 받는다. 요소마다 다르게 쓸 수 있고 화면에 그리는 글자만 바뀐다. 목록의 표시와 버튼은 바깥의 값을 이어받지 않는다. 문서의 언어에 따라 달라지는 규칙은 적용하지 않는다.

[문단 834개](evidence/root-html-font-shorthand/README.md)의 글을 Chrome과 비교했고, 선언 30묶음을 받거나 거부하는지 확인했다.

### 초기화 CSS와 규칙 묶기

작성자 시트의 `font-variation-settings: var(--axes, normal)`은 모든 시트와 현재 인라인에 해당 사용자 속성의 선언이나 등록이 없을 때 기본값으로 처리한다. 대소문자와 이스케이프를 CSS 식별자로 비교한다. 조건 안의 정의도 보수적으로 센다. 정의가 있거나 스캔 깊이를 넘기거나 대체값이 단일 normal이 아니면 기존 스타일 진단을 보존한다. 글꼴 축을 직접 바꾸는 값은 이 경로에서 받지 않는다. [생성 CSS와 기본값 비교](evidence/u01-generated-css-2026-12-28/README.md)에서 두 모바일의 최초 오류와 수정 결과를 확인했다.

`normalize.css`나 Tailwind의 `preflight.css` 같은 초기화 CSS를 고치지 않고 넣는다. 규칙은 `@layer`와 `@media`, `@supports`로 묶거나 다른 규칙 안에 적는다.

```html
<style>
  @layer base, components;
  @layer base { button { border: 0; background: none; font: inherit; } }
  @layer components {
    .card { padding: 16px; & > button { cursor: pointer; } }
    .locked { cursor: not-allowed; & > * { opacity: .4; pointer-events: none; } }
    @media (prefers-reduced-motion: reduce) { .banner { background: #fbb6ce; } }
  }
</style>
```

- 지원하지 않는 선언이 있어도 조건이 맞지 않는 규칙 안이면 받는다. 조건이 맞는 규칙과 층, 중첩 규칙 안에서는 바깥에 쓴 것과 똑같이 거부한다.
- `@supports`에는 이 화면에 그릴 수 있는지 답한다. `(backdrop-filter: blur(4px))`처럼 Chrome은 그리고 이 화면은 그리지 못하는 선언을 물으면 틀리다. 그래서 페이지가 준비한 다른 모양을 쓴다.
- `@media`의 기능은 Chrome과 같은 것을 읽고, Chrome도 모르는 기능은 틀린 것으로 본다. 앱에서 어떻게 답할지 정하지 않은 `display-mode`와 `device-posture`, `-webkit-transform-3d`는 `cascade_failed`로 보고한다.
- `prefers-reduced-motion`은 기기의 접근성 설정을 따른다. Android의 "애니메이션 삭제"와 iOS의 "동작 줄이기"다. 앱을 쓰는 중에 바꿔도 다시 그린다.
- `@property`로 등록한 사용자 지정 속성은 형식과 초기값, 상속 여부를 따른다. `@page`와 `@keyframes`, `@starting-style`처럼 멈춘 화면을 바꾸지 않는 규칙과 Chrome도 모르는 규칙은 넘어간다. [크기가 정해진 기준 상자](0157-container-size.md)에서 `@container`의 크기 조건을 평가한다. `@counter-style`, `@font-face`, `@function`, `@import`, `@namespace`, `@scope`는 `cascade_failed`로 보고한다.
- 스타일 엔진이 읽지 못하는 속성은 화면이 같은 값만 받는다. `text-size-adjust:100%`와 `hyphens:manual`이 그렇다. `user-select`와 `caret-color`, `tab-size`, `quotes`도 아직 화면이 달라지지 않으므로 받는다.
- `input`과 `select`, `textarea`, `meter`, `progress`에만 쓰는 규칙은 이 요소들이 화면에 없으므로 내용과 관계없이 받는다. `::-webkit-search-decoration`처럼 컨트롤의 안쪽을 가리키는 선택자도 받는다.

`cursor`와 `pointer-events`는 [입력을 받는 가장 안쪽 요소](#그리는-순서와-입력)를 기준으로 삼는다.

- `cursor`는 마우스를 연결한 Android 기기에서 포인터의 모양을 바꾼다. 키워드를 모두 받고, `auto`는 글자 위에서도 화살표다. `url()`은 `unsupported_computed_value`로 보고한다. iOS에서는 포인터의 모양이 바뀌지 않는다.
- `pointer-events:none`을 쓴 요소의 자리에서는 아래에 있는 요소가 입력을 받는다. 자손에 `auto`를 쓰면 그 자손은 다시 받는다. `visible` 같은 SVG의 값은 받지 않는다.

[초기화 CSS 아홉 가지를 넣은 문서 54가지와 규칙을 섞은 문서 120가지](evidence/root-html-resets/README.md)를 Chrome과 비교했다.

### 목록

`ul`, `ol`, `menu`의 `li`에 점이나 번호를 붙인다. 표시는 항목의 테두리 상자 바깥에 놓이고 항목의 첫 줄에 맞춘다.

```html
<ol start="3" type="a">
  <li>호수 입구에서 만납니다</li>
  <li>다리를 건넙니다<ul><li>난간을 잡습니다</li></ul></li>
  <li value="9">쉬어 갑니다</li>
</ol>
```

- `list-style-type`에 `disc`, `circle`, `square`, `none`, `decimal`, `decimal-leading-zero`, `lower-alpha`, `upper-alpha`, `lower-latin`, `upper-latin`, `lower-roman`, `upper-roman`, `lower-greek`와 따옴표로 묶은 글을 쓴다. 점 목록은 깊이에 따라 `disc`, `circle`, `square`가 된다.
- 번호는 가장 가까운 목록에서 센다. `start`, `reversed`, `value`, `type`을 받는다. 화면에 없는 항목과 `display`를 `block`으로 바꾼 `li`는 세지 않는다. 글자나 로마 숫자로 쓸 수 없는 번호는 십진수로 쓴다.
- 안쪽 여백과 `text-align`은 표시를 움직이지 않는다. 글이 오른쪽에서 왼쪽으로 흐르면 표시가 오른쪽에 놓인다. 내용이 없는 항목도 한 줄만큼 높다.
- 표시는 항목의 글자색을 쓰고, 누르면 항목이 입력을 받는다.
- `list-style-position:inside`, `list-style-image`, `symbols()`와 다른 번호 이름을 쓰면 새 장면을 게시하지 않는다.

[목록 85개의 표시 775개와 그림 44가지](evidence/root-html-lists/README.md)를 Chrome과 비교하고 남은 차이를 정리했다.

### 인라인 요소의 배경과 테두리

문장 안의 요소에 배경과 테두리, 여백을 지정하면 글자를 감싸는 상자를 그린다. 요소가 여러 줄에 걸치면 줄마다 상자를 그리고, 여백과 세로 테두리는 요소가 시작하는 곳과 끝나는 곳에만 둔다. `mark`는 노란 배경에 검은 글자다.

```html
<p>
  <mark>둘레길</mark>을 걸었다.
  <span style="margin-right:4px; border:2px solid #244878; padding:2px 8px; background-color:#90dbc7">가을</span>
</p>
```

- 상자의 높이는 요소의 글꼴로 정하고 `line-height`와 관계없다. 위아래의 `padding`과 테두리는 줄 사이를 넓히지 않아서 이웃한 줄과 겹칠 수 있다. 위아래 `margin`은 무시한다.
- 좌우의 `padding`, 테두리, `margin`은 줄에서 자리를 차지하고 음수 `margin`도 쓸 수 있다. 끝나는 여백이 줄에 들어가지 않으면 그 앞의 낱말부터 다음 줄로 간다. 줄을 나누는 자세한 규칙은 [0070](0070-c15-1-inline-text-layout.md#인라인-요소의-상자)에 있다.
- 줄의 앞에서부터 상자와 글자를 차례로 그린다. 뒤에 있는 요소의 배경이 앞의 글자와 겹치면 글자를 덮는다. 색과 테두리의 모양은 [블록의 테두리](#테두리의-모양과-모서리)와 같은 범위를 받는다.
- 문단 밖으로 나온 상자도 문단의 요소가 입력을 받는다.
- `padding`과 `margin`에는 px와 px로 계산되는 길이를 쓴다. 백분율은 오류로 보고한다.

[조건 2,232개](evidence/root-html-inline-boxes/README.md)에서 요소가 줄마다 차지하는 상자와 글자의 자리를 Chrome과 비교했다.

### 글이 없는 인라인 요소

글을 넣지 않은 `span`에도 배경과 여백, 테두리가 있다. 색인의 색 표시나 막대, 구분선을 글 사이에 그릴 수 있다.

```html
<p>
  <span style="margin-right:6px; padding:0 6px; background-color:#2f855a"></span>도착
  서울<span style="margin:0 8px; padding:0 12px; border-top:4px solid #244878; line-height:4px"></span>대전
</p>
```

- 상자의 너비는 좌우의 `padding`과 테두리를 더한 것이고, 높이는 글이 있을 때처럼 요소의 글꼴로 정한다. 줄의 높이에는 요소의 `line-height`와 `vertical-align`을 쓴다.
- 좌우에 여백이나 테두리가 있어야 줄이 생긴다. 문단에 여백이 없는 요소만 있으면 문단의 높이는 0이다.
- 공백 뒤에 있으면 줄을 넘어도 그 줄에 남는다. 낱말의 바로 뒤에 붙어 있으면 그 낱말과 함께 다음 줄로 간다.
- 공백만 넣은 요소도 그 공백이 앞의 공백과 합쳐지거나 줄의 처음에서 사라지면 글이 없는 요소가 된다. `display:none`이거나 `position:absolute`인 자식만 있는 요소도 같다.

[문단 1,239개](evidence/root-html-empty-inline/README.md)의 자리와, 겹친 카드 203가지의 픽셀과 입력을 Chrome과 비교했다.

### 줄바꿈 요소

`br`을 쓴 자리에서 줄을 바꾼다. 두 번 쓰면 빈 줄이 생긴다.

```html
<address>강원특별자치도 춘천시<br>스포츠타운길 399</address>
```

- `br`은 상자를 만들지 않고 부모의 글꼴과 줄 높이를 쓴다. `br`에 지정한 여백과 배경, 글자 크기는 무시한다. `display:none`이면 줄을 바꾸지 않고, 다른 `display`는 결과를 바꾸지 않는다.
- 문단의 마지막 `br`은 줄을 더하지 않는다. `<p><br></p>`는 빈 줄 하나의 높이를 차지한다.
- `br` 앞뒤의 공백은 사라진다. `white-space`가 `pre`, `pre-wrap`, `break-spaces`이면 남는다. `nowrap`에서도 줄을 바꾼다.
- 여백이나 배경이 있는 요소 안에서 줄을 바꾸면 줄마다 상자를 그린다. 끝에 `br`이 있는 요소의 상자는 `br`이 있는 줄에서 끝난다.
- Flex와 Grid 컨테이너에 직접 쓰면 앞뒤의 글자와 [한 항목](#컨테이너에-직접-쓴-글자)이 된다.
- `clear` 속성은 적용하지 않는다.

[조건 1,492개](evidence/root-html-line-break/README.md)에서 상자와 글자의 자리를 Chrome과 비교했다.

### 글자에 긋는 선

`text-decoration`으로 밑줄과 윗줄, 취소선을 긋는다. `u`와 `ins`에는 밑줄이, `s`와 `strike`, `del`에는 취소선이 있다.

```html
<p>
  사과 한 봉지 <s style="text-decoration-color:#c9507a">12,000원</s> <ins>9,000원</ins>
</p>
<h2 style="text-decoration:overline underline double #244878">가을 장터</h2>
```

- 두께는 글자 크기의 10분의 1이다. `3px`이나 `12%`, `from-font`로 바꿀 수 있고 1픽셀보다 얇아지지 않는다. 두께와 자리는 기기의 픽셀에 맞춘다.
- 밑줄과 윗줄은 `g`나 `y`처럼 선과 겹치는 글자를 피해서 끊긴다. 한글과 한자에서는 끊기지 않는다. `text-decoration-skip-ink:none`을 쓴 글에서는 획 위로 이어 긋는다. `all`은 받지 않는다. 취소선은 모든 글자 위에 긋는다.
- 색을 지정하지 않으면 선을 그은 요소의 글자색을 쓴다. 안쪽 요소의 글자색이 달라도 바깥 요소의 선은 색이 바뀌지 않는다. 투명한 색을 쓸 수 있다.
- 바깥 요소의 선은 안쪽 요소의 글자에도 이어진다. 안쪽에 `text-decoration:none`을 써도 지워지지 않는다. 블록과 Flex, Grid에 지정하면 안의 문단에도 긋는다.
- 배경, 밑줄과 윗줄, 글자, 취소선의 순서로 그린다. 요소의 좌우 여백에는 선이 없다.
- `solid`와 `double`을 받는다. `dotted`, `dashed`, `wavy`는 `unsupported_root_html_default_render_style`로, `text-underline-offset`의 길이는 `unsupported_computed_value`로 보고한다.

[조건 1,445개](evidence/root-html-text-decoration/README.md)에서 선이 덮는 픽셀을 Chrome의 화면과 비교했다. 자리를 구하는 방법은 [0070](0070-c15-1-inline-text-layout.md#글자에-긋는-선)에 있다.

### 텍스트와 버튼의 내재 너비

기본 HTML에서 블록이나 Flex의 자식이 직접 텍스트를 가진 블록이면 글꼴을 사용해 너비를 계산한다. 버튼은 작성자가 블록 표시와 글꼴, 간격, 테두리를 지정한 경우를 비교했다.

```html
<div style="display:flex; width:304px; gap:12px">
  <button style="display:block; width:min-content; font-size:16px; line-height:24px; padding:4px 8px; border:2px solid #244878">HHH HH HH</button>
</div>
```

- `min-content`는 줄바꿈 기회를 사용한 최소 너비, `max-content`는 선택적 줄바꿈 없이 조판한 너비다. `fit-content`는 두 값 사이에서 가용 너비를 사용한다. 글꼴과 글자 크기, 줄바꿈 규칙, 안쪽 여백, 테두리, 크기 제한을 적용한다.
- 일반 블록 안에서 직접 텍스트가 있는 블록 버튼의 `width:auto`는 내용에 맞춘다. 일반 블록 요소는 가용 폭을 채운다. Flex에서는 주축 크기가 확정되면 해당 크기에 맞춰 줄을 나눈다. 세로 Flex의 `align-items:stretch`로 내재 너비를 덮어쓰지 않는다.
- [고정 글꼴 예제](evidence/text-intrinsic-width/README.md)에서 첫 버튼에 `width:max-content`를 설정하면 너비가 68px에서 164px로 커지고 줄 수가 세 줄에서 한 줄로 줄어든다. 줄 높이가 24px이므로 뒤의 행은 48px 올라간다. 모바일은 각 운영체제의 글꼴로 측정한다.
- 블록 자식이 있으면 [블록과 이미지를 담은 상자의 내재 크기](#블록과-이미지를-담은-상자의-내재-크기)를 따른다. `fit-content(길이)`와 기본 폼 컨트롤의 외형·입력 동작은 이 항목에서 다루지 않는다. [레이아웃 계산](0009-layout-engine.md#기본-html-텍스트의-내재-너비)에서 범위를 확인할 수 있다.

### 인라인 문단의 내재 너비

블록 또는 Flex 안에 있는 블록과 버튼의 내용이 한 문단이면 인라인 요소의 양쪽 텍스트를 이어서 측정한다. 줄바꿈 위치는 문단의 공백 처리와 줄 나눔 규칙을 따른다. 같은 단어 안에 태그가 있어도 그 경계에서 단어를 나누지 않는다. 숨긴 자식은 너비에 포함하지 않는다.

```html
<button style="display:block; width:max-content; font-size:16px">H<span style="font-size:12px; color:#a21848">HH</span> HH</button>
```

- 글자 크기가 바뀌면 새로 조판한 결과로 버튼의 너비와 형제의 위치, 터치 영역을 갱신한다. [비교 예제](evidence/inline-intrinsic-width/README.md)에서는 두 글자를 20px로 키우면 고정 글꼴에서 버튼이 108px에서 124px로 넓어진다. 시스템 글꼴에서는 이동 거리가 다르다.
- 글꼴과 크기가 같은 구간을 함께 조판해도 각 글리프의 원문에 해당하는 색을 사용한다. 하나의 글리프에 서로 다른 색이 필요하면 그리기 오류를 반환한다.
- 쓸 수 있는 인라인 요소와 중첩 범위는 [요소의 기본 스타일](#요소의-기본-스타일)을 따른다. 빈 상자와 블록 자식이 섞인 내용의 너비는 [자식까지 포함한 계산](#블록과-이미지를-담은-상자의-내재-크기)으로 구한다.

### 문단과 버튼의 내재 높이

일반 블록 또는 Flex 안에서 한 문단을 담는 블록에 `height:min-content`, `height:max-content`, `height:fit-content`를 지정할 수 있다. 직접 텍스트와 [인라인 문단](#인라인-문단의-내재-너비)을 지원한다. 버튼은 블록 표시와 크기, 글꼴, 간격, 테두리를 명시한 예제로 확인했다.

```html
<div style="display:flex; align-items:stretch; height:72px">
  <button style="display:block; box-sizing:border-box; width:max-content; height:fit-content; font-size:16px; line-height:24px; padding:4px 8px; border:2px solid #244878">저장</button>
</div>
```

- 버튼의 내용이 한 줄이면 위 예제의 높이는 36px다. 가로 Flex에서 높이 키워드를 둔 버튼은 늘림 정렬로 72px를 채우지 않는다. 같은 한 줄의 일반 블록에 `height:auto`를 두면 72px까지 늘어난다.
- 너비를 바꾸면 줄을 다시 나누고 다음 행의 위치와 터치 영역에 반영한다. 한 줄에 서로 다른 글자 크기가 있으면 실제 줄 상자 높이를 사용한다. 글꼴과 줄바꿈은 플랫폼에 따라 다를 수 있다. [Chrome과 모바일 비교](evidence/text-intrinsic-height/README.md)에서 실제 크기를 확인할 수 있다.
- [높이와 크기 제한](0009-layout-engine.md#기본-html-텍스트의-내재-높이)은 상자와 문단을 구분한다. 높이 상한을 낮춰도 줄 수가 줄어들지는 않는다. 항목의 수축과 늘림은 Flex 설정을 따른다.
- `height:fit-content(길이)`는 허용하지 않는다. 지원하지 않는 내재 크기 조합은 레이아웃 오류로 보고한다.

### 블록과 이미지를 담은 상자의 내재 크기

일반 블록 또는 Flex 안의 블록과 버튼에 `min-content`, `max-content`, `fit-content`를 지정하면 안쪽 블록, Flex, 이미지와 앞뒤 텍스트를 함께 측정한다. 블록 안에 블록이 여러 단계 들어 있어도 같은 방법으로 계산한다.

```html
<div style="display:flex; align-items:flex-start; gap:12px">
  <div style="width:min-content; padding:4px 8px; border:2px solid #244878">
    <img src="data:image/png;base64,..." alt="" style="display:block; width:72px; max-width:100%">
    <div>Order list</div>
  </div>
  <div style="width:18px; height:18px; background:#ffad52"></div>
</div>
```

- `max-content`는 줄을 바꾸지 않았을 때 가장 넓은 자식을, `min-content`는 단어 단위로 줄을 나눴을 때 가장 넓은 자식을 따른다. `fit-content`는 부모에 남은 폭을 채우되 이 두 값의 범위를 벗어나지 않는다.
- 자식의 `width:50%`는 바깥 상자의 너비를 구하는 동안 자동 너비로 다루고, 너비가 정해지면 그 절반을 사용한다. `max-width:100%`인 이미지는 `min-content`를 넓히지 않는다. 위 예제의 이미지는 `Order`의 너비에 맞춰 줄어든다.
- 상자의 너비를 바꾸면 안쪽 줄 수와 이미지 크기, 옆 형제와 다음 행의 위치, 터치 영역을 함께 갱신한다. 숨긴 자식은 크기에 포함하지 않는다. 내용이 없으면 안쪽 여백과 테두리의 크기만 남는다.
- 안쪽 Flex의 이미지는 [Flex 컨테이너의 크기](#flex-컨테이너의-크기와-줄)를, 안쪽 Grid의 이미지는 [Grid 배치](#기본-html의-grid-배치)를 따른다. `canvas`와 폼 입력 요소가 든 상자는 지원하지 않는다. [Chrome과 모바일 비교](evidence/block-intrinsic-size/README.md)와 [계산 순서](0009-layout-engine.md#기본-html-블록의-내재-크기)에서 자세한 범위를 확인할 수 있다.

### 버튼 내용의 세로 가운데 정렬

블록으로 배치한 버튼이 안쪽 내용보다 높으면 남은 높이를 위아래로 똑같이 나눈다. 높이나 최소 높이를 지정한 버튼과 Flex에서 늘어난 버튼에 모두 적용한다. `display:inline-block`인 버튼도 Flex 항목이면 블록으로 배치되므로 같은 규칙을 따른다.

```html
<div style="display:flex; align-items:baseline; gap:12px">
  <button style="display:block; height:60px; padding:4px 8px; border:2px solid #244878">저장</button>
  <div>변경한 내용이 있습니다</div>
</div>
```

- 가운데는 안쪽 여백과 테두리를 뺀 콘텐츠 상자에서 구한다. 글자, 안쪽 블록과 이미지는 서로의 간격을 유지한 채 한 묶음으로 움직인다. 위 예제의 옆 글자는 가운데로 옮긴 버튼 글자의 기준선에 맞춰진다.
- 내용이 버튼보다 높으면 위에서 시작해 아래로 넘친다. 버튼의 크기와 터치 영역은 내용의 위치에 따라 바뀌지 않는다.
- 일반 블록과 `display:flex` 버튼의 내용은 위에서 시작한다. 버튼에 `align-content`를 직접 지정하면 지원하지 않는 값으로 보고한다. [Chrome과 모바일 비교](evidence/button-content-alignment/README.md)와 [계산 방법](0009-layout-engine.md#버튼-내용의-정렬)을 참고한다.

### 낮은 상자와 숨기는 내용

상자가 내용보다 작으면 `overflow`의 값에 따라 넘친 내용을 그대로 보이거나 자른다. 기본 HTML 화면은 `visible`과 `hidden`, [스크롤하는 `auto`와 `scroll`](#문서-안의-스크롤-상자)을 지원한다.

```html
<div style="display:flex; flex-direction:column; width:120px; height:48px">
  <div style="overflow:hidden; padding:4px 8px; border:2px solid #244878; line-height:24px">첫 줄</div>
  <div style="flex:none; height:24px; background:#ffad52"></div>
</div>
```

- 위 예제의 첫 상자는 `hidden`이라 36px에서 24px로 줄어들고 글자의 아래쪽이 잘린다. `visible`이면 36px을 유지하고 둘째 상자가 부모 밖으로 밀려난다.
- `visible`인 상자를 줄보다 낮게 만들면 상자의 크기는 유지하고 글자를 밖으로 넘치게 그린다. 넘친 글자도 [그리는 순서](#그리는-순서와-입력)에 따라 입력을 받는다.
- `hidden`인 Flex 항목은 최소 내용 크기보다 작아질 수 있다. baseline 정렬에서 글자의 기준선이 상자 밖에 있으면 상자의 가장자리를 기준선으로 쓴다.
- `hidden`은 글자, 안쪽 블록과 이미지를 테두리 안쪽에서 자르고 잘린 곳에서는 입력을 받지 않는다. 여러 겹이면 모든 범위가 겹치는 부분만 보인다. 상자 자신의 배경과 테두리는 그대로 보인다.
- `html`의 `overflow`는 화면에 적용한다. `html`이 `visible`이면 `body`의 값도 화면에 적용하므로 `body`는 내용을 자르지 않는다. 둘 다 `hidden`이면 `body`가 직접 자른다.
- Grid 컨테이너와 항목의 `hidden`도 같은 방법으로 자른다. `clip`은 [별도 규칙](#스크롤하지-않고-자르기)을 따른다. [Chrome과 모바일 비교](evidence/overflow-box-size/README.md)와 [계산 방법](0009-layout-engine.md#넘친-내용과-크기)을 참고한다.

### 화면보다 긴 문서

HTML이 화면보다 길면 손가락으로 끌거나 던져서 아래쪽을 본다. 따로 켜는 설정은 없다. 아래 예제에서 머리글은 화면에 붙어 있고 소식만 움직인다.

```html
<header style="position:fixed; left:0; right:0; top:0; height:56px; background:#244878"></header>
<article style="margin-top:72px; height:600px">첫 소식</article>
<article style="height:600px">둘째 소식</article>
```

- 끝은 넘친 글과 상자, 마지막 블록의 아래 여백, `body`의 안쪽 여백까지 센 자리다. 그림자와 아우트라인, 잘린 내용, `fixed`인 상자, 화면의 왼쪽과 위로 나간 부분은 세지 않는다.
- `html`이나 `body`의 값이 화면에 적용될 때 `overflow:hidden`이면 손가락으로 움직일 수 없다. `overflow-x:hidden`만 쓰면 세로로는 움직인다.
- 스크롤은 기기의 픽셀 단위로 멈춘다. 다시 배치하지 않으므로 글자와 상자의 모양은 어느 자리에서도 같다.
- 누른 자리는 스크롤한 만큼 옮겨서 찾는다. 화면에 붙은 상자는 그대로 입력을 받는다.
- 문서를 바꾸거나 화면의 테마가 바뀌어도 보던 자리에 머문다. 문서가 짧아져 그 자리가 없어지면 새 끝에서 멈춘다.
- 한 방향으로 뚜렷하게 끌면 손을 뗄 때까지 그 축으로만 움직인다.
- Android는 휠로도 움직인다. Android의 스크롤 막대, `scroll` 이벤트와 `scrollTo()`는 아직 없다.

[스크롤 범위 305가지, 스크롤한 화면 60가지의 픽셀과 입력](evidence/root-html-page-scroll/README.md)을 Chrome과 비교했다.

### 스크롤하지 않고 자르기

```css
.preview { width: 96px; height: 64px; overflow: clip; }
.strip { overflow-x: clip; overflow-y: visible; }
```

- 일반 문서에서 clip은 패딩의 바깥을 잘라 그림과 입력을 제한한다. 상자 자신의 테두리는 유지한다. 예제의 strip은 가로로만 자르므로 아래로 넘친 내용은 바깥 스크롤 범위에 들어간다.
- clip과 visible만 쓰는 상자는 스크롤 창을 만들지 않는다. 안쪽 sticky 요소가 붙을 기준이나 바깥 스크롤을 막는 경계가 되지 않는다. Flex 항목의 자동 최소 크기는 내용에 따라 달라질 수 있다. 뷰포트에 전파된 clip은 해당 축의 손가락 스크롤을 막는다.
- overflow, overflow-x, overflow-y에 clip을 지정한 선언은 @supports에서 참이다. [기본 경계 대조](evidence/c13-document-clip-2026-12-29/README.md)는 기본 overflow-clip-margin에 한한다. 별도 여백·시각 상자 지정, 복합 변환, 둥근 테두리를 한 축에서 자르는 경우의 전체 일치와 스크립트 스크롤은 보장하지 않는다.

### 문서 안의 스크롤 상자

크기를 정한 상자에 `overflow:auto`나 `scroll`을 쓰면 넘친 내용을 그 상자 안에서 끌고 던져서 본다. 한 축에만 쓸 수도 있다.

```html
<nav style="display:flex; gap:8px; overflow-x:auto">
  <span style="flex:none; padding:8px 16px">전체</span>
  <span style="flex:none; padding:8px 16px">커피</span>
</nav>
<ul style="height:312px; overflow-y:auto; border-radius:14px">
  <li>아메리카노</li>
</ul>
```

- 내용이 상자보다 작으면 움직이지 않는다. 안쪽 여백은 끝까지 스크롤했을 때 내용의 뒤에도 남는다.
- 손가락을 처음 움직인 방향으로 더 움직일 수 있는, 가장 안쪽의 상자가 움직인다. 위의 메뉴를 위아래로 끌면 문서가 움직인다. 목록이 끝에 닿아도 손을 뗄 때까지는 목록에 머물고, 새로 끌면 바깥이 움직인다.
- `overscroll-behavior:contain`이나 `none`을 쓰면 끝에서 새로 끌어도 바깥을 움직이지 않는다. 손가락으로 움직일 수 없는 `overflow:hidden`에서도 바깥을 막는다.
- 둥근 모서리는 제자리에서 내용을 자른다. 상자 밖을 기준으로 놓은 `absolute`와 `fixed` 상자는 함께 움직이지 않고 잘리지도 않는다.
- `direction:rtl`이나 `row-reverse`, `column-reverse`이면 처음에 오른쪽이나 아래 끝을 보이고 반대쪽으로 움직인다.
- 문서를 바꿔도 상자마다 보던 자리에 머문다. 내용이 짧아지면 새 끝에서 멈춘다.
- 스크롤 막대는 그리지 않는다. 그래서 막대를 숨기는 `scrollbar-width:none`과 `::-webkit-scrollbar { display:none }`은 받고, 막대의 폭이나 색을 바꾸는 값은 보고한다. `scroll-behavior:smooth`와 `touch-action:manipulation`도 지금은 결과가 같아서 받는다.
- `scroll-snap-type`, `scrollTop`과 `scrollTo()`는 아직 없다.

[상자 564개의 범위, 스크롤한 화면 98가지의 픽셀과 입력](evidence/root-html-scroll-boxes/README.md)을 Chrome과 비교했다.

### 스크롤해도 붙어 있는 상자

`position:sticky`는 흐름에 놓인 상자가 화면이나 스크롤 상자의 가장자리에 닿으면 거기에 붙인다. 부모의 끝이 오면 함께 밀려난다. 날짜별로 나눈 목록에서 지금 보는 날짜를 위에 남길 때 쓴다.

```html
<section>
  <h2 style="position:sticky; top:56px">12월 26일 토요일</h2>
  <article>아메리카노</article>
  <article>카페 라테</article>
</section>
<section>
  <h2 style="position:sticky; top:56px">12월 25일 금요일</h2>
  <article>콜드 브루</article>
</section>
<footer style="position:sticky; bottom:0">이번 달 합계</footer>
```

- 원래 자리를 그대로 차지하므로 붙어도 다른 상자가 움직이지 않는다. `top`, `right`, `bottom`, `left`를 모두 `auto`로 두면 붙지 않는다.
- 가장 가까운 스크롤 상자에 붙고, 없으면 화면에 붙는다. `overflow:hidden`인 조상도 스크롤 상자로 보므로, 그 안의 상자는 문서를 스크롤해도 붙지 않는다.
- 거리는 스크롤 상자의 안쪽 여백 안에서 잰다. 백분율은 그 안쪽의 크기로 계산하고 `calc()`도 받는다.
- 부모의 내용 상자를 벗어나지 않는다. 스크롤 상자에 바로 담으면 내용의 끝까지 붙어 있어서, 뒤에 오는 상자가 앞의 상자를 덮는다. Grid의 항목은 칸이 아니라 Grid 전체를 따라간다.
- 마주 보는 두 쪽을 모두 정했는데 자리가 모자라면 위와 왼쪽을 지킨다.
- 안에 놓은 `absolute`의 기준 상자가 되고, `z-index`가 없어도 자손의 층을 자기 안에 가둔다.
- 인라인 요소에는 아직 쓸 수 없다. 어느 요소인지 밝혀 거부한다. `inline-block`은 된다.

[스크롤한 문서 193가지의 픽셀과 입력](evidence/root-html-sticky/README.md)을 Chrome과 비교했다.

### 요소의 앞뒤에 상자 덧붙이기

`::before`와 `::after`는 요소의 내용 앞과 뒤에 상자를 하나씩 덧붙인다. 문서를 바꾸지 않고 머리표나 꼬리표를 그릴 때 쓴다.

```html
<style>
  .done::after { content:"끝남"; margin-left:8px; padding:2px 6px; color:#ffffff; background:#2f855a; border-radius:4px; }
  .price::before { content:attr(data-label) " "; }
</style>
<p class="done">주문 확인</p>
<p class="price" data-label="합계">12,000원</p>
```

- `content`에는 따옴표로 묶은 글과 `attr()`를 쓴다. 여러 개를 이어 쓸 수 있다. 빈 글이면 장식만 그린다.
- 덧붙인 상자는 요소의 첫 자식 앞이나 마지막 자식 뒤에 놓은 `span`처럼 배치한다. `display`와 `position`, 크기, 배경, 테두리를 요소와 똑같이 쓴다. Flex와 Grid에서는 항목이 된다.
- 상자를 누르면 그 상자를 가진 요소가 입력을 받는다. JavaScript로 읽는 문서에는 상자가 나타나지 않는다.
- 받지 않는 값이면 상자를 가진 요소의 번호와 `::before position: sticky`처럼 가상 요소의 이름을 붙인 이유를 알려 준다. `counter()`, 따옴표, 그림은 아직 받지 않는다.
- 이미지와 `br`에는 상자를 덧붙이지 않는다.
- `clear`는 받는다. `float`를 받지 않으므로 화면을 바꾸지 않는다. `display:table`은 글도 꾸밈도 없는 덧붙인 상자에만 쓸 수 있고, 자식의 위아래 여백을 가두는 데만 쓰인다.

[카드 462가지](evidence/root-html-generated-content/README.md)의 픽셀과 입력을 Chrome과 비교했다.

### 숨긴 요소

`visibility:hidden`은 자리를 그대로 두고 요소를 숨긴다. 자손은 `visible`로 다시 보일 수 있다. 자리까지 없애려면 `display:none`이나 `hidden` 속성을 쓴다.

```html
<section style="visibility:hidden; padding:12px; border:3px solid #244878">
  <p>숨긴 첫 줄</p>
  <p style="visibility:visible">다시 보이는 둘째 줄</p>
</section>
<p>빈칸을 채우세요: <mark style="visibility:hidden">왼쪽</mark> 길로 갑니다.</p>
```

- 배경과 테두리, 그림자, 글자, 글자에 긋는 선, 목록의 표시를 그리지 않는다. 숨긴 상자의 `overflow:hidden`은 다시 보이는 자손도 자른다.
- 숨긴 요소는 입력을 받지 않고 뒤에 있는 요소가 받는다. `collapse`는 `hidden`과 같다.

[문서 26가지의 픽셀과 점 19,656개](evidence/root-html-visibility/README.md)를 Chrome과 비교했다.

### 그리는 순서와 입력

상자가 겹치면 [CSS 2 부록 E](https://www.w3.org/TR/CSS2/zindex.html#painting-order)의 순서로 그린다. 아래 예제에서 첫 상자를 넘친 글자는 둘째 상자의 주황색 배경 위에 보인다.

```html
<div id="note" style="height:14px; line-height:20px; background:#a7d6ff">넘친 글자</div>
<div id="next" style="height:30px; background:#ffad52"></div>
```

- 블록의 배경과 테두리를 문서 순서로 모두 그린 다음 글자와 이미지를 그린다. 이미지의 배경과 테두리는 블록 단계에서 그린다.
- Flex와 Grid 항목은 글자와 같은 단계에서 하나씩 그린다. 항목 안의 배경과 글자를 모두 그린 뒤 다음 항목으로 넘어간다. 그래서 바깥 상자를 `block`에서 `flex`로 바꾸면 넘친 자식이 다음 블록의 위로 올라온다.
- Flex와 Grid의 항목은 `order` 순서로 그린다. `row-reverse`와 `column-reverse`에서는 뒤집고, `wrap-reverse`는 줄의 순서만 뒤집는다. `order`가 같은 Grid 항목은 문서 순서로 그린다.
- 입력은 위에 보이는 쪽이 받는다. 위 예제에서 둘째 상자 위로 넘친 글자를 누르면 `note`가 받는다. 글자의 입력 영역은 글자 너비와 글꼴의 높이로 만든 사각형이라 획 사이의 빈 곳도 포함한다. 줄은 보이는 글의 너비와 줄 높이만큼 입력을 받는다. 글자가 없는 자리는 상자의 둥근 모서리 안에서만 받는다. 이미지는 테두리까지 그림과 같은 순서로 입력을 받는다.
- 눌린 자리에서 가장 안쪽 요소를 찾는다. 글을 감싼 인라인 요소도 대상이다. 여백과 테두리가 이웃한 글과 겹치면 나중에 그린 쪽이 받는다.
- 글자와 블록을 한 상자에 섞으면 글자를 이름 없는 블록으로 감싼다. 이 블록은 아무것도 그리지 않지만, 줄이 끝난 오른쪽을 눌러도 부모 요소가 입력을 받는다.
- `float`는 이 화면에서 지원하지 않는다. `opacity`는 [반투명한 묶음](#반투명한-묶음)을 따른다. `position`과 `z-index`는 [옮긴 상자와 겹치는 순서](#옮긴-상자와-겹치는-순서)를 따른다. [Chrome과 모바일 비교](evidence/paint-phases/README.md)에서 겹친 상자 32가지의 화면과 남은 차이를 확인할 수 있다.

### 기본 HTML의 Flex 배치

일반 블록 안의 `display:flex`는 기존 문서에서 계산한 속성을 Taffy로 전달한다. 예를 들어 다음 두 자식의 너비는 각각 100px와 120px이 된다. 문단의 소유자는 두 번째 항목이다.

```html
<div style="display:flex;width:228px;gap:8px">
  <div style="flex:0 0 100px"></div>
  <div style="flex:1 1 0px"><span>Flex</span></div>
</div>
```

- 가로·세로 중첩, 가로 역방향, 줄바꿈, `gap`, `flex`의 확대·축소·기준 크기, `align-items`, `align-self`, `align-content`, `justify-content`의 제한된 조합을 배치한다. 컨테이너의 단색 실선과 패딩을 반영한다. `order`는 항목의 배치·그리기 순서에 적용하며 원본 DOM 순서를 유지한다.
- 컨테이너에 직접 쓴 글자와 보이는 요소를 순서대로 배치한다. `white-space:pre`와 `pre-line`이면 글자 안의 줄바꿈을 지킨다. 세로 쓰기는 이 경로에서 지원하지 않는다.
- [화면과 배치 기준](evidence/root-html-flex/README.md)은 정해진 항목의 좌표, 색, 그리기 순서와 지점별 대상을 확인한다. 정렬 값 전체와 양방향 텍스트 배치는 이 범위에 포함하지 않는다.

[개발 문서 앱](../../packages/cli/examples/flex/App.jsx)은 중첩한 열·행·줄의 역방향과 최소 너비로 제한된 축소를 사용한다. 상태 변경이나 CSS 교체로 배치가 바뀌면 문서 순서를 유지하면서 새 위치와 크기를 제출한다. 전환이 오류로 끝나거나 이전 장면이 남으면 비교에 실패한다. [U03의 여섯 앱](evidence/u03-document-flex-2026-12-28/README.md)에서 1대 2 성장의 분수 배분이 Chrome과 0.005209 CSS px 미만 차이를 보였다.

### Flex 컨테이너의 크기와 줄

Flex 컨테이너의 크기는 지정한 값, 최소·최대 크기와 안쪽 항목으로 정한다. 다음 상자를 가로 Flex의 항목으로 두면 세 자식이 높이 72px 안에 다 들어가지 않아 두 줄로 나뉘고, 상자는 120 × 66px이 된다. `max-height`를 100px로 늘리면 한 줄로 모여 76 × 96px이 된다.

```html
<div style="display:flex; align-items:flex-start">
  <div style="display:flex; flex-flow:column wrap; gap:4px; box-sizing:border-box; max-height:72px; padding:4px 8px; border:2px solid #244878">
    <div style="width:40px; height:26px"></div>
    <div style="width:30px; height:24px"></div>
    <div style="width:56px; height:26px"></div>
  </div>
</div>
```

- 지정한 크기가 안쪽 여백과 테두리의 합보다 작으면 그 합까지 커진다. 위 상자에 `width:4px`를 주면 20px이 된다.
- 컨테이너의 너비에 `min-content`, `max-content`, `fit-content`를 쓸 수 있다. 줄을 나누는 가로 Flex의 `min-content`는 가장 넓은 항목을, 한 줄인 가로 Flex는 모든 항목의 너비 합을 따른다. 세로 Flex는 가장 넓은 항목을 따르고, 여러 줄로 나뉘면 `max-content`에 줄마다의 너비와 간격을 더한다.
- 세로 Flex는 자신의 높이나 최대 높이가 정해졌을 때 그 안에서 줄을 나눈다. 부모의 높이가 부족해도 줄을 나누지 않는다. 나눈 뒤에는 늘어나지 않는 자동 너비 항목을 줄의 너비에 맞춘다.
- 세로 Flex의 높이를 내용으로 정하면 `flex:1; height:90px`인 항목은 90px이 아니라 내용만큼 낮아진다. 이때 항목의 백분율 높이는 자동 높이로 계산한다.
- `flex` 비율의 합이 1보다 작으면 남은 공간에 그 합을 곱한 만큼만 나눈다. 남은 공간이 200px이고 비율이 .25와 .5이면 각각 50px과 100px을 받고 50px이 남는다.
- 항목이 넘치면 `space-between`과 `stretch`는 Flex가 시작하는 쪽에 붙는다. `row-reverse`에서는 왼쪽으로 넘친다. `space-around`와 `space-evenly`는 왼쪽이나 위쪽 끝에서 시작한다. `last baseline`은 줄의 아래쪽에 맞추므로 위로 넘친다.
- 세로 Flex의 `baseline`은 항목의 왼쪽 변을 한 줄로 맞춘다. 왼쪽 여백이 가장 큰 항목이 기준이다.
- 안쪽 Flex의 항목인 이미지는 `flex`로 늘거나 줄고, 백분율 너비와 제한은 컨테이너의 너비가 정해진 뒤 계산한다. 알 수 없는 백분율 높이는 자동 높이다.
- `flex-basis`와 최소·최대 크기에 쓴 크기 키워드는 지원하지 않는 값으로 보고한다. [Chrome과 모바일 비교](evidence/flex-container-size/README.md)와 [계산 방법](0009-layout-engine.md#flex-컨테이너의-크기와-줄)을 참고한다.

### 자동 여백과 백분율 여백

블록과 이미지를 부모의 가운데에 놓으려면 너비를 정하고 좌우 여백을 `auto`로 둔다. 다음 카드는 304px 행의 왼쪽에서 92px 떨어진 곳에 있다. `margin:0 0 0 auto`로 바꾸면 오른쪽 끝으로 간다.

```html
<div style="width:304px">
  <div style="width:120px; margin:0 auto">가운데</div>
</div>
```

- 블록 안에서는 남은 너비를 `auto`인 쪽에 나눠 준다. 양쪽이 모두 `auto`이면 절반씩 갖는다. 상자가 부모보다 넓으면 자동 여백은 0이고 오른쪽으로 넘친다. 위아래의 `auto`는 0이다.
- Flex 항목에서는 위아래의 `auto`도 남은 공간을 갖는다.
- 여백과 안쪽 여백의 백분율은 네 방향 모두 부모의 내용 너비로 계산한다. `calc(5% + 4px)`처럼 길이와 섞어 쓸 수 있다. 이미지의 안쪽 여백에도 같은 규칙을 쓴다.
- 내용으로 너비를 정하는 부모를 잴 때는 백분율을 0으로 계산하고 길이만 더한다. 너비를 정한 뒤에는 그 너비로 여백을 다시 계산하므로 자식이 부모 밖으로 넘칠 수 있다.
- 비어 있는 블록의 위아래 여백은 하나로 겹친다. 부모의 첫 자식이면 그 여백은 부모 위로 나가고 부모의 높이에는 들어가지 않는다.
- `html`의 여백은 px 길이도 지원하지 않는다. Grid 항목의 여백은 배치된 칸 안에서 같은 규칙을 따른다. [Chrome과 모바일 비교](evidence/block-auto-margin/README.md)와 [계산 방법](0009-layout-engine.md#자동-여백과-백분율-여백)을 참고한다.

### 기본 HTML의 Grid 배치

[문서 앱 예제](../../packages/cli/examples/grid/App.jsx)는 Flex 영역의 남은 공간을 Grid에 할당하고 안쪽 두 칸을 또 다른 Flex로 묶는다. `node packages/cli/src/main.mjs dev --project packages/cli/examples/grid --platform web`으로 실행한 뒤 두 칸으로 버튼을 누른다. `grid-column: 2 / span 2`로 바뀌면서 문단이 한 줄이 되고 자동 항목은 둘째 행으로 이동한다. 웹은 브라우저의 Grid를 쓰고 모바일은 Taffy로 배치한다. [두 번들러와 세 플랫폼의 좌표·색·글줄 수](evidence/x09-document-grid-2026-12-28/README.md)를 비교했다.

사진 목록처럼 화면 너비에 맞춰 열 수를 바꾸려면 `auto-fill`을 쓴다. 너비가 304px인 다음 목록은 너비가 70px인 열 넷을 만든다. 첫 사진은 두 칸을 차지한다.

```html
<div style="display:grid; width:304px; gap:8px;
            grid-template-columns:repeat(auto-fill, minmax(64px, 1fr))">
  <div style="grid-column:span 2; height:40px"></div>
  <div></div>
  <div></div>
  <div></div>
</div>
```

- 열과 행에는 길이, 백분율, 계산식, `fr`, `auto`, `min-content`, `max-content`, `minmax()`, `fit-content()`와 `repeat()`를 섞어 쓸 수 있다. `auto-fill`과 `auto-fit`의 반복 횟수는 너비나 높이가 바뀌면 다시 정한다.
- 항목은 줄 번호, 음수 줄 번호, 줄 이름, 영역 이름과 `span`으로 놓는다. 나머지는 `grid-auto-flow`가 정한 방향으로 빈칸을 채운다. `dense`는 앞의 빈칸부터 채운다. 목록 밖에 놓인 항목이 있으면 `grid-auto-rows`와 `grid-auto-columns`로 줄을 더 만든다.
- 줄 사이의 공간은 `justify-content`와 `align-content`로, 칸 안의 자리는 `justify-items`, `align-items`, `justify-self`, `align-self`로 정한다. `auto` 여백은 칸에 남은 공간을 먼저 차지한다. 같은 행의 `baseline` 항목은 글자의 기준선을 맞춘다.
- 항목에는 블록, Flex, 다른 Grid, 이미지와 직접 쓴 글자가 들어갈 수 있다. `order`는 배치와 그리는 순서를 함께 바꾼다.
- Grid의 너비나 높이는 정하지 않아도 된다. 높이를 모르면 백분율 행과 백분율 행 간격을 `auto`와 0으로 보고 크기를 구한 뒤, 그 높이로 다시 계산한다.
- `justify-items`와 `justify-self`의 `baseline`, 서브그리드, 절대 위치와 고정 위치 항목은 오류로 보고한다. 한 축에서 만들 수 있는 줄은 10,000개까지다. [Chrome과 모바일 비교](evidence/root-html-grid/README.md)와 [계산 순서](0009-layout-engine.md#기본-html의-grid)에서 조건별 결과를 확인할 수 있다.

### 상자의 비율

너비에 맞춰 높이가 바뀌는 상자에는 `aspect-ratio`를 지정한다. 다음 상자의 높이는 81px이다. 비율을 `4 / 3`으로 바꾸면 108px이 되고 아래의 상자가 27px 내려간다.

```html
<div style="width:144px; aspect-ratio:16 / 9"></div>
```

- 높이만 지정하면 너비를 비율로 구한다. 둘 다 지정하면 비율을 쓰지 않는다. 둘 다 없으면 블록은 부모의 너비를, 늘어나지 않는 Flex와 Grid 항목은 내용의 너비를 먼저 쓴다.
- 비율로 구한 높이보다 내용이 높으면 내용만큼 늘어난다. 비율을 그대로 지키려면 `min-height:0`이나 `overflow:hidden`을 지정한다.
- `aspect-ratio:2`는 `box-sizing`이 가리키는 상자에, `aspect-ratio:auto 2`는 내용 상자에 적용한다. 0이 들어간 비율은 비율이 없는 것과 같다.
- 최소·최대 너비와 높이는 비율을 거쳐 반대쪽 축에도 영향을 준다. 예를 들어 비율이 2 대 1인 상자에 `max-height:40px`를 지정하면, 너비를 정하지 않은 세로 Flex 항목의 너비는 80px을 넘지 않는다.
- 블록, Flex, Grid 컨테이너와 그 항목에 모두 쓸 수 있다. 이미지의 `auto`는 [원본의 비율](#이미지의-css-비율과-자연-비율)을 먼저 쓴다. [Chrome과 모바일 비교](evidence/root-html-aspect-ratio/README.md)와 [계산 방법](0009-layout-engine.md#기본-html-상자의-비율)을 참고한다.

### Flex 항목의 문단 정렬

일반 블록 항목 안에 여러 줄이 있을 때 `align-items:baseline`은 첫 줄, `align-items:last baseline`은 마지막 줄을 맞춘다. 항목마다 `align-self`로 다르게 지정할 수 있다. [문단의 기준선 계산과 오류](0053-c10-3-4-flex-baseline.md) 및 [시스템 글꼴로 렌더링한 화면](evidence/flex-text-baseline/README.md)을 참고한다. [중첩된 일반 블록의 문단](evidence/flex-block-baseline/README.md)도 실제 첫 줄과 마지막 줄을 사용한다.

일반 블록 안에 Flex가 있으면 안쪽의 첫 줄과 마지막 줄도 부모의 정렬 기준이 된다. 줄이 없는 일반 Flex는 건너뛴다. Grid는 [양 끝 셀의 기준선](0053-c10-3-4-flex-baseline.md#flex-항목-안의-grid-기준선)을 전달한다. Flex 아래 고정 행과 높이를 지정한 [비율 행](0053-c10-3-4-flex-baseline.md#flex-안의-grid-비율-행), [자동 높이](0053-c10-3-4-flex-baseline.md#flex-안의-grid-자동-높이), [자동 너비](0053-c10-3-4-flex-baseline.md#flex-안의-grid-자동-너비), [내용 기반 열](0053-c10-3-4-flex-baseline.md#flex-안의-grid-내용-기반-열), [열 상한](0053-c10-3-4-flex-baseline.md#flex-안의-grid-열-상한), [열 하한과 상한](0053-c10-3-4-flex-baseline.md#flex-안의-grid-열-하한과-상한), [행 하한과 상한](0053-c10-3-4-flex-baseline.md#flex-안의-grid-행-하한과-상한) 및 [행의 내용 크기 상한](0053-c10-3-4-flex-baseline.md#flex-안의-grid-행의-내용-크기-상한)에서 [셀의 첫 줄과 마지막 줄](0053-c10-3-4-flex-baseline.md#flex-안의-grid-셀-기준선-정렬)을 정렬한다. RTL 전파는 지원하지 않는다. [셀 정렬 화면](evidence/flex-grid-groups/README.md) [Grid 비교 화면](evidence/flex-grid-baseline/README.md) [예제와 오류](0053-c10-3-4-flex-baseline.md) · [두 플랫폼의 비교 화면](evidence/flex-nested-baseline/README.md)

### Flex 이미지와 텍스트 정렬

다음 예제의 PNG는 원본이 24 × 16px이다. CSS 너비가 72px이면 높이는 48px이다. 가로 Flex 행에서 이미지 아래 경계를 글자의 첫 기준선에 맞춘다. 여러 줄 중 마지막 줄을 기준으로 삼으려면 행에 `align-items:last baseline`을 지정한다.

```html
<div style="display:flex;gap:16px;align-items:baseline">
  <img style="width:72px" src="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAABgAAAAQCAYAAAAMJL+VAAAAKElEQVR42mP4/9/hPymYgWQ8asGoBUPAAgagRhIwA6l41IJRCwa/BQB0u10uS0C3kQAAAABJRU5ErkJggg==" alt="">
  <div style="font-size:40px;line-height:48px">H</div>
</div>
```

- Flex의 직접 자식인 `img`는 블록으로 계산된다. 글과 같은 줄에 둔 이미지는 [글 사이의 이미지와 상자](#글-사이의-이미지와-상자)를 따른다. 자식이 있는 이미지는 지원하지 않는다.
- [U05 입력과 한도](0061-u05-png-image-decode.md)를 적용한다. 레이아웃 작업 중 문서에 포함된 정적 PNG를 디코드한다. [같은 원본의 픽셀](0061-u05-png-image-decode.md#문서에-포함된-png-디코드-캐시)은 같은 세션의 CSS 작업 스레드에서 공유한다. `compute_root_html_layout_with_resources`는 문단과 이미지의 고유 크기를 `RootHtmlLayoutResources`로 함께 받아 계산한다. 문서에 속한 이미지에는 별도 로딩 완료가 없어 고유 크기 리비전의 초깃값을 사용한다. 문서 세대, 문서·렌더 트리·고유 크기 리비전 및 그리기 스타일이 현재 장면과 맞아야 한다.
- `order`와 CSS 크기를 반영한다. `object-fit`, [길이와 수식으로 위치를 정할 수 있는 `object-position`](0066-c18-3-object-fit-position.md#기본-html의-이미지-위치), [`image-rendering`의 자동 보간과 최근접 샘플링](0066-c18-3-object-fit-position.md#기본-html의-이미지-샘플링)을 지원한다. `display:none`인 하위 트리는 읽지 않는다. `visibility:hidden` 또는 크기 한 축이 0이면 배치에는 참여하고 그리기 목록에서 빠진다.
- 외부 주소, 비동기 로딩, 이미지 교체 이벤트, 대체 텍스트의 화면 표시를 제공하지 않는다. `srcset`, `sizes`, `loading` 속성은 `unsupported_root_html_image`로 거부한다. 미지원 그림 맞춤·위치·샘플링 값은 `unsupported_root_html_default_render_style` 오류다.
- [이미지 테두리와 안쪽 여백](0066-c18-3-object-fit-position.md#기본-html의-이미지-테두리와-안쪽-여백)은 계산된 고정 패딩과 블록에 허용된 테두리를 쓴다. 한 축의 콘텐츠 크기만 0이면 양의 면적을 가진 바깥 상자의 배경과 테두리, 터치 영역을 유지하고 그림을 생략한다.
- 잘못된 요청은 `invalid_root_html_image_request`, 주소·형식 불일치는 `unsupported_root_html_image_source`, 손상된 데이터는 `invalid_root_html_png`, 누적 예산 초과는 `root_html_image_snapshot_failed`다. Grid에서는 CSS로 두 축을 지정해도 양수인 원본 너비와 높이가 필요하다. 이미지 부착 시 리비전이 다르면 `root_html_image_revision_mismatch`로 거부한다. 오류가 발생하면 새 장면 전체를 게시하지 않는다.
- [Chrome과 Android·iOS 화면](evidence/flex-inline-png/README.md)에서 글자와 이미지의 정렬, 여백 및 잘림을 확인했다. [Grid 셀의 PNG와 글자](evidence/flex-grid-png/README.md)도 같은 렌더링 경로를 거친다. [비율 열](0053-c10-3-4-flex-baseline.md#flex-안의-grid-비율-열)은 글자 칸 너비가 0이어도 보이는 문단을 그린다. 기기별 시스템 글꼴의 높이가 달라 행의 절대 위치는 달라질 수 있다.

### HTML 이미지의 너비와 높이

C14.4는 기본 HTML에서 정적 PNG를 표시하는 `img` 요소에 적용한다. 두 크기를 지정해도 유효한 원본이 필요하다.

```html
<img width="72" height="30" style="display:block;height:auto"
     src="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAABgAAAAQCAYAAAAMJL+VAAAAKElEQVR42mP4/9/hPymYgWQ8asGoBUPAAgagRhIwA6l41IJRCwa/BQB0u10uS0C3kQAAAABJRU5ErkJggg==" alt="">
```

- HTML 문서의 HTML 이름공간에 있는 `img`에서 이름공간 없는 `width`와 `height`를 읽는다. 각 축을 별도로 처리한다. 속성 원문과 `style`은 그대로 두고 Stylo의 `PresHints` 단계에서 크기를 적용한다. 작성자 스타일시트와 인라인 CSS가 우선한다.
- 앞의 ASCII 공백을 건너뛴 다음 숫자로 시작하는 정수나 소수를 읽는다. 바로 뒤에 `%`가 있으면 백분율로, 나머지는 CSS px로 쓴다. 예를 들어 `48px`는 48px, `37.5%`는 37.5%, `2 %`는 2px다. 뒤에 붙은 문자열을 CSS로 평가하지 않는다. 빈 값, 부호로 시작하는 값, `.5`처럼 첫 숫자가 없는 값과 유한한 `f32`로 표현할 수 없는 값은 그 축만 무시한다.
- 두 속성이 모두 길이면 계산된 비율에 `auto 너비 / 높이`를 남긴다. 한쪽이라도 백분율이면 비율 힌트를 만들지 않는다. 예제에서 계산된 비율은 `auto 72 / 30`이고, 높이가 `auto`이므로 디코드한 원본 24 × 16px에 맞춰 72 × 48px로 배치한다. `height:auto`를 빼면 72 × 30px가 된다. 크기 0도 유효하다.
- 백분율은 CSS와 동일한 포함 블록을 기준으로 계산한다. [Grid 이미지](0053-c10-3-4-flex-baseline.md#flex-안의-grid-이미지와-글자-정렬)는 아래의 영역 계산을 따른다. 잘못된 이미지 주소나 손상된 PNG의 오류는 위와 같다.
- [비교 HTML과 실행 화면](evidence/image-dimensions/README.md)에서 속성을 바꾸거나 지우는 경우를 확인할 수 있다. `setAttribute`와 `removeAttribute`를 사용한다. [표시 크기와 자연 크기의 전용 프로퍼티](0142-layout-read.md#이미지의-자연-크기와-표시-크기)는 별도 입력에서 대조했다. 이미지 디코드 전 공간 예약, `picture`의 대체 소스 선택은 이 범위에 포함하지 않는다.

### 이미지의 CSS 비율과 자연 비율

C14.6은 기본 HTML의 정적 PNG에 적용한다. 위의 24 × 16px 원본에서 너비를 72px, 높이를 `auto`로 두고 `aspect-ratio`만 바꾸면 다음과 같다.

| CSS 값 | 이미지 상자 | 크기를 정하는 기준 |
| --- | --- | --- |
| `auto 2 / 1` | 72 × 48px | 디코드한 원본의 3 대 2 비율 |
| `2 / 1` | 72 × 36px | 지정한 2 대 1 비율 |
| `1 / 1` | 72 × 72px | 지정한 정사각형 |
| `0 / 1`, `2 / 0` | 72 × 48px | 축이 0이면 비율을 강제하지 않는다. |

- 너비와 높이를 모두 지정하면 숫자 비율로 한 축을 덮어쓰지 않는다. 숫자 비율은 `box-sizing`이 지정한 상자에, 원본 비율은 콘텐츠 상자에 적용한다. 예를 들어 양쪽 테두리와 안쪽 여백이 각각 4px이고 너비가 80px인 `border-box`에서 `2 / 1`이면 높이는 40px, `auto 2 / 1`이면 원본의 가로세로 비율에 따라 콘텐츠 높이를 구하고 여백과 테두리를 더한다.
- 가로·세로 Flex에서 주축에 남는 공간을 분배하거나 크기를 줄이면 최종 주축 크기에 맞춰 자동 교차축을 계산한다. Grid에서 `align-self:stretch`가 자동 높이를 정할 때는 해당 높이가 우선한다. 비율이 있는 그림에서 백분율의 기준이 미정이면 측정 중 해당 축을 자동으로 취급하며 최소 너비 기여분은 기존의 0 기준을 유지한다.
- 비율을 바꿔도 원본은 그대로다. `object-fit:contain`은 72 × 72px 콘텐츠 가운데에 원본 비율로 72 × 48px를 그린다. 터치 영역에는 상자 전체를 쓴다. [초기 화면과 변경 화면](evidence/image-ratio/README.md)을 참고한다.
- 최소·최대 크기를 지정하면 [길이](#이미지-비율과-크기-제한), [백분율](#이미지의-백분율-크기-제한), [계산식](#이미지-크기-제한의-계산식)을 적용한다. 일반 요소는 [상자의 비율](#상자의-비율) 규칙을 따른다. 이미지가 로드되기 전의 대체 비율은 검증 범위 밖이다.

### 이미지 비율과 크기 제한

C14.7은 기본 HTML의 정적 PNG에서 `aspect-ratio`와 `min-width`, `max-width`, `min-height`, `max-height`를 함께 처리한다. 제한은 계산한 값이 0 이상의 유한한 CSS px인 길이로 지정한다. [비교 화면과 입력](evidence/image-ratio-limits/README.md)은 Android와 iOS에서 같은 규칙을 사용한다.

```css
img { display: block; width: 72px; aspect-ratio: 2; min-height: 60px; }
```

| 예시 | 너비 × 높이 | 계산 |
| --- | --- | --- |
| 위 CSS | 72 × 60px | 고정 너비로 높이 36px를 계산한 후 최소 높이를 적용한다. |
| `width:88px; aspect-ratio:3; max-width:72px` | 72 × 24px | 너비부터 제한한 뒤 자동 높이를 구한다. |
| `aspect-ratio:2; min-width:72px; max-height:28px` | 72 × 28px | 두 축이 자동이고 2 대 1로는 양쪽 제한을 만족할 수 없어 축별 제한을 우선한다. |
| `width:60px; aspect-ratio:2; min-width:48px; max-width:40px` | 48 × 24px | 같은 축에서 최소값이 최대값보다 크면 최소값이 우선한다. |

- 두 축을 모두 지정하면 각각 제한한다. 두 축이 자동이면 가능한 범위에서 비율을 유지한다. `auto`가 있는 비율은 원본의 콘텐츠 상자를 기준으로 한다. 명시적인 비율은 `box-sizing`을 따른다. 예를 들어 `border-box`에서 최소 너비가 88px이고 비율이 2 대 1이면 가로·세로 장식을 포함한 높이는 44px다.
- Block, Flex와 [Grid](#grid-안의-이미지-백분율-크기)에 적용한다. 기본 이미지의 너비나 높이는 백분율을 허용한다. 백분율로 제한할 때는 [백분율 크기 제한](#이미지의-백분율-크기-제한)을 따른다. 디코드 전 크기 예약과 원격 이미지는 이 범위에 포함하지 않는다.
- [스타일 변환](../../crates/spinon-style-to-layout/src/projection.rs)은 HTML `img`와 같은 문서의 측정값을 확인하고 [레이아웃 엔진](0009-layout-engine.md#기본-html-이미지의-크기-제한)으로 전달한다. 일반 요소와 직접 쓴 글자에는 이미지 전용 조건을 적용하지 않는다.

### 이미지의 백분율 크기 제한

C14.8은 기본 HTML의 디코드된 정적 PNG에서 `min-width`, `max-width`, `min-height`, `max-height`에 0 이상의 유한한 백분율을 허용한다. [내부 인터페이스 0.1.0](0009-layout-engine.md#기본-html-이미지의-크기-제한)을 사용하며 Android와 iOS의 계산 규칙은 같다.

```css
.row { display: flex; align-items: flex-start; width: 240px; }
.row img { display: block; width: 144px; max-width: 30%; aspect-ratio: 2; }
```

위 그림의 너비는 240px의 30%인 72px로 제한되고 자동 높이는 36px가 된다. `max-width:50%`로 바꾸면 120 × 60px가 된다. [양쪽 화면과 실행 기록](evidence/image-percent-limits/README.md)에서 위치 변화를 확인할 수 있다.

- 가로 제한은 부모 콘텐츠 너비, 세로 제한은 부모 콘텐츠 높이를 쓴다. Grid에서는 [배정된 영역](#grid-안의-이미지-백분율-크기)을 쓴다. 너비가 60px와 140px인 두 열에서 `max-width:50%`는 각각 30px와 70px다.
- 기준이 없는 측정 단계에서는 해당 축의 백분율 제한을 보류한다. 자식에 따라 높이가 정해지는 가로 Flex에서 측정한 높이를 다시 그 자식의 제한에 사용하지 않는다. `width:64px; aspect-ratio:2; max-height:10%`의 높이는 부모가 자동 높이면 32px, 0px로 지정돼 있으면 0px다.
- 백분율을 1/64 CSS px 단위로 내린 뒤 [기존 비율과 상자 규칙](#이미지-비율과-크기-제한)을 적용한다. 길이와 백분율을 서로 다른 제한에 지정할 수 있다. 같은 축에서 하한이 상한을 넘으면 하한이 우선한다.
- 길이와 백분율을 한 제한에 쓰려면 [크기 계산식](#이미지-크기-제한의-계산식)을 사용한다. 이미지의 자연 크기가 누락되거나 미완료인 경우는 기존 오류를 유지한다. 일반 요소, 디코드 전 공간 예약, 원격 이미지의 지원 범위는 바뀌지 않는다.

### 이미지 크기 제한의 계산식

기본 HTML에서 디코드가 끝난 정적 PNG에 `min-width`, `max-width`, `min-height`, `max-height`를 지정할 때 길이와 백분율을 결합한 `calc()`, `min()`, `max()`, `clamp()`를 사용할 수 있다. [내부 계약 0.1.0](0009-layout-engine.md#기본-html-이미지의-크기-제한)의 C14.9 범위다. Android와 iOS 모두 같은 Rust 계산을 사용한다.

```css
.row { display: flex; width: 240px; align-items: flex-start; }
.row img { display: block; width: 144px; max-width: calc(40% - 24px); aspect-ratio: 2; }
```

첫 그림은 72 × 36px다. V8에서 상한을 `calc(60% - 24px)`로 바꾸면 120 × 60px가 된다. [실행 화면과 비교 입력](evidence/image-math-limits/README.md)을 함께 제공한다.

- [백분율 기준](#이미지의-백분율-크기-제한)이 확정된 뒤 계산한다. 결과가 음수면 0으로 제한하고 1/64 CSS px 단위로 내린 값을 반대 축에 전달한다. `max-width:clamp(56px, 50% - 4px, 100px)`는 부모 너비 80, 160, 240px에서 각각 56, 76, 100px다.
- 부모 높이가 자식에서 결정되면 백분율을 포함한 높이 제한을 보류한다. 너비 64px, 비율 2 대 1인 그림의 `max-height:calc(10% + 4px)`는 가로 Flex 부모의 높이가 자동일 때 32px를 유지하고 높이가 0이면 4px가 된다.
- 이미지의 측정값과 계산식은 같은 문서와 스타일에서 가져온다. 측정값 누락, 디코드가 끝나지 않은 크기, 유효하지 않은 계산식은 [레이아웃 오류](0009-layout-engine.md#기본-html-이미지의-크기-제한)로 처리한다. 이미지 자체의 크기에는 [너비와 높이의 계산식](#이미지-너비와-높이의-계산식)을 적용한다.

### 이미지 너비와 높이의 계산식

기본 HTML의 정적 PNG에 `width`와 `height`를 지정할 때 길이와 백분율을 함께 쓰는 `calc()`, `min()`, `max()`, `clamp()`를 지원한다. 디코드가 끝난 이미지에 [내부 계약 0.1.0](0009-layout-engine.md#기본-html-이미지의-크기-제한)을 적용한다.

```css
.row { display: flex; width: 240px; align-items: flex-start; }
.row img { display: block; width: calc(40% - 24px); aspect-ratio: 2; }
```

- 부모 콘텐츠 너비 240px의 40%에서 24px를 빼면 72px다. 높이는 36px다. 너비를 `calc(60% - 24px)`로 바꾸면 120 × 60px가 된다. [두 플랫폼의 화면과 비교 입력](evidence/image-size-math/README.md)을 함께 제공한다.
- Block과 Flex는 부모 콘텐츠 영역, Flex 안의 Grid는 해당 이미지의 Grid 영역을 기준으로 한다. 높이가 자식에 따라 정해지면 백분율이 든 높이는 자동으로 측정한다. 너비 64px, 비율 2 대 1인 그림의 `height:calc(10% + 4px)`는 부모 높이가 자동이면 32px, 0이면 4px, 96px이면 13.59375px다.
- 음수는 0으로 제한한다. `border-box`에서는 테두리와 안쪽 여백보다 작아질 수 없다. 한 축만 정해지면 [적용할 비율](#이미지의-css-비율과-자연-비율)로 다른 축을 계산한다. 두 축이 확정되면 각 축의 제한을 독립적으로 적용한다.
- 너비와 높이를 모두 지정해도 보이는 이미지의 측정값이 없거나 디코드가 끝나지 않으면 장면을 제출하지 않는다.

### Grid 안의 이미지 백분율 크기

- 기본 HTML 앱의 Grid에 정적 PNG를 직접 배치할 때 적용한다. 각 축의 계산값으로 고정 길이, `auto`, 백분율, [길이와 백분율의 계산식](#이미지-너비와-높이의-계산식)을 허용한다. CSS가 HTML 속성보다 우선한다. 표시할 이미지에는 양수인 원본 너비와 높이가 모두 필요하다.
- 백분율은 해당 이미지에 배정된 Grid 영역의 너비 또는 높이를 기준으로 한다. 여러 칸에 걸치면 그 사이 간격도 포함한다. 예를 들어 120px 열에서 24 × 16px PNG에 `width="50%"`를 주면 60 × 40px가 된다. 한 축이 `auto`이면 반대 축과 [이미지에 적용할 비율](#이미지의-css-비율과-자연-비율)로 크기를 구한다. 두 축을 각각 지정하면 두 값을 독립적으로 적용한다. 크기가 0인 축이 있으면 그림을 그리지 않는다.
- 트랙의 크기가 이미지 내용에 의존하는 경우에는 영역을 먼저 측정한다. 이때 기준이 없는 백분율 높이는 자동 높이처럼 다룬다. 최소 너비에 기여하는 백분율의 기준이 없을 때는 0 기준을 유지한다. 비율 때문에 행 높이에 따라 열의 내재 너비가 바뀌면 열과 행을 한 번 더 계산한다. 이때 최초 컨테이너 높이를 백분율 기준으로 유지한다.
- 지원 범위를 벗어난 이미지 축 값은 `unsupported_computed_value`, 크기 계산이 유한 범위를 넘으면 `layout_failed`를 보고한다. [비교 입력과 화면](evidence/grid-image-percent/README.md)에서 범위와 오차 기준을 확인할 수 있다.

### 컨테이너에 직접 쓴 글자

```html
<div style="display:flex;gap:12px;align-items:baseline">
  내역<span style="font-size:24px">3</span>건
</div>
```

이 예제에서는 ‘내역’, 숫자 요소, ‘건’이 각각 한 항목이다. 글자는 컨테이너의 글꼴, 줄 높이와 색을 이어받고 숫자는 자신의 스타일을 사용한다.

- 가로 쓰기에서 `white-space`의 `normal`, `nowrap`, `pre`, `pre-line`을 지원한다. 공백과 줄바꿈만 있는 구간은 항목과 간격을 만들지 않는다. 줄바꿈 없는 공백(U+00A0)은 항목으로 남는다. `display:none` 요소는 구간을 나누지 않는다. `pre-wrap`과 `break-spaces`는 `unsupported_root_html_default_render_style`로 거부한다.
- 연속 텍스트의 첫 유효 노드가 익명 항목의 배치와 그리기 ID다. 글자 없이 `br`만 있으면 첫 `br`이 대신한다. 전체 텍스트 출처는 문단에 보존한다. DOM에 감싸는 요소가 추가되지 않는다. 익명 항목은 `order:0`, `flex:0 1 auto`로 형제들과 함께 배치한다. 같은 순위에서는 소스 순서를 유지한다.
- `RuntimeRenderBox::anonymous_text`는 배경이 없는 항목을 만든다. `anonymous_text_owner()`는 컨테이너 ID를 반환하며 일반 상자에서는 `None`이다. 입력이 글자 영역에 맞으면 `hit_test_css_point`는 컨테이너를 반환한다. 컨테이너의 잘림을 글자와 입력에 함께 적용한다. 소유 상자가 앞에 없거나 소유자 자체가 익명 항목인 장면은 `TextOwnerMissing`으로 거부한다.
- [Chrome 비교와 모바일 화면](evidence/flex-anonymous-text/README.md)에서 가로 행을 확인했다. 기기별 기본 글꼴 폭과 줄바꿈 위치는 다를 수 있다. Grid에 직접 쓴 글자도 같은 방법으로 항목이 된다.

### 글자 정렬

제목이나 버튼의 글자를 가운데에 놓거나 금액을 오른쪽에 맞출 때 `text-align`을 지정한다. 다음 제목은 상자의 가운데에 놓인다.

```html
<div style="width:304px; text-align:center">오늘의 추천</div>
```

- `start`, `end`, `left`, `right`, `center`, `justify`를 쓴다. 자식 요소가 값을 이어받는다. `button`은 값을 지정하지 않으면 부모와 상관없이 가운데에 맞춘다.
- `direction:rtl`이면 `start`는 오른쪽, `end`는 왼쪽이다. 한글과 영문은 왼쪽에서 오른쪽으로 쓴 순서를 유지하고 줄만 옮긴다.
- 자동으로 줄을 바꾼 곳의 공백은 정렬할 너비에 넣지 않는다. `white-space:pre`로 보존한 줄 끝의 공백은 넣는다.
- 상자보다 긴 줄은 정렬하지 않고 줄이 시작하는 쪽에 붙인다. `text-align:center`인 한 줄 제목이 넘쳐도 첫 글자는 잘리지 않는다.
- `justify`는 띄어쓰기 뒤와 한자·가나의 양옆을 넓혀 줄을 채운다. 한글은 띄어쓰기에서만 넓어진다. 마지막 줄과 줄바꿈 문자로 끝난 줄은 `start`와 같다.
- 글자의 입력 영역도 함께 옮긴다. 옮기고 남은 자리를 누르면 글자가 속한 상자가 입력을 받는다.
- `match-parent`는 부모의 정렬을 이어받는다. 부모가 `start`나 `end`이면 부모의 방향에 맞춰 `left`나 `right`로 바꾼다. Chrome 159는 이 값을 지원하지 않는다. 블록까지 옮기는 `-webkit-center` 같은 값은 `unsupported_root_html_default_render_style`로 거부한다.
- `text-align-last`와 `text-justify`는 지원하지 않는다. `style` 속성에 쓰면 `unsupported_inline_property`, 스타일시트에 쓰면 `cascade_failed`를 보고한다. [Chrome과 모바일 비교](evidence/root-html-text-align/README.md)와 [계산 방법](0070-c15-1-inline-text-layout.md#글자-정렬)을 참고한다.

### 글자 간격과 들여쓰기

제목의 글자 사이를 벌리거나 문단의 첫 줄을 들여 쓸 때 `letter-spacing`, `word-spacing`, `text-indent`를 지정한다. 다음 문단은 첫 줄만 32px 안쪽에서 시작한다.

```html
<div style="width:304px; text-indent:32px">문단의 첫 줄을 들여 쓰면 새 문단이 시작되는 곳을 알아보기 쉽다.</div>
```

- `letter-spacing`과 `word-spacing`에는 `normal`, 길이, 백분율을 쓴다. 음수도 쓸 수 있다. 백분율은 자신의 글자 크기를 기준으로 계산하며, 자식은 계산한 길이가 아니라 백분율을 이어받는다. `span`마다 다른 값을 줄 수 있다.
- `letter-spacing`은 줄의 마지막 글자 뒤에도 붙는다. 가운데에 맞춘 글자는 간격의 절반만큼 왼쪽으로 치우쳐 보인다. [CSS Text 명세](https://www.w3.org/TR/css-text-4/#letter-spacing-property)는 줄의 양쪽 끝에 간격을 두지 않지만 Chrome 159는 둔다. 같은 소스를 쓴 웹 화면과 모바일 화면이 같아야 하므로 Chrome을 따른다.
- `text-indent`는 블록의 첫 줄에만 적용한다. 안에 있는 블록의 뒤에 이어지는 글자는 첫 줄이 아니므로 들여 쓰지 않는다. 음수를 주면 왼쪽으로 내어 쓴다. `direction:rtl`이면 오른쪽에서 들여 쓴다.
- `text-indent`의 백분율은 상자의 내용 너비를 기준으로 한다. 내용으로 상자의 너비를 정할 때는 0으로 본다.
- 음수 간격이 글자보다 넓으면 글자의 너비는 음수가 되지 않고 0이 된다.
- `button`은 세 속성을 이어받지 않는다. 버튼에 직접 지정한 값은 적용한다.
- 길이와 백분율을 더하거나 뺀 `calc()`까지 받는다. `min()`이나 `max()`가 남는 식은 `unsupported_root_html_default_render_style`로 거부한다. `text-indent`의 `hanging`과 `each-line`은 스타일 엔진이 읽지 못한다. `style` 속성에 쓰면 `cascade_diagnostics`, 스타일시트에 쓰면 `cascade_failed`를 보고한다. [Chrome과 모바일 비교](evidence/root-html-text-spacing/README.md)와 [계산 방법](0070-c15-1-inline-text-layout.md#글자-간격과-들여쓰기)을 참고한다.

### 넘친 글 줄이기

`text-overflow:ellipsis`는 상자의 너비를 넘은 줄을 `…`로 줄인다. `overflow:hidden`과 함께 쓴다.

```html
<section style="display:flex">
  <p style="flex:1; min-width:0; overflow:hidden; white-space:nowrap; text-overflow:ellipsis">비 오는 날 창가에서 듣는 오래된 피아노 연주곡</p>
  <p>5:08</p>
</section>
```

- 글자는 `…`가 들어갈 만큼 자르고, 다 들어가지 않는 이미지와 상자는 통째로 숨긴다. 숨긴 상자는 입력도 받지 않는다. 줄의 첫 글자나 상자는 들어가지 않아도 남는다.
- 문단의 높이와 자리는 바뀌지 않는다. 줄이 여럿이면 넘친 줄만 줄인다.
- 블록에 직접 놓인 글에만 적용한다. Flex와 Grid에 직접 쓴 글은 줄지 않으므로 글을 요소로 감싼다.
- `clip`과 `ellipsis`, 따옴표로 묶은 글을 받는다. 글을 쓰면 `…` 대신 그 글을 놓는다. 두 값은 `unsupported_root_html_default_render_style`로 보고한다.

[카드 375가지](evidence/root-html-text-overflow/README.md)의 픽셀과 입력을 Chrome과 비교했다.

### 글의 줄 수 정하기

`-webkit-line-clamp`는 정한 수만큼의 줄만 보이고 마지막 줄의 끝에 `…`를 놓는다. 네 선언을 함께 쓴다.

```html
<p style="display:-webkit-box; -webkit-box-orient:vertical; -webkit-line-clamp:2; overflow:hidden">
  강을 따라 걷는 길이 넓어졌다. 쉬어 갈 의자도 놓았고, 밤에는 등이 켜진다.
</p>
```

- 상자의 높이에는 정한 수만큼의 줄만 들어간다. 글이 더 짧으면 그만큼 낮아지고 `…`도 놓지 않는다. `height`와 `max-height`, 안쪽 여백은 보통 블록과 같다.
- `overflow:hidden`을 빼면 나머지 줄이 상자의 아래로 넘쳐 보인다.
- `-webkit-line-clamp:none`으로 되돌리면 글이 모두 보인다. 펼치기 단추를 만들 때 쓴다.
- 상자에는 글과 인라인 요소, 글 사이의 이미지와 상자만 넣을 수 있다. 블록을 넣거나 버튼에 쓰면 `unsupported_root_html_default_render_style`로 `-webkit-line-clamp: 2`를 알려 준다.
- `display:-webkit-box`를 다른 용도로 쓰면 거부한다. `display:-webkit-box; display:flex`처럼 뒤에 표준 값을 쓰는 것은 받는다.

`display:flow-root`는 자식의 위아래 여백을 상자 안에 가둔다. 첫 문단의 여백이 배경 밖으로 나가는 것을 막을 때 쓴다.

[카드 507가지](evidence/root-html-line-clamp/README.md)의 픽셀과 입력을 Chrome과 비교했다.

### 줄바꿈

긴 주소가 상자를 넘지 않게 하려면 `overflow-wrap:anywhere`를, 한국어를 띄어쓰기에서만 나누려면 `word-break:keep-all`을 지정한다. 둘을 함께 쓰면 띄어쓰기에서 먼저 나누고, 상자보다 긴 낱말만 가운데에서 나눈다.

```html
<div style="width:144px; overflow-wrap:anywhere">https://spinon.dev/docs/layout/wrapping</div>
<div style="width:304px; word-break:keep-all">낱말 가운데에서 줄을 바꾸지 않으면 조사와 어미가 다음 줄로 떨어지지 않는다.</div>
```

- `white-space`에는 `normal`, `nowrap`, `pre`, `pre-line`, `pre-wrap`, `break-spaces`를 쓴다. `pre-wrap`은 소스의 공백과 줄바꿈을 보존하면서 상자의 너비에서도 줄을 나눈다. 줄 끝에 남은 공백은 상자 밖에 매달리고 너비에 들어가지 않는다. `break-spaces`에서는 줄 끝의 공백도 자리를 차지하고, 넘치면 다음 줄로 간다.
- `word-break`에는 `normal`, `keep-all`, `break-all`을 쓴다. `keep-all`은 한글과 한자 사이를 나누지 않는다. 띄어쓰기와 문장 부호 뒤에서는 나눈다.
- `overflow-wrap`에는 `normal`, `anywhere`, `break-word`를 쓴다. `word-wrap`도 같은 뜻이다. `anywhere`와 `break-word`는 상자보다 긴 낱말을 나누는 결과가 같고, 내용으로 너비를 정할 때 다르다. `min-content`에서 `anywhere`는 글자 하나의 너비까지, `break-word`는 가장 긴 낱말의 너비까지 줄어든다.
- 속성을 지정하지 않은 글도 Chrome과 같은 자리에서 나눈다. 주소의 `/` 뒤에서는 나누지 않고, `한“글`은 따옴표 앞에서 나눈다. 일본어의 작은 가나와 장음 앞에서도 나눈다.
- 세 속성은 문단 안의 요소에도 쓴다. 나뉘면 안 되는 날짜나 가격은 [`nowrap`으로 묶는다](#요소마다-다른-줄바꿈).
- `auto`가 아닌 `line-break`는 거부한다. `style` 속성에 쓰면 `unsupported_inline_property`, 스타일시트에 쓰면 `cascade_failed`를 보고한다. `word-break:break-word`는 스타일 엔진이 읽지 못한다. 같은 결과를 내는 `overflow-wrap:anywhere`를 쓴다. [Chrome과 모바일 비교](evidence/root-html-text-wrap/README.md)와 [줄을 나누는 방법](0070-c15-1-inline-text-layout.md#줄을-나누는-자리)을 참고한다.

### 요소마다 다른 줄바꿈

문단 안의 요소에 `white-space`와 `word-break`, `overflow-wrap`을 쓰면 그 요소의 글에만 적용한다.

```html
<style>
  .day { white-space:nowrap; }
  .label::after { content:"\a"; white-space:pre; }
  .link { overflow-wrap:anywhere; }
</style>
<p>늦어도 <span class="day">12월 28일 월요일</span>에는 문 앞에 놓아 둡니다.</p>
<p><b class="label">받는 사람</b>김하늘</p>
<p>영수증 <span class="link">https://spinon.example/orders/20261225/receipt</span></p>
```

- 두 글자 사이에서 줄을 나눌 수 있는지는 앞 글자의 요소가 정한다. 그 요소가 줄을 나누지 않으면 요소가 끝난 자리에서 바깥의 규칙으로 정한다. `nowrap` 요소를 둘 이어 놓으면 두 요소의 사이에서는 나눈다.
- `nowrap` 요소의 끝에 있는 공백 뒤에서는 줄을 나누지 않는다. 요소의 바깥에도 공백을 쓰면 나눈다.
- 줄을 나누지 않는 요소가 줄에 들어가지 않으면 통째로 다음 줄로 간다. 그래도 들어가지 않으면 넘친 채로 둔다.
- `pre`와 `pre-wrap` 요소는 자기 안의 공백과 줄바꿈을 지킨다. `::before`와 `::after`에서 `content:"\a"`와 함께 쓰면 그 자리에서 줄을 바꾼다.
- 요소에 쓴 `dir`과 `unicode-bidi`는 거부한다. `direction`만 쓰면 Chrome처럼 [여백이 놓이는 쪽](#방향이-섞인-글)만 바뀐다.

[카드 778가지](evidence/root-html-inline-white-space/README.md)의 픽셀과 입력을 Chrome과 비교했다.

### 테두리의 모양과 모서리

상자는 배치한 테두리 상자 안에 배경을 그리고 그 위에 네 변을 그린다. 맞닿은 두 변의 모양이나 색이 다르면 모서리를 대각선으로 나눈다. 크기가 0인 상자에서 한 변에만 색을 주면 화살표가 된다.

```html
<figure style="margin:0; border:12px ridge #c9a26b; padding:8px 12px">둘레길에서 본 호수</figure>
<hr>
<nav style="width:0; height:0; border:12px solid transparent; border-bottom-color:#c9507a"></nav>
<aside style="border:solid #244878; border-width:2px 2px 2px 14px; border-left-color:#c9507a">비가 오면 쉽니다.</aside>
```

| `border-style` | 그리는 모양 |
| --- | --- |
| `solid` | 한 색으로 채운다 |
| `double` | 너비를 셋으로 나눠 바깥과 안쪽에 두 줄을 긋는다. 3픽셀보다 좁으면 `solid`와 같다 |
| `inset`, `outset` | `inset`은 위와 왼쪽을, `outset`은 아래와 오른쪽을 어둡게 칠하고 반대쪽을 밝게 칠한다 |
| `groove`, `ridge` | 너비의 바깥 절반과 안쪽 절반을 각각 `inset`과 `outset`, 또는 그 반대로 칠한다. 1픽셀이면 `solid`와 같다 |
| `dashed` | 너비의 두 배인 선분을 너비만큼 띄워 놓는다. 3픽셀보다 좁으면 세 배와 두 배가 된다 |
| `dotted` | 너비만 한 둥근 점을 너비만큼 띄워 놓는다. 3픽셀 이하이면 네모난 점이다 |

- 너비는 기기의 픽셀 단위로 내림하고 적어도 1픽셀을 둔다. 배율이 2.625인 Android에서 `1px`은 2픽셀, `12px`은 31픽셀이다. 배치에도 내린 너비를 쓴다. 상자의 끝은 가장 가까운 픽셀 경계로 옮기고 반 픽셀은 오른쪽과 아래로 옮긴다. 그림과 잘린 글자의 끝도 같다.
- [색](#색)은 배경과 같은 범위를 받는다. 반투명한 변 밑으로 상자의 배경이 비친다. 대각선이 지나는 픽셀은 네 점을 찍어 두 변의 색을 섞는다.
- 색을 정하지 않으면 `color`를 쓴다. `inset`, `outset`, `groove`, `ridge`는 Chrome처럼 `#9a9a9a`와 `#eeeeee`를 쓴다. `hr`은 이 색의 `1px inset` 테두리로 그린다.
- `none`과 `hidden`의 너비는 0이다. 투명한 변도 자리를 차지한다. 직접 문단은 테두리와 안쪽 여백의 안에서 시작한다.
- 점선은 변이 점이나 선분으로 시작해 끝나도록 간격을 조정한다. 안쪽 모서리까지 둥글면 곡선을 따라 한 바퀴 이어진다. 맞닿은 두 변의 모양과 색이 같으면 모서리에서 자르지 않는다.
- `border-image`는 지원하지 않는다. 쓰면 새 장면을 게시하지 않는다.

[상자 1,124개와 기기의 화면](evidence/root-html-border-shapes/README.md)에서 테두리의 픽셀을, [상자 540개와 문서 50가지](evidence/root-html-dashed-borders/README.md)에서 점선의 픽셀을 Chrome과 비교했다. [처음 만든 단색 실선](evidence/root-html-block-borders/README.md)의 기록도 남아 있다.

### 둥근 모서리

`border-radius`로 배경과 테두리의 모서리를 둥글게 한다. 모서리마다 가로와 세로 반지름을 따로 정할 수 있다.

```html
<section style="padding:12px 20px; border:2px solid #244878; border-radius:24px">호수를 한 바퀴 돌았습니다</section>
<aside style="border-radius:20px 20px 20px 4px; background-color:#244878; color:#fff">내일도 같이 걸을까요?</aside>
<div style="width:48px; height:48px; border-radius:50%; background-color:#90dbc7"></div>
```

- 길이와 백분율, `calc()`, `min()`, `max()`를 받는다. 백분율은 테두리 상자의 너비와 높이에서 구한다. `border-start-start-radius` 같은 논리 방향의 속성도 쓴다.
- 이웃한 반지름의 합이 변보다 길면 네 모서리를 같은 비율로 줄인다. `border-radius:999px`은 양 끝이 반원인 알약 모양이 된다.
- 테두리의 안쪽 곡선은 테두리의 너비만큼 반지름이 작다. 변마다 색과 모양이 다르면 모서리에서 나눈다.
- 인라인 요소가 여러 줄에 걸치면 글의 처음과 끝에 있는 모서리만 둥글다.
- 잘려 나간 모서리에서는 입력을 받지 않는다. 뒤에 있는 상자가 받는다.
- `overflow:hidden`이면 자식과 글자, 이미지가 테두리의 안쪽 곡선에서 잘린다. 잘려 나간 자리를 누르면 자르는 상자가 입력을 받는다.
- `img`는 콘텐츠 상자의 둥근 모서리에서 잘린다. `border-radius:50%`이면 원 모양의 사진이 된다. `object-fit`과 함께 쓸 수 있다.

[둥근 상자](evidence/root-html-border-radius/README.md)와 [둥글게 자른 내용](evidence/root-html-rounded-clip/README.md)의 픽셀과 입력을 받는 점을 Chrome과 비교하고 남은 차이를 정리했다.

### 상자의 그림자

`box-shadow`로 상자를 띄우거나 눌린 모양으로 만든다. 쉼표로 여러 그림자를 쓸 수 있고 먼저 쓴 것이 위에 놓인다.

```html
<article style="border-radius:20px; background-color:#fff; box-shadow:0 4px 10px rgb(0 0 0 / .3)">떠 있는 카드</article>
<div style="border-radius:18px; background-color:#d5dde5; box-shadow:inset 0 2px 6px rgb(0 0 0 / .4)">눌린 단추</div>
<div style="border-radius:18px; box-shadow:0 0 0 2px #fff, 0 0 0 5px #c9507a">테두리처럼 두른 띠</div>
```

- 옮긴 거리와 흐림 반지름, 번짐, 색, `inset`을 받는다. 색을 쓰지 않으면 글자의 색을 쓴다.
- 바깥 그림자는 상자의 뒤에 그리지 않는다. 배경이 투명해도 그림자가 비치지 않는다. 안쪽 그림자는 배경 위, 자식 아래에 놓인다.
- 번짐은 둥근 모서리의 반지름도 키운다. 번짐이 반지름보다 크면 작은 모서리일수록 덜 둥글어진다.
- 그림자는 배치를 바꾸지 않고 입력을 받지 않는다. 조상의 `overflow:hidden`에서는 잘린다.
- 줄 안에 놓인 요소에 그림자를 쓰면 새 장면을 게시하지 않는다.

[그림자 253개](evidence/root-html-box-shadow/README.md)의 픽셀을 Chrome과 비교하고 남은 차이를 정리했다.

### 요소를 두르는 선

`outline`으로 고른 항목을 두른다. 테두리와 달리 자리를 차지하지 않아서 켜고 꺼도 화면이 움직이지 않는다.

```html
<article style="border-radius:12px; outline:3px solid #244878; outline-offset:3px">고른 요금제</article>
<p>가족과 함께 쓰면 <b style="outline:2px solid #c9507a">매달 2,000원을</b> 돌려받습니다.</p>
```

- 모양과 색은 테두리와 똑같이 쓴다. `outline-offset`은 상자에서 선까지의 거리이고, 음수이면 상자의 안쪽에 그린다. 둥근 상자는 둥글게 두른다.
- 선은 같은 층의 글과 이미지보다 위에 놓인다. `position`이나 `z-index`로 층을 이룬 요소는 선을 덮는다.
- 자신의 `overflow:hidden`은 선을 자르지 않고 조상의 것은 자른다. 입력은 받지 않는다.
- 여러 줄에 걸친 인라인 요소는 합친 모양의 바깥을 두른다. 이때는 `solid`와 `double`만 쓸 수 있고 `border-radius`를 함께 쓸 수 없다. 다른 모양은 `unsupported_root_html_default_render_outline`으로 보고한다.
- `auto`는 운영체제마다 모양이 달라서 받지 않는다. `unsupported_computed_value`로 보고한다.

[카드 697가지](evidence/root-html-outline/README.md)의 픽셀을 Chrome과 비교했다.

### 그러데이션 배경

`linear-gradient()`, `radial-gradient()`, `conic-gradient()`와 되풀이하는 `repeating-` 함수를 배경에 쓴다.

```html
<article style="border-radius:16px; background:linear-gradient(135deg, #244878, #c9507a)">이번 달 8.4GB</article>
<section style="height:14px; background:linear-gradient(90deg, #c9507a 42%, #ffffff 42%)"></section>
<p>오늘 안에 <b style="background:linear-gradient(transparent 55%, #ffe9a8 55%)">친구에게 선물하면</b> 두 배로 돌려받습니다.</p>
```

- 색의 자리와 가운데 색의 자리, 각도와 모서리, 원의 크기와 중심을 정한다. 색은 [배경색](#색)과 같은 범위를 받고, `in oklch`처럼 섞을 색 공간을 고를 수 있다.
- `background-position`, `background-size`, `background-repeat`, `background-origin`, `background-clip`으로 놓을 자리와 되풀이하는 방법을 정한다. 쉼표로 여러 층을 겹치면 먼저 쓴 것이 위에 있다. 배경색은 맨 아래 층의 `background-clip`을 따른다.
- 그림은 배경색 위, 안쪽 그림자와 테두리 아래에 놓인다. 둥근 상자와 [스크롤](#화면보다-긴-문서)에서도 자리가 어긋나지 않는다.
- `html`의 그림은 페이지 전체에 번진다. `html`에 색과 그림이 모두 없으면 `body`의 것이 번진다. 그림의 자리는 언제나 `html` 상자에서 잰다. 문서가 화면보다 짧으면 `html`의 높이만큼씩 되풀이되므로, 화면을 한 번에 채우려면 `html`에 `height:100%`를 쓴다.
- 여러 줄에 걸친 인라인 요소에서는 모든 줄을 한 줄로 이어 붙인 상자에 그림을 놓는다. 색이 첫 줄에서 다음 줄로 이어진다.
- `url()` 같은 그림, `background-attachment:fixed`를 쓴 그림, `background-blend-mode`, 접두사가 붙은 옛 문법, `min()`처럼 기준 길이에 따라 식이 바뀌는 자리는 `unsupported_computed_value`로 보고한다. 문법에 맞지 않는 값과 `background-clip:border-area`는 `cascade_diagnostics`로 보고한다.

[카드와 문서 750가지](evidence/root-html-gradients/README.md)의 픽셀을 Chrome과 비교하고 남은 차이를 정리했다.

### 글자로 오려 낸 배경

`background-clip:text`로 배경을 글자 모양으로 오려 낸다. 글자를 투명하게 하면 그러데이션을 입힌 제목이 된다. `-webkit-background-clip`도 같다.

```html
<h1><span style="background:linear-gradient(90deg, #c9507a, #244878); background-clip:text; color:transparent">여름 원두 축제</span></h1>
<p style="background:linear-gradient(#f6ad55, #c9507a) text, #142a46; color:transparent">30%</p>
<b style="-webkit-text-fill-color:#c9507a">오늘 밤까지</b>
```

- 요소와 자손의 글이 덮은 자리에만 칠하고, 테두리 상자를 벗어난 글에는 칠하지 않는다. 글의 색과 불투명도는 보지 않는다. 글은 배경을 칠한 다음에 자기 색으로 그린다.
- 밑줄과 줄임표, 목록의 번호도 배경을 드러낸다. 숨긴 글과 이미지, 목록의 점, `absolute`와 `fixed` 상자에 든 글은 드러내지 않는다.
- 쉼표로 겹친 층마다 자르는 방법을 정한다. 배경색은 맨 아래 층을 따른다. 여러 줄에 걸친 인라인 요소에서는 색이 다음 줄로 이어진다. `html`이나 `body`에서 페이지로 번진 배경은 오려 내지 않는다.
- `-webkit-text-fill-color`는 글자와 밑줄, 목록의 표시를 칠하는 색을 정하고 자손에게 이어진다. `currentcolor`를 쓰는 테두리는 `color`를 따른다.
- `background-clip`의 값을 `var()`로 정하면 `cascade_diagnostics`로, 오려 낼 요소 안에 [옮기거나 키운 상자](#옮기고-키운-상자)가 있으면 `unsupported_root_html_default_render_style`로 보고한다. 요소 자신은 옮기거나 키워도 된다.

[글자로 오려 낸 문서 230가지와 스크롤한 문서 20가지의 픽셀과 입력](evidence/root-html-background-clip-text/README.md)을 Chrome과 비교했다.

### 색

배경과 글자, 테두리, 밑줄에 CSS Color 4의 색을 쓴다. 반투명한 색은 먼저 그린 색 위에 섞는다.

```html
<section style="padding:16px; background-color:oklch(70% .15 200)">
  <p style="background-color:rgb(255 255 255 / .7); color:rgb(0 0 0 / .6)">물결이 잔잔합니다</p>
</section>
<aside style="color:#c9507a; border:6px solid currentColor; background-color:color-mix(in srgb, currentColor 20%, white)">오후에 비가 옵니다</aside>
```

- 색 이름과 16진수, `rgb()`, `hsl()`, `hwb()`, `lab()`, `lch()`, `oklab()`, `oklch()`, `color()`, `color-mix()`, 상대 색과 `currentColor`를 받는다.
- 화면에는 sRGB로 칠한다. sRGB로 나타낼 수 없는 색은 Chrome처럼 채널마다 0과 1 사이로 자른다. 색조와 밝기를 지키도록 옮기는 CSS Color 4의 방법은 쓰지 않는다.
- `rgb()`, `hsl()`과 16진수의 alpha는 8비트로 반올림한다. `oklch()`나 `color()`의 alpha는 그대로 쓴다.
- `html`의 배경은 페이지 전체에 칠한다. `html`의 배경이 투명하고 [그러데이션](#그러데이션-배경)도 없으면 `body`의 배경을 쓴다. 반투명하면 `color-scheme`의 바탕색인 흰색이나 `#121212` 위에 한 번만 칠한다. 스크립트가 배경을 바꾸면 다음 장면부터 반영한다.
- 색을 정하지 않은 글자는 밝은 화면에서 검은색, 어두운 화면에서 흰색이다. `html`의 `color-scheme`을 따르고, 없으면 `<meta name="color-scheme">`을 따른다. 둘 다 없으면 OS의 설정과 관계없이 밝은 화면이다. `light-dark()`로 화면마다 다른 색을 정할 수 있다.
- `ButtonFace`나 `CanvasText` 같은 시스템 색은 스타일 엔진이 정한 값으로 칠한다. Chrome과 다른 값이 있다.

[색 57가지와 페이지 15가지](evidence/root-html-colors/README.md)에서 칠한 픽셀을, [화면을 고르는 조건 208가지](evidence/root-html-color-scheme/README.md)에서 글자와 바탕의 색을 Chrome과 비교하고 남은 차이를 정리했다.

## 실패 경계와 비지원

위에서 허용한 정적 PNG 외의 미디어 요소, visible foreign namespace·form/control/canvas/SVG 요소, inline allowlist 밖의 visible inline tag, unsupported display/property/color, 비유한 frame, source-range/glyph 불일치는 구체 node/property/stage 오류로 거부한다. 넓은 text 지원을 위해 값을 조용히 바꾸지 않는다.

이 slice는 JavaScript/script 실행, CSSOM, 외부 stylesheet·font fetch, `@font-face`, 임의 font 다운로드, 모든 Unicode fallback, 모든 line breaking/line-height 표현식, text selection/caret/accessibility, inline decoration·ruby·vertical writing, full Block/Flex 조합, wide-gamut paint, pinch/scroll input mapping, full WPT/Chromium conformance를 제공하지 않는다. Android API 37 AVD/SwiftShader와 iOS 26.2 Simulator Metal drawable 결과는 실기기·hardware GPU·iOS compositor 제출 이후 픽셀 증거가 아니다.

### 기본 root HTML 초기 page scale

- 이 host만 `RootHtmlEnvironmentSnapshot`의 `environment_revision`, `device_scale_factor`, 초기 `page_scale`으로 `RuntimePageScaleTransform`을 만든다. 물리 투영 scale은 `DPR × page_scale`이며 곱셈이 유한한 양수가 아니면 실패한다.
- environment 갱신을 시작할 때 이전 Canvas/page-scale mapping을 비우고, 새 snapshot 검증과 Canvas resolve가 끝난 뒤 mapping을 보관한다. layout 결과 scene의 environment revision이 mapping과 같을 때, image/glyph attachment 이후 publication 전에 transform을 한 번 적용한다. revision 불일치·mapping 누락·중복 transform·overflow는 새 scene publication을 거부한다.
- transform 없는 JavaScript-only GPU host 및 다른 renderer scene은 기존 동작을 유지한다. CSS layout/media-query viewport, `RuntimeRenderSnapshot` CSS frame, hit-test 좌표, Canvas clear와 physical surface size는 변하지 않는다. scene paint geometry만 CSS 원점 기준으로 scale 되고 surface edge에서 clip된다. pointer/touch coordinate mapping, visual viewport 이동, pinch/pan/scroll zoom과 text rerasterization은 포함하지 않는다.
- Android API 37 ARM64 AVD와 iPhone 17 Pro Max/iOS 26.2 Simulator의 default, scale 0.5, scale 2, fixed width 500 화면·pixel bounds·environment log는 [실행 기록](./evidence/c04-12-root-html-page-scale-runtime-2026-10-20/simulator-pixel-analysis.md)에 둔다. iOS 첫 surface 구성에서 이전 environment 요청이 stale(-12)로 취소된 로그와 그 뒤 성공한 최신 draw를 함께 보존한다.

## 실행 근거

[Android/iOS Simulator light/dark 화면, 실행 log, build 환경과 hash](./evidence/c04-12-root-html-default-rendering-2026-10-19/README.md) · [제품 기본/fixture-test artifact 경계](./evidence/c04-12-root-html-default-rendering-2026-10-19/artifact-boundary.txt) · [Chrome 155 사전 기준](./evidence/c04-12-root-html-default-rendering-precomparison-2026-10-18/README.md) · [구현 계획](../../plan/c04-12-root-html-default-rendering.md)

## 기본 앱 launch와 Canvas clear

- 인수 없는 Android/iOS 기본 launch는 `examples/bootstrap/index.html`과 `root-app.js`를 같은 root HTML GPU host에서 사용한다. script의 `data-runtime=ready`, 최초 environment/layout/render 성공 뒤 scene을 게시한다. HTML bytes나 script marker가 없는 부분 화면은 성공 장면으로 보고하지 않는다.
- 기본 host는 `set_root_html_environment()`의 반환 environment snapshot을 `resolve_root_html_canvas_for_environment()`에 넘겨 같은 environment revision의 computed `html`/`body` background 또는 scheme fallback을 구한다. 이 경로는 environment revision을 다시 증가시키지 않는다. root canvas 선택 실패는 새 scene을 게시하지 않고 environment operation 오류로 끝난다.
- 기본 HTML의 장면은 같은 규칙으로 구한 색을 `RuntimeRenderSnapshot::page_background()`에 담는다. 환경을 정한 뒤에 스크립트가 배경이나 `color-scheme`을 바꾸면 새 장면의 색도 바뀐다.
- `RuntimeGpuHost::draw()`는 그리는 장면의 색을 쓰고, 장면이 없으면 환경을 정할 때 고른 색을 쓴다. 이 불투명 sRGB RGBA8을 `RuntimeRenderer::draw_if_with_srgb_clear_color()`에 전달한다. `Unorm` surface에는 encoded sRGB channel을, sRGB format에는 대응 linear channel을 전달한다. no-scene·normal paint·opacity compositor 경로가 같은 clear color를 공유한다. 다른 GPU host는 기존 opaque black clear를 유지한다.
- CSS body background가 root canvas로 전파되어 app content GPU surface 전체에 보인다. 이것은 body element box가 전체 viewport로 커진다는 뜻이 아니며 status/navigation UI palette나 safe-area CSS를 바꾸지 않는다. Android API 37 ARM64 AVD 및 iPhone 17 Pro/iOS 26.2 Simulator의 light/dark 캡처는 content-edge sRGB 표본이 Chrome 155 기준과 같음을 확인했다. compositor 이후 pixel은 검사하지 않았다. [기본 app launch 캡처·로그·archive 대조](./evidence/c04-12-default-app-launch-2026-10-19/README.md) · [구현 계획](../../plan/c04-12-default-app-launch.md)
