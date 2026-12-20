# C10.3.4 · Flex baseline 내부 계약

**문서 ID:** `0053` · **내부 계약 숫자 버전:** `0.1.0` 고정 · **상태:** 제한 구현·검증 완료, [PR #125 리베이스 병합](https://github.com/ohah/spinon/pull/125) · **공개 CSS/API 전체 완료:** 아님

이 계약은 가로 Flex 행에서 빈 상자(C10.3.4)와 항목 자체가 소유한 문단(C10.3.6) 및 중첩 블록의 문단(C10.3.7), 블록 안의 Flex(C10.3.9), 내용과 사용 가능한 공간에 맞춰 크기를 정하는 Grid(C10.3.11–22)의 기준선을 배치하는 방법을 정한다. 고정 크기 빈 상자는 Chrome 154, 텍스트는 Chrome 159를 비교 기준으로 쓴다.

## 프로필과 typed 값

- 대상 runtime profile은 `RuntimeFlexLayoutV1`, `RuntimeFlexPaintV1`, `RuntimeFlexCustomPropertiesV1`, `RuntimeFlexCustomPropertiesPaintV1`, `RuntimeFlexRegisteredPropertiesV1`, `RuntimeFlexRegisteredPropertiesPaintV1`이다.
- `align-items`는 computed `baseline`·`first baseline`을 `FirstBaseline`, `last baseline`을 `LastBaseline`으로 보존한다. `align-self`는 같은 두 그룹과 `auto`를 보존하며, `auto`는 부모의 computed `align-items`를 사용한다.
- `place-items`·`place-self`가 만든 longhand도 이 계약의 같은 typed 값을 사용한다. computed 문자열은 각 node의 `ComputedStyleSnapshot`에 보존한다.
- legacy Flex·Block projection profile에 baseline 값을 새로 허용하지 않는다. 해당 profile에 baseline computed value가 들어오면 `UnsupportedComputedValue { node, property, value }`로 거부한다.
- `align-content:first baseline`은 `LayoutAlignContent::FirstBaseline`으로 보존한다. 현재 성공 범위는 visible descendant가 없고 width·height가 고정된 Flex item뿐이다. 빈 고정 상자의 pinned Chrome geometry만 비교하며 일반 텍스트 content-alignment나 Flex line baseline distribution으로 확대하지 않는다.
- 고정 Chrome 154에서 `align-content:last baseline`은 invalid declaration으로 처리한다. stylesheet와 inline style의 직접 선언 및 `place-content` 성분을 CSS parser 단계에서 무효화해 앞선 cascade 선언을 보존한다. 파서는 comment·string·함수 내부 토큰을 수정하지 않고 중첩 rule 깊이가 64를 넘으면 원문 전체를 보존한다. 이후 Stylo가 이 경계를 넘는 computed 값을 내면 layout projection에서 성공으로 치환하지 않고 거부한다.

## baseline과 line 계산

- 대상은 `horizontal-tb`·LTR의 row 계열 Flex 컨테이너다. 각 줄에서 `align-self:auto`를 포함해 첫 줄 기준과 마지막 줄 기준으로 정렬할 항목을 구분한다. 기준선 정렬을 쓰지 않는 항목은 두 그룹에서 제외한다.
- 비-Flex 빈 item의 first·last baseline은 border-box block-end edge에서 합성한다. padding·border·사용 cross margin은 Taffy의 최종 layout 값에서 가져온다.
- [저장소의 Taffy 0.15.0](../../vendor/taffy/PATCHES.md)이 첫 줄과 마지막 줄의 수치를 구분해 행의 크기와 최종 좌표를 계산한다. Spinon은 지원하는 입력인지 확인하고 같은 그룹의 기준선이 0.001 CSS px 이내로 일치하는지 검사한다. 좌표를 다시 이동하지 않는다.
- Flex item은 computed `order`와 원래 DOM 순서의 안정 정렬을 따른다. line은 Taffy 위치 reset을 기본으로 재구성한다. 같은 main-axis 좌표는 이전 item의 사용 크기·margin과 부모 gap을 함께 보고 판정하며, 음수 main margin처럼 좌표만으로 line 경계를 확정할 수 없는 입력은 `UnsupportedBaseline { node, reason }`으로 실패한다.
- 줄바꿈이 있는 경우 각 줄의 교차 크기, 간격, 늘어난 공간은 Taffy가 한 번만 배분한다. 마지막 줄 정렬은 해당 줄의 끝을 사용하고 `wrap-reverse`에서는 정렬 방향도 반전한다. 중첩 Flex 컨테이너는 양 끝 줄의 기준선을 전파한다.
- column 계열은 horizontal writing mode에서 baseline 축과 cross axis가 다르므로 별도 보정하지 않는다. computed value와 고정 Chrome cross-start fallback geometry만 fixture로 비교한다.
- 가상 요소, 흐름 밖의 항목과 일반 인라인 서식 전체는 이 계약 밖이다. 대체 요소 중 문서에 포함된 PNG의 고유 크기와 정렬은 [기본 HTML 이미지 계약](0081-c04-12-root-html-default-runtime.md)에서 정한다.

### 문단이 있는 항목

기본 HTML에서 `<div style="display:flex;align-items:last baseline"><div style="width:28px;font-size:20px;line-height:24px">H H</div><div style="font-size:40px;line-height:48px">H</div></div>`처럼 항목이 문단을 소유할 수 있다. 가로 쓰기·LTR 행의 첫 줄은 `align-items:baseline` 또는 `first baseline`으로, 마지막 줄은 `last baseline`으로 선택한다. 항목의 `align-self`로 그룹을 바꿀 수 있다.

- Taffy가 정한 항목 너비에서 실제 좌우 테두리와 패딩을 뺀 뒤 해당 폭의 Parley 조판 결과를 쓴다. 첫 줄과 마지막 줄의 기준선에 위 테두리와 패딩을 더한다. 캐시는 한 번의 레이아웃 계산에서 노드와 콘텐츠 폭으로 구분한다. 비어 있거나 접힌 공백만 남아 줄이 없는 항목은 상자 아래쪽을 쓴다.
- 각 Flex 줄에서 그룹별로 기준선 위·아래의 최대 거리를 더한다. 음수 바깥 여백으로 거리가 음수가 될 수 있으므로 합산한 뒤 줄 높이에만 0 하한을 적용한다. 서로 다른 그룹의 길이를 합치지 않는다. 교차축 바깥 여백이 `auto`인 항목은 공유 그룹에서 빠진다. 한 줄의 교차 크기는 각 그룹과 그 외 항목에 필요한 크기를 모두 담도록 정한다.
- 텍스트 엔진이 없으면 `MissingTextLayoutEngine`, 조판 오류는 `TextLayout`, 스냅샷 폭 불일치는 `TextLayoutWidthMismatch`다. 지원하지 않는 기준선 전파와 같은 그룹의 좌표 불일치는 `UnsupportedBaseline`으로 거부한다. 실패한 계산은 완성된 장면으로 게시하지 않는다.
- 문단 안의 인라인 글자와 일반 블록 항목의 여러 줄을 다룬다. 세로 쓰기, RTL 행 및 텍스트가 있는 `align-content:first baseline`은 이 경로에서 지원하지 않는다. 시스템 글꼴의 잉크 외곽은 기기마다 달라질 수 있다. [화면과 조판 근거](evidence/flex-text-baseline/README.md)를 참고한다.

### 중첩 블록의 문단

다음 예제에서 왼쪽 항목은 두 겹의 블록 안에 있는 마지막 줄을 오른쪽 H에 맞춘다. 같은 구조에 `align-items:baseline`을 지정하면 첫 줄에 맞춘다.

```html
<div style="display:flex;align-items:last baseline">
  <div style="width:28px"><div><div style="font-size:20px;line-height:24px">H H</div></div></div>
  <div style="font-size:40px;line-height:48px">H</div>
</div>
```

- 일반 블록 흐름에서는 문단이 있는 첫 자식의 첫 기준선과 마지막 자식의 마지막 기준선을 각 블록의 테두리 상단 기준으로 전달한다. 자식의 배치 좌표에는 이미 패딩과 테두리가 포함된다. 한 항목 안에서 텍스트와 블록이 섞이면 내부에서 생성한 문단도 같은 순서로 처리한다.
- 줄이 없는 일반 블록과 `display:none`은 건너뛴다. 줄을 하나도 찾지 못하면 Flex 항목 자체의 아래쪽 테두리에서 합성한다. 세로 스크롤 컨테이너는 기준선을 테두리 안으로 제한하며 줄이 없으면 그 상자의 아래쪽을 사용한다.
- `align-content:center`로 내용 묶음이 이동하면 두 기준선도 따라간다. `position:relative`의 시각적 이동은 형제의 정렬에 포함하지 않는다. 안쪽 Flex와 Grid의 기준선은 아래의 전파 규칙을 따른다.
- 이 범위는 가로 LTR 일반 블록에 한정한다. [직접 쓴 글자의 익명 Flex 항목](0081-c04-12-root-html-default-runtime.md)은 C10.3.8에서 같은 문단 기준선을 사용한다. 대체 요소 조합, 흐름 밖 위치 지정과의 교차는 별도 범위다. [Chrome 수치와 모바일 화면](evidence/flex-block-baseline/README.md)을 참고한다.

### 중간 블록을 거치는 Flex 기준선

```html
<div style="display:flex;align-items:last baseline">
  <div style="width:64px">
    <div style="display:flex;flex-wrap:wrap;align-items:flex-start">
      <div style="width:36px">H</div><div style="width:36px">H</div>
    </div>
  </div>
  <div style="font-size:40px;line-height:48px">H</div>
</div>
```

이 예제에서 왼쪽의 두 H는 서로 다른 줄에 놓이고, 두 번째 H가 오른쪽 큰 H와 정렬된다. 왼쪽 블록을 112px로 넓히면 두 H가 한 줄에 들어온다.

- 가로 쓰기 LTR에서 블록 안의 Flex도 양 끝 줄에서 기준선을 전달한다. `order`를 적용한 뒤 `wrap-reverse`는 줄의 선택 방향을, `column-reverse`는 세로 항목의 선택 방향을 뒤집는다. 가로 행은 선택한 줄의 해당 기준선 그룹을 우선하고, 없으면 반대 그룹, 둘 다 없으면 가장자리 항목을 쓴다.
- 실제 줄이 없는 일반 Flex는 이웃 문단의 기준선을 가리지 않는다. 세로 스크롤 컨테이너와 기준선이 없는 최종 항목에는 위의 테두리 규칙을 적용한다. 최종 배치의 절대 위치 자식은 줄에 참여하지 않는다. 정적 위치를 계산하는 중간 단계에서는 그 단계의 흐름을 따른다. 절대 위치를 지원하는 크기 조건은 바꾸지 않는다.
- 자식의 두 기준선을 부모보다 먼저 계산한다. 블록과 Flex가 번갈아 나타나도 기준선 검증은 재귀 호출을 쓰지 않는다. 선택된 안쪽 Flex의 RTL 전파, 지원하지 않는 자손이나 일치하지 않는 정렬 그룹은 `UnsupportedBaseline`으로 거부한다. 이 경로는 Android와 iOS 공통이며 글꼴과 배율은 다를 수 있다. [비교 입력과 화면](evidence/flex-nested-baseline/README.md)을 참고한다.

### Flex 항목 안의 Grid 기준선

```html
<div style="display:flex;align-items:last baseline;gap:16px">
  <div style="display:grid;width:148px;grid-template-columns:28px 40px;grid-template-rows:52px;gap:4px">
    <div style="font-size:20px;line-height:24px">H H</div>
    <div style="font-size:20px;line-height:36px">H</div>
  </div>
  <div style="width:52px;font-size:40px;line-height:48px">H</div>
</div>
```

가로 LTR Flex에서 이 예제의 큰 H는 오른쪽 셀의 마지막 줄과 정렬된다. `align-items:baseline`이면 왼쪽 셀의 첫 줄에 맞는다. Grid가 바로 Flex 항목인 경우와 그 사이에 일반 블록이 있는 경우에 적용한다.

- `TaffyLayoutEngine`은 셀 기준선 그룹이 없으면 실제로 항목이 배치된 첫 행의 왼쪽 시작 셀, 마지막 행의 오른쪽 끝 셀을 찾는다. 같은 칸을 공유하면 각각 배치 순서의 처음과 마지막 항목을 사용한다. 비어 있는 트랙, 흐름 밖 항목, `display:none`은 후보에서 제외한다. 항목 위치가 여백으로 이동해도 셀 선택은 바뀌지 않는다.
- 선택한 항목의 첫 줄 또는 마지막 줄을 Grid 좌표로 변환한다. 줄이 없는 셀은 항목의 아래쪽 테두리가 기준이다. 항목이 하나도 없으면 Grid 자체에서 기준선을 내보내지 않는다. 바깥 Flex가 필요할 때 항목 아래쪽에서 합성한다.
- 고정 px 행을 쓰면 높이를 생략할 수 있다. 비율 행과 내용 기반 행, 너비를 생략한 경우는 아래 자동 높이·자동 너비 조건을 따른다. 별도 요소 자식이 없는 블록 셀은 자동 크기와 0 이상의 px 위·아래 여백을 쓸 수 있다. 이 경로에서는 암시적 행과 셀의 좌우 여백을 지원하지 않는다.
- 기준선 전달이 필요한 RTL Grid는 `UnsupportedBaseline` 대상이다. 최종 배치와 기준선 후보가 다르면 잘못된 프레임을 게시하지 않는다. 기본 HTML 입력은 스타일 단계에서 `unsupported_computed_value`로 먼저 거부될 수 있다. 너비 기준이 불분명해 배치가 실패하면 `layout_failed`로 보고한다.
- Android와 iOS는 시스템 글꼴을 사용한다. 절대 위치는 고정 글꼴로, 화면에서는 선택한 줄과 큰 글자의 상대 위치를 비교한다. [입력과 결과](evidence/flex-grid-baseline/README.md)

### Flex 안의 Grid 셀 기준선 정렬

```html
<div style="display:flex;align-items:last baseline;gap:16px">
  <div style="display:grid;align-items:last baseline;width:148px;grid-template-columns:28px 40px;grid-template-rows:62px;gap:4px">
    <div style="font-size:20px;line-height:24px">H H</div>
    <div style="font-size:20px;line-height:36px">H</div>
  </div>
  <div style="width:52px;font-size:40px;line-height:48px">H</div>
</div>
```

위 예제는 첫 셀의 마지막 H와 둘째 셀의 H, 바깥 H의 기준선을 맞춘다. 바깥 정렬을 `flex-start`로 바꿔도 셀끼리의 정렬은 유지한다.

- 고정 행 또는 아래의 비율 행과 내용 기반 행을 쓰는 Grid에서 일반 블록 셀에 적용한다. `align-items`의 `baseline`과 `first baseline`은 첫 줄, `last baseline`은 마지막 줄이다. 셀의 `align-self:auto`는 부모 설정을 따르고, 기준선 값을 지정하면 해당 그룹에 참여한다. `align-self:start`는 그룹에서 빠진다.
- 첫 줄은 셀이 시작하는 행에서 위 여백을 포함한 기준선 중 가장 낮은 위치에 맞춘다. 마지막 줄은 셀이 끝나는 행에서 아래 여백을 포함해 가장 높은 위치에 맞춘다. 고정 행에서 글자가 넘쳐도 셀은 기준선을 유지한다.
- 바깥으로는 첫 점유 행의 첫 그룹과 마지막 점유 행의 마지막 그룹을 우선 전달한다. 같은 행에 반대 그룹만 있으면 그 줄을 전달한다. 여러 행을 차지하는 셀의 그룹은 정렬에 참여하는 행에서만 우선한다.
- Flex 밖 Grid와 가로축 `justify-self:baseline`은 이 경로로 허용하지 않는다. 범위 밖의 HTML은 `unsupported_computed_value`, 지원하지 않는 정렬 대상은 내부 `UnsupportedBaseline` 오류가 될 수 있다. [고정 글꼴 비교와 두 모바일 화면](evidence/flex-grid-groups/README.md)

### Flex 안의 Grid 이미지와 글자 정렬

[예제 HTML](../../tests/fixtures/css/c10/flex-grid-png.html)의 두 번째 행에서 첫 열은 80px이고 PNG 원본은 24 × 16px이다. 이미지 너비를 48px로 지정하면 높이는 32px이다. 아래쪽을 옆 문단의 첫 줄과 바깥 글자에 맞춘다. 세 번째 행은 마지막 줄에 맞춘다.

- 가로 LTR Flex 바로 아래 또는 일반 블록 안에 있는 고정 너비 또는 자동 너비 Grid에 적용한다. 간격은 고정 길이로 정한다. 명시적 행과 열에는 아래 조건에 따라 고정 길이와 비율 단위를 조합할 수 있다. 이미지의 부모는 이 Grid여야 한다.
- 양 축이 `auto`이면 이미지의 자연 크기를 사용한다. 한 축만 고정하면 원본 비율을 유지한다. 두 축을 고정하면 그 상자의 아래 경계가 기준선이다. `object-fit`과 `object-position`은 상자 안의 그림 위치에만 영향을 준다.
- 이미지 입력과 실패 시 동작은 [기본 HTML 계약](0081-c04-12-root-html-default-runtime.md)을 따른다. [Chrome 비교와 두 모바일 화면](evidence/flex-grid-png/README.md)

### Flex 안의 Grid 비율 열

```html
<div style="display:flex;align-items:baseline">
  <div style="display:grid;width:128px;grid-template-columns:96px 1fr;grid-template-rows:80px;gap:8px;align-items:baseline">
    <div>H</div>
    <div style="font-size:20px;line-height:24px">H H</div>
  </div>
  <div>H</div>
</div>
```

- 예제의 둘째 열은 24px이다. Grid 너비를 224px로 늘리면 120px다. 문단의 첫 줄과 마지막 줄은 Flex 배치가 끝난 뒤 각 열에 실제로 할당된 너비를 기준으로 정한다. [비교 입력과 모바일 화면](evidence/flex-grid-columns/README.md)
- `%`는 Grid 콘텐츠 너비를 기준으로 한다. `fr`은 간격과 나머지 열을 뺀 공간을 나누되 글자와 이미지의 최소 크기를 반영한다. 비율의 합이 100%여도 간격 때문에 넘칠 수 있다.
- 글자 칸의 너비가 0이면 문단을 연결할 상자를 유지한다. 그 밖으로 그린 글자까지 상자의 터치 영역을 넓히지 않는다. Grid 셀의 `overflow:hidden`은 `unsupported_computed_value`로 거부한다.
- 자동 반복은 이 정렬 경로에서 제외한다. 높이나 너비를 생략할 때는 아래 자동 높이와 자동 너비 조건을 따른다.

### Flex 안의 Grid 비율 행

```html
<div style="display:flex;align-items:first baseline">
  <div style="display:grid;width:192px;height:104px;gap:8px;grid-template-columns:1fr 24px;grid-template-rows:1fr 1fr;align-items:baseline">
    <div style="height:32px"></div>
    <div style="font-size:20px;line-height:24px">H H</div>
    <div style="font-size:20px;line-height:24px">H</div>
  </div>
  <div>H</div>
</div>
```

- 가로 LTR Flex의 직접 자식 또는 중간 블록 안의 Grid에 너비와 높이를 고정 길이로 지정하면 명시한 행에도 px, %, fr을 쓸 수 있다. 너비만 지정한 경우는 아래의 자동 높이 규칙을 따른다.
- 백분율 행은 Grid 콘텐츠 높이가 기준이다. fr은 간격과 다른 행을 반영하고 각 행에서 정렬에 필요한 최소 높이를 확보한다. 두 행을 같은 비율로 나눠도 첫 행에 두 줄이 들어가면 더 커질 수 있다. [높이별 화면과 수치](evidence/flex-grid-rows/README.md)
- 여러 행을 차지하는 셀은 첫 줄 정렬이면 시작 행에, 마지막 줄 정렬이면 끝 행에 필요한 높이를 반영한다. 셀의 글자와 PNG를 배치할 때도 같은 행을 사용한다.
- 이 정렬을 Flex 밖에 요청한 경우 `align-items:baseline`은 `unsupported_computed_value`로 거부한다. 일반 Grid의 트랙 크기 지원 범위는 별도다.

### Flex 안의 Grid 자동 높이

```html
<div style="display:flex;align-items:last baseline">
  <div style="display:grid;width:192px;gap:8px;grid-template-columns:72px 1fr;grid-template-rows:auto 1fr;align-items:last baseline">
    <div style="height:32px"></div>
    <div style="font-size:20px;line-height:24px">H</div>
    <div style="font-size:20px;line-height:24px">H</div>
  </div>
  <div>H</div>
</div>
```

- 가로 LTR Flex 안에서 고정 또는 자동 너비, 자동 높이, 기본 최소·최대 높이와 종횡비, 고정 간격을 쓴다. 열에는 px, %, fr 및 아래 조건에 맞는 내용 기반 크기를 쓸 수 있다. 명시한 행에는 px, %, fr, `auto`, `min-content`, `max-content`를 쓸 수 있다. 행 방향의 기본 자동 배치 또는 명시한 셀 위치를 사용한다.
- 줄바꿈, 이미지 크기와 기준선에 필요한 공간을 측정한다. 가령 두 행 모두 1fr이면 더 큰 쪽의 높이에 맞춘다. 백분율 행은 내용으로 컨테이너 높이를 구한 뒤 해당 높이를 기준으로 배치한다. 행과 간격의 합이 Grid 밖으로 넘칠 수 있다. 비어 있는 행까지 합친 값이 f32의 유한 범위를 넘으면 `grid-template-rows` 오류를 보고한다.
- 이 경로에서 백분율 행 간격, 높이 제약, 종횡비를 추가하면 `unsupported_computed_value`로 거부할 수 있다. 자동 반복과 암시 행 크기 지정은 이 경로에서 지원하지 않는다.
- [Chrome과 모바일 비교](evidence/flex-grid-intrinsic-rows/README.md)에서 Chrome과 Rust는 고정 글꼴, Android와 iOS는 각 시스템 글꼴로 확인한다.

### Flex 안의 Grid 자동 너비

```html
<div style="display:flex;width:216px;gap:16px;align-items:baseline">
  <div style="display:grid;flex-grow:1;gap:8px;grid-template-columns:50% 1fr;grid-template-rows:1fr;align-items:baseline">
    <div>H</div>
    <div>H</div>
  </div>
  <div style="width:56px">H</div>
</div>
```

- 예제의 Grid는 형제 너비 56px와 간격 16px를 뺀 144px를 쓴다. 첫 열은 72px, 간격은 8px, 둘째 열은 64px다. Flex 너비를 304px로 바꾸면 두 열은 116px와 108px가 된다. `flex-grow`가 없으면 내용이 짧은 Grid는 남는 너비를 전부 차지하지 않는다.
- 가로 LTR Flex 아래에서 `width:auto`와 기본 최소·최대 너비, 종횡비 미지정, 고정 간격, 행 방향의 기본 자동 배치를 사용한다. 열은 px·%·fr 또는 아래 내용 기반 크기로 명시한다. 높이가 고정이면 행은 px·%·fr을 기본으로 쓰고, 자동이면 위 자동 높이 조건을 따른다. `minmax()`와 `fit-content()`를 포함한 행의 조합은 아래의 행 크기 규칙을 따른다.
- 문단이 여러 fr 열에 걸치면 그 문단의 최대 너비를 한 번만 반영한다. 최종 열 너비로 줄을 나누고 기준선을 전달한다. 백분율 열은 실제 Grid 너비를 구한 뒤 검증한다. 빈 열을 포함한 합이 f32의 유한 범위를 넘으면 `grid-template-columns` 오류를 보고한다.
- 이 정렬 경로에서는 백분율 너비와 간격, 최소·최대 너비 지정, 영역 이름을 지정한 배치와 암시 열의 크기 지정은 지원하지 않는다. 범위 밖의 값은 `unsupported_computed_value`로 거부할 수 있다. [Chrome과 모바일 비교](evidence/flex-grid-auto-width/README.md)

### Flex 안의 Grid 내용 기반 열

```html
<div style="display:flex;width:176px;gap:16px;align-items:last baseline">
  <div style="display:grid;flex-grow:1;gap:8px;grid-template-columns:min-content auto;grid-template-rows:auto;align-items:last baseline">
    <div style="width:48px"></div>
    <div style="font-size:20px;line-height:24px">H H H</div>
  </div>
  <div style="width:56px;flex-shrink:0">H</div>
</div>
```

- 예제의 첫 열은 48px다. 둘째 열은 Flex 너비에서 56px와 두 간격, 첫 열을 뺀 48px다. 304px로 넓히면 176px가 된다. 마지막 줄 기준선은 최종 줄바꿈을 반영한다.
- 가로 LTR Flex의 직접 자식 또는 일반 블록 안의 Grid에서 명시 열에 `min-content`, `max-content`, `auto`를 섞을 수 있다. 크기는 각각 줄을 나눌 수 있는 지점 사이의 최소 폭, 줄을 나누지 않은 폭, 내용과 배정 가능한 공간에 따라 정한다. 글자와 정적 PNG를 측정한다.
- Grid 너비와 높이는 고정 px 또는 위 자동 크기 조건을 따른다. 간격은 고정 길이, 자동 배치는 행 방향 기본값을 사용한다. `justify-content:normal`은 남은 공간을 자동 열에 나눠 준다. `start`와 `flex-start`는 늘리지 않는다. Grid의 `space-between`, `space-around`, `space-evenly`는 추가 간격을 1/64 CSS px 단위로 내린 후 반복 적용한다.
- 이 기준선 경로에서는 백분율 간격이나 암시적 행을 요구하는 입력을 지원하지 않는다. 예를 들어 한 열 한 행에 형제 셀 두 개를 넣으면 `unsupported_computed_value`의 속성은 `grid-auto-rows`다. 자동 너비의 최소 너비를 따로 제한하면 정렬이 거부될 수 있다.
- 시스템 글꼴별 글자 폭 차이로 같은 열에서 줄 수가 달라질 수 있다. 두 플랫폼 모두 실제 줄바꿈에 맞춰 정렬한다. [화면과 실행 근거](evidence/flex-grid-intrinsic-columns/README.md)

### Flex 안의 Grid 열 상한

```html
<div style="display:flex;width:176px;gap:16px;align-items:last baseline">
  <div style="display:grid;flex-grow:1;gap:8px;grid-template-columns:fit-content(12px) fit-content(40%);grid-template-rows:auto;align-items:last baseline">
    <div style="width:48px"></div>
    <div style="font-size:20px;line-height:24px">H H H</div>
  </div>
  <div style="width:56px;flex-shrink:0">H</div>
</div>
```

- 위 내용 기반 열과 같은 배치 조건에서 명시 열에 `fit-content()`를 쓴다. 상한으로 유한한 음수 아닌 px 길이와 백분율을 받는다. 한 줄 폭과 상한 중 작은 값까지 늘어나며, 항목의 자동 최소 너비가 상한보다 크면 최소 너비를 유지한다. 사용할 공간이 작으면 상한까지 늘어나지 않을 수 있다.
- 첫 열에는 48px가 필요하므로 12px까지 줄지 않는다. 둘째 열의 상한은 Grid 내부 너비의 40%다. Ahem 예제에서 Flex 너비 176px일 때 Grid는 104px이고 상한은 41.59375px다. 304px로 늘리면 각각 232px와 92.796875px가 된다. 상한까지 자라지 않아 남는 공간이 있어도 옆 Flex 항목은 Grid 상자 밖에 놓인다.
- 열에 반복 적용되는 상한을 1/64 CSS px 단위로 내린다. 문단 줄바꿈은 한 단위 차이로 글자가 다음 줄에 밀리지 않도록 판단한다. 실제 상자 너비나 측정 키는 바꾸지 않는다.
- 예컨대 `width:1024px;grid-template-columns:20px fit-content(1e38%)`는 상한이 유한한 픽셀 범위를 벗어나므로 `unsupported_computed_value`의 속성은 `grid-template-columns`다. 자동 너비일 때는 실제 너비가 나온 뒤 검사한다. 이 경로에서는 암시적 행 크기 지정을 지원하지 않는다.
- 시스템 글꼴의 한 줄 폭이 상한보다 작으면 Chrome의 고정 글꼴보다 적은 줄이 생긴다. [비교 화면과 재현 방법](evidence/flex-grid-fit-columns/README.md)

### Flex 안의 Grid 열 하한과 상한

```html
<div style="display:flex;width:176px;gap:16px;align-items:last baseline">
  <div style="display:grid;flex-grow:1;gap:8px;grid-template-columns:minmax(auto, 48px) minmax(25%, 1fr);grid-template-rows:auto;align-items:last baseline">
    <div style="width:48px"></div>
    <div style="font-size:20px;line-height:24px">H H H</div>
  </div>
  <div style="width:56px;flex-shrink:0">H</div>
</div>
```

- 앞의 내용 기반 열과 같은 배치 조건에서 `minmax(하한, 상한)`을 명시 열에 쓴다. 하한과 상한은 유한한 음수 아닌 px·백분율 또는 `auto`, `min-content`, `max-content`다. 상한에는 `fr`도 쓸 수 있다. 고정 상한이 하한보다 작으면 하한이 우선한다. 예를 들어 `minmax(32px, 20px)`는 32px 열을 만든다. `auto` 상한은 기본 가로 정렬에서 남는 공간을 나눠 받는다.
- 예제에서 첫 열은 48px이다. Flex 너비 176px에서 항목 사이 16px와 옆 항목 56px를 뺀 Grid 너비는 104px다. 둘째 열은 26px 하한을 충족하고 48px를 받는다. Flex 너비가 304px이면 Grid는 232px, 둘째 열은 176px가 된다. 문단의 실제 줄 수는 사용한 글꼴에 따라 달라진다.
- 너비가 아직 정해지지 않은 `minmax(%, fr)` 열에서는 내용의 최소 너비를 고려한 뒤 정해진 기준으로 비율을 계산한다. 여러 유연한 열에 걸친 문단의 최대 너비를 최소 너비에 중복해서 더하지 않는다.
- `width:1024px;grid-template-columns:20px minmax(0px, 1e38%)` 같은 범위 초과 입력은 `unsupported_computed_value`와 `grid-template-columns`로 보고하고 결과를 게시하지 않는다. 자동 너비에서의 비율은 너비를 측정한 뒤 검사한다. 측정 중 텍스트 너비가 먼저 유한 범위를 벗어나면 `layout_failed`로 종료한다. 이 경로에서는 최소·최대 크기 안의 `calc()`와 암시 트랙을 지원하지 않는다. [비교 화면과 재현 방법](evidence/flex-grid-minmax-columns/README.md)

### Flex 안의 Grid 행 하한과 상한

```html
<div style="display:flex;width:176px;gap:16px;align-items:last baseline">
  <div style="display:grid;height:128px;gap:8px;grid-template-columns:48px minmax(0px,1fr);grid-template-rows:minmax(auto,1fr) minmax(auto,1fr);align-items:last baseline">
    <div style="width:48px;height:32px"></div>
    <div style="font-size:20px;line-height:24px">H H H</div>
    <div style="width:24px;height:16px"></div>
    <div style="font-size:20px;line-height:24px">H</div>
  </div>
  <div style="width:56px;flex-shrink:0">H</div>
</div>
```

- 가로 LTR Flex 안에서 명시한 Grid 행의 `minmax(하한, 상한)`은 열과 같은 유한한 px·백분율·내용 크기·자동 크기를 받는다. `fr`은 상한에만 쓴다. Grid 높이는 고정 길이 또는 기본 자동 높이로 둔다. 고정 높이에서 `minmax()`와 함께 명시한 `auto`, `min-content`, `max-content` 행도 계산한다.
- 높이 128px 중 간격 8px를 빼면 120px가 남는다. [고정 입력](../../tests/fixtures/css/c10/flex-grid-minmax-rows.html)의 셋째 예제는 Ahem 세 줄을 담는 첫 행이 72px를 받아 둘째 행에 48px가 남는다. 너비를 늘려 한 줄이 되면 두 행이 60px씩 나눠 갖는다. 시스템 글꼴에서는 같은 글이 두 줄에 들어가 두 너비 모두 두 행이 같은 높이가 된다.
- `minmax(88px, 32px)`는 88px다. 백분율의 기준은 Grid 콘텐츠 높이다. 자동 높이를 구할 때 아직 기준을 모르는 비율 하한은 내용의 최소 높이를 고려한다. 여러 유연한 행을 차지하는 문단의 높이는 한 번만 분배한다.
- 자동 하한을 계산할 때 글과 그림을 맞추는 기준선 보정량을 포함해 고정 상한을 적용한다. 상한보다 내용이 크면 글이 셀 밖에 그려질 수 있다. 행이 작아도 기준선 보정량 자체를 없애지 않는다.
- 예를 들어 `height:1024px;grid-template-rows:20px minmax(0px, 1e38%)`는 유한 범위를 벗어나 `unsupported_computed_value`와 속성 `grid-template-rows`를 보고하고 결과를 게시하지 않는다. 암시 트랙과 백분율 행 간격은 이 경로의 지원 대상에서 제외한다. [비교 화면과 재현 방법](evidence/flex-grid-minmax-rows/README.md)

### Flex 안의 Grid 행의 내용 크기 상한

```html
<div style="display:flex;width:176px;gap:16px;align-items:first baseline">
  <div style="display:grid;gap:8px;grid-template-columns:48px 1fr;grid-template-rows:fit-content(58.5px) 1fr;align-items:first baseline">
    <div style="width:48px;height:32px"></div>
    <div style="min-height:0;font-size:20px;line-height:24px">H H H H</div>
    <div style="font-size:20px;line-height:24px">H</div>
    <div style="font-size:20px;line-height:24px">H</div>
  </div>
  <div style="width:56px;flex-shrink:0">H</div>
</div>
```

- 가로 LTR Flex의 직접 자식 또는 중간 블록 안에 놓인 Grid의 명시 행에 `fit-content(길이 또는 백분율)`를 쓴다. 음수가 아닌 유한한 px와 백분율을 받는다. 자동 또는 고정 높이에서 행 방향 기본 배치와 고정 간격을 사용한다. 열의 `fit-content()`, 다른 행의 고정·내용·비율 크기와 `minmax()`를 함께 쓸 수 있다.
- 상한은 자동 최소 높이를 없애지 않는다. 별도 요소 자식과 지정한 종횡비가 없고 너비와 높이가 자동 또는 고정인 셀에는 `min-height:0`으로 자동 최소 높이를 해제할 수 있다. 행이 짧아져도 글자나 그림을 축소하지 않으므로 내용이 셀을 넘을 수 있다. 첫 줄 또는 마지막 줄의 기준선은 옆 항목과 맞춘다.
- 위 구조에서 왼쪽에 높이 32px 그림을 둔 [비교 입력](../../tests/fixtures/css/references/flex-grid-fit-rows.json) 1084는 Ahem 네 줄을 그대로 그리며 첫 행 높이는 58.5px다. 같은 입력에서 자동 최소 높이를 사용한 228은 내용과 기준선 보정량이 요구하는 110px를 유지한다. 여러 행에 걸친 문단은 각 행에 남은 공간과 상한을 함께 고려한다.
- 백분율 기준은 Grid의 콘텐츠 높이다. 자동 높이에서 기준이 정해지기 전에는 비율 상한을 적용하지 않는다. `height:1024px;grid-template-rows:20px fit-content(1e38%)`처럼 계산한 상한이 유한 범위를 넘으면 `unsupported_computed_value`와 속성 `grid-template-rows`를 보고하고 결과를 게시하지 않는다. 이 경로에서는 암시 행, 백분율 간격과 `fit-content(calc(...))`를 지원하지 않는다.
- [플랫폼별 비교](evidence/flex-grid-fit-rows/README.md)에서 Chrome은 Ahem을, Android와 iOS는 시스템 글꼴을 사용했다. 글자 폭과 기준선 위치에 따라 줄 수와 행 높이가 달라질 수 있다.

## 기존 빈 상자의 비교 범위와 실행 근거

- 고정 Google Chrome `154.0.8037.98`에서 18개 case·73개 node를 DPR 1·2로 관찰했다. Rust 통합 비교는 여섯 runtime profile 각각에서 computed `align-items`·`align-self`·`align-content`와 각 node의 `x`·`y`·`width`·`height`를 비교하며 frame 허용 오차는 필드마다 `0.5 CSS px`다.
- WPT revision과 mapped subset은 [fixture inventory](../../tests/fixtures/css/c10/flex-baseline-inventory.json)에 고정했다. WPT 원본 suite는 실행하지 않았다. 텍스트 baseline WPT는 C15 선행 범위라 제외했다.
- Android SM-S731N 실기기와 iPhone 17 Pro / iOS 26.2 Simulator에서 12-node V8 → Stylo → Taffy → WGPU smoke를 실행했다. 이 플랫폼 실행은 18-case 전체 행렬이 아니라 실제 runtime 호출·frame report·scene 제출 확인이다.
- 전체 증거와 명시적 미검증 경계는 [구현 검토 및 실행 결과](./evidence/c10-3-4-baseline-implementation-review-2026-10-11.md)에 기록한다.

## 근거

- [구현 계획 C10.3.4](../../plan/c10-3-flex-order-alignment.md#c1034--범위와-baseline-모델)
- [공식 상태 대장](../STATUS.md)
- [Chromium fixture](../../tests/fixtures/css/c10/flex-baseline.html) · [inventory](../../tests/fixtures/css/c10/flex-baseline-inventory.json) · [reference](../../tests/fixtures/css/references/c10-3-4-flex-baseline-v1.json)
- [Android·iOS runtime evidence](./evidence/c10-3-4-baseline-runtime-2026-10-11/)
