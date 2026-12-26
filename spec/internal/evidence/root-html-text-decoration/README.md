# 글자에 긋는 선

[계획](../../../../plan/c16-4-root-html-text-decoration.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#글자에-긋는-선) · [선의 자리](../../0070-c15-1-inline-text-layout.md#글자에-긋는-선) · [검사 기록](checks.log)

제목에는 윗줄과 밑줄을 두 줄씩, 할인하기 전의 가격에는 취소선을, 장소에는 밑줄을 긋는다. V8 코드로 장소의 밑줄을 5px로 굵게 하고 색을 바꾸면 글자의 자리는 그대로이고 `g`와 `p` 옆의 틈이 넓어진다.

![장소의 밑줄을 굵게 하기 전과 후의 Chrome, Android, iOS 화면](compare.png)

구현 전에는 `text-decoration`을 쓰거나 `u`, `s`가 있으면 화면 전체가 오류로 끝났다. 구현 후에는 비교 조건 1,445개에서 선이 덮는 영역이 모두 Chrome과 같다. 가장자리 82,762개 가운데 1,599개(1.9%)는 틈의 끝이 반 픽셀 근처에 있어 옆 픽셀로 반올림됐다.

- 모바일 화면에서는 선의 두께를 픽셀로 쟀다. 20px 글자의 선은 배율이 2.625인 Android에서 5픽셀, 배율이 3인 iOS에서 6픽셀이다. 30px 제목의 선은 7픽셀과 9픽셀이다. 5px로 지정한 밑줄은 13픽셀과 15픽셀이다.
- 제목의 두 줄은 두께보다 1픽셀 더 떨어져 있고 네 줄의 양 끝이 모두 같다. 취소선은 글자 위에, 밑줄은 글자 밑에 놓인다. 밑줄 위에 그려진 한글의 획이 선을 가리는 것도 Chrome과 같다.
- 밑줄을 바꾸기 전과 후의 화면에서 선이 지나가지 않는 줄의 픽셀은 모두 같다.
- [HTML](../../../../tests/fixtures/css/c15/root-html-text-decoration.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c15/root-html-text-decoration-update.js)로 밑줄을 바꾼다. 변경 전과 후는 각각 설치해 실행했다. 두 상태 모두 상자 7개와 텍스트 4개를 제출했다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 · Roboto와 Noto Sans KR, 배율 3 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

## 비교와 재현

1. `node tools/css-reference/verify-root-html-text-decoration.mjs`는 Chrome으로 [두 상태의 상자](../../../../tests/fixtures/css/references/root-html-text-decoration.json)와 [선이 덮는 픽셀](../../../../tests/fixtures/css/references/text-decoration-lines-cases.json)을 다시 읽는다. 글자를 투명하게 하고 선만 검게 그린 화면에서 어두운 구간을 찾는다. 조건은 [시드가 고정된 생성기](../../../../tools/css-reference/text-decoration-samples.mjs)로 만들어 실행할 때마다 같다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::text_decorations`로 [호스트 비교](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/text_decorations.rs)를 실행한다. 선이 덮는 영역과 그리는 순서, 요소의 기본 선, 받지 않는 값도 확인한다. 1픽셀보다 넓게 다르거나, 반올림으로 다른 가장자리가 2.5%를 넘으면 실패한다. 두 틈 사이에 남은 2픽셀 이하의 조각은 양 끝이 함께 반올림될 수 있어 반올림으로 센다.
3. `cargo test --locked -p spinon-text-layout --lib -- decorations`는 배율이 3인 Chrome에서 잰 선의 자리와 두께 32개를 비교한다.
4. `node --test tools/css-reference/root-html-text-decoration.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-text-decoration.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 바뀌거나 지워진 조건을 별도 사본에 주입해 검사가 실패하는지 확인했다.

규칙 스무 가지를 하나씩 틀리게 바꾸면 모두 하나 이상의 검사가 실패한다.

[`br`을 구현하면서](../root-html-line-break/README.md) 줄바꿈을 사이에 둔 글 170개를 비교에 더했다. 지금은 조건 1,615개에서 선이 덮는 영역이 모두 Chrome과 같다. 그때 `pre-wrap`과 `break-spaces`에서 줄의 처음에 있는 공백의 밑줄이 뒤에 오는 `j`나 `g` 때문에 끊기던 오류도 고쳤다.

## 남은 차이

- 틈의 끝은 계산 오차 때문에 1픽셀까지 다를 수 있다.
- 이 화면을 찍을 때는 픽셀 사이에 있는 선의 양 끝을 가까운 픽셀에 맞췄다. [C22.8](../root-html-background-clip-text/README.md#함께-바꾼-것)부터는 Chrome처럼 걸친 만큼 옅게 칠한다.
- 오른쪽에서 시작하는 문단에서 문장 부호가 요소의 끝에 오면 요소가 둘로 나뉜다. Chrome은 이때 한쪽 조각의 밑줄을 다른 높이에 긋는 경우가 있다. Spinon은 한 높이에 긋는다. 이런 조건은 비교에서 뺐다.
- 이 화면을 찍을 때는 배율이 1보다 큰 화면에서 줄과 선이 함께 1 CSS px 안에서 달랐다. [기기의 픽셀에 맞춘 글줄](../root-html-device-lines/README.md)에서 고쳤다.

점선과 물결선, `text-underline-offset`, 링크의 기본 밑줄은 지원하지 않는다. 실기기와 하드웨어 GPU는 이번 범위에 포함하지 않았다.
