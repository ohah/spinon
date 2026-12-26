# 목록의 표시

[계획](../../../../plan/c25-1-root-html-lists.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#목록) · [검사 기록](checks.log)

`<ul>`, `<ol>`, `<li>`를 그대로 쓰면 점과 번호가 붙는다. 겹친 목록은 깊이에 따라 점의 모양이 달라진다. V8 코드로 `start`를 바꾸면 번호만 바뀌고 글과 상자는 움직이지 않는다.

![번호를 바꾸기 전과 후의 Chrome과 Android, iOS 화면](compare.png)

구현 전에는 이 문서의 화면 전체가 오류로 끝났다.

| 비교 | 조건 | 같음 |
| --- | ---: | ---: |
| 목록 85개에서 표시가 보여 주는 글 | 775 | 775 |
| 표시의 자리와 색, 자르기, 빈 항목의 높이 | 44 | 44 |

- 표시의 글은 Chrome의 접근성 정보에서 읽었다. `start`, `reversed`, `value`, `type`, 겹친 목록과 숨긴 항목을 섞었다.
- Android 화면에서 점의 크기와 가로 자리, 같은 줄의 글과의 간격이 같은 배율로 띄운 Chrome과 픽셀까지 같다. 번호를 바꾼 전후의 화면은 번호가 있는 자리에서만 다르다.
- [HTML](../../../../tests/fixtures/css/c25/root-html-lists.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c25/root-html-lists-update.js)로 번호를 바꾼다. Android에서 변경 전과 후를 각각 설치해 실행했다. 두 상태 모두 상자 24개, 텍스트 21개를 제출했다. 텍스트 가운데 10개가 표시다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · 배율 3 · iOS의 글꼴 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Chrome 159 · 배율 2.625 | [화면](chrome-initial-2.625.png) | [화면](chrome-changed-2.625.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

iOS 화면은 2026-12-26에 iPhone 17 Pro 시뮬레이터(iOS 26.2)에서 확인했다. 배율 3의 Chrome은 [앱과 같은 글꼴](../../../../tools/css-reference/shoot-ios-fonts.mjs)로 배치했고, 글자의 자리는 Android와 같은 기준으로 뺐다.

## 비교와 재현

1. `node tools/css-reference/verify-list-markers.mjs`는 Chrome에서 표시의 글과 픽셀을 다시 읽는다. 조건은 [생성기](../../../../tools/css-reference/list-samples.mjs)로 만든다. `node tools/css-reference/verify-root-html-lists.mjs`는 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-lists.json)를 다시 잰다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::lists`는 [표시의 글과 장면의 픽셀](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/lists.rs), 입력을 받는 영역, 받지 않는 표시를 확인한다.
3. `node --test tools/css-reference/root-html-lists.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-lists.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙 열여섯 가지를 하나씩 틀리게 바꾸면 모두 하나 이상의 검사가 실패한다.

## 남은 차이

- 항목 안의 첫 블록이 항목보다 작은 글꼴이나 줄 높이를 쓰면 Chrome은 표시의 기준선에 맞춰 그 블록을 조금 내린다. Spinon은 블록을 그대로 두고 표시를 맞춘다.
- 이 화면을 찍을 때는 글줄이 Chrome보다 1~2픽셀 위에 놓였다. 표시는 같은 줄의 글과 함께 놓이므로 둘의 간격은 같다. 글줄의 자리는 [기기의 픽셀에 맞춘 글줄](../root-html-device-lines/README.md)에서 고쳤다.
- 숫자의 너비를 똑같이 맞추는 `tabular-nums`를 표시에 적용하지 않는다. Android의 기본 글꼴은 원래 숫자의 너비가 같다.
- `list-style-position:inside`, `list-style-image`, `symbols()`, `::marker`, 한글과 한자를 비롯한 다른 번호 이름은 지원하지 않는다. 실기기와 하드웨어 GPU에서는 확인하지 않았다.
