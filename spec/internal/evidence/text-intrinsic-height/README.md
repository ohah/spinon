# 문단과 버튼의 내재 높이

[계획](../../../../plan/c14-13-text-intrinsic-height.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#문단과-버튼의-내재-높이) · [검사 기록](checks.log)

첫 버튼의 높이 키워드는 그대로 두고 너비만 `min-content`에서 `max-content`로 바꿨다. 세 환경 모두 글자가 세 줄에서 한 줄로 줄고, 줄어든 두 줄(48 CSS px)만큼 다음 행이 올라갔다. 아래 표의 크기는 테두리를 포함한다.

![첫 버튼의 너비를 넓히기 전과 후의 Chrome, Android, iOS 화면](compare.png)

| 환경과 단위 | 첫 버튼 너비 | 첫 버튼 높이 | 다음 행의 이동 | 셋째 행 버튼 높이 (내재) | 넷째 행 블록 높이 (자동) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Chrome 159 · CSS px | 68 → 164 | 84 → 36 | 위로 48 | 36 | 72 |
| Android API 37 · 물리 픽셀 | 142 → 282 | 220 → 94 | 위로 126 | 94 | 189 |
| iOS 26.2 · 물리 픽셀 | 164 → 329 | 252 → 108 | 위로 144 | 108 | 216 |

- 셋째 행과 넷째 행에는 모두 높이 72 CSS px인 표식과 늘림 정렬이 있다. 높이 키워드를 둔 버튼은 한 줄 높이를 지키고, 자동 높이인 블록만 표식만큼 늘어난다.
- Chrome에서 영문은 고정폭 네모인 Ahem, 한글은 Noto Sans KR이다. Android는 2.625배, iOS는 3배로 시스템 글꼴을 그렸으므로 버튼의 너비가 다르다. 다섯째 행의 폭은 96 CSS px이며 Chrome에서는 세 줄, 모바일에서는 두 줄이다.
- [HTML](../../../../tests/fixtures/css/c14/text-intrinsic-height.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c14/text-intrinsic-height-update.js)로 첫 버튼의 스타일을 바꾼다. 변경 전과 후는 각각 설치해 실행했다. 문서와 렌더 트리의 리비전은 각각 2와 3이다. 두 상태 모두 상자 29개와 텍스트 12개를 제출했다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

## 비교와 재현

1. 저장소 루트에서 `node tools/css-reference/verify-text-intrinsic-height.mjs`를 실행하면 Chrome으로 [두 상태의 상자 26개](../../../../tests/fixtures/css/references/text-intrinsic-height.json)와 [크기와 줄 배치 1,632개](../../../../tests/fixtures/css/references/text-intrinsic-height-cases.json)를 다시 측정한다. 블록과 버튼 2종, 배치 6종, 너비 키워드 4종, 높이 4종, 부모 너비 4종, 문단 구성 2종의 조합 1,536개와 크기 제한·세로 Flex 경계 조건 96개다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::intrinsic_height`로 [런타임 검사](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/intrinsic_height.rs)를 실행한다. 변경 전에는 높이 키워드를 거절해 화면 비교와 조건 비교가 모두 실패했다. 변경 후에는 같은 글꼴을 쓴 Chrome과 0.5 CSS px 이내에서 일치했다. 줄 수와 상자의 터치 대상도 비교했다. 높이 키워드를 `auto`로 바꿔 넣으면 셋째 행의 버튼이 72px로 늘어나 검사가 실패한다.
3. `node --test tools/css-reference/text-intrinsic-height.test.mjs`로 [원본 화면과 제출 기록](../../../../tools/css-reference/text-intrinsic-height.test.mjs)을 검사한다. 이전 화면 재사용, 좌표 원점 변경, 번들과 리비전 불일치, 중복 조건, 늘어난 버튼 높이를 별도 사본에 주입해 검사가 실패하는지 확인했다.

모바일에서는 위 비교 화면을 실행했다. 1,632개 조건은 고정 글꼴을 쓰는 호스트 런타임에서 검사했다. 실기기와 하드웨어 GPU, 모바일 화면의 실제 터치 입력, 블록과 인라인을 섞은 문단, 폼 컨트롤의 기본 외형은 이번 범위에 포함하지 않았다.
