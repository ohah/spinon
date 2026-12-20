# 인라인 문단의 내재 너비

[계획](../../../../plan/c14-12-inline-intrinsic-width.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#인라인-문단의-내재-너비) · [검사 기록](checks.log)

첫 버튼에서 붉은 두 글자만 12px에서 20px로 키웠다. 세 환경 모두 버튼이 넓어지는 만큼 주황 표식이 오른쪽으로 옮겨 갔다. 아래 표에서 너비와 높이는 테두리를 포함하고 표식의 위치는 화면 왼쪽을 기준으로 한다.

![두 글자의 크기를 바꾸기 전과 후의 Chrome, Android, iOS 화면](compare.png)

| 환경과 단위 | 버튼 너비 | 버튼 높이 | 표식 왼쪽 | 다음 행의 시작점 변화 |
| --- | ---: | ---: | ---: | ---: |
| Chrome 159 · CSS px | 108 → 124 | 37 → 37 | 136 → 152 | 0 |
| Android API 37 · 물리 픽셀 | 197 → 227 | 97 → 100 | 271 → 301 | 아래로 2 |
| iOS 26.2 · 물리 픽셀 | 229 → 264 | 111 → 111 | 313 → 348 | 0 |

- Chrome에서 영문은 고정폭 네모인 Ahem, 한글은 Noto Sans KR이다. Android는 2.625배, iOS는 3배로 시스템 글꼴을 그렸다. Android에서 첫 행의 높이는 3픽셀 늘었고 다음 행의 시작점은 2픽셀 내려갔다. 두 변화량의 차이는 허용한 1물리 픽셀이다.
- 둘째 행은 한 단어를 나눈 경우와 원문을 나란히 표시한다. 두 상자 모두 세 줄이며 너비가 같다. 셋째 행과 넷째 행도 너비가 같다. 같은 글꼴로 조판한 셋째 행에서 가운데 두 글자만 붉게 그려졌다. 다섯째 행의 폭은 96 CSS px이고 글꼴에 따라 두 줄 또는 세 줄이다. 여섯째 행의 숨긴 내용은 너비에 포함되지 않는다.
- [HTML](../../../../tests/fixtures/css/c14/inline-intrinsic-width.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c14/inline-intrinsic-width-update.js)로 첫 `span`의 스타일을 바꾼다. 변경 전과 후는 각각 설치해 실행했다. 문서와 렌더 트리의 리비전은 각각 2와 3이다. 두 상태 모두 상자 29개와 텍스트 12개를 제출했다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

## 비교와 재현

1. 저장소 루트에서 `node tools/css-reference/verify-inline-intrinsic-width.mjs`를 실행하면 Chrome으로 [두 상태의 상자 26개](../../../../tests/fixtures/css/references/inline-intrinsic-width.json)와 [너비와 줄 배치 1,536개](../../../../tests/fixtures/css/references/inline-intrinsic-width-cases.json)를 다시 측정한다. 블록과 버튼 2종, 배치 6종, 너비 키워드 4종, 부모 너비 4종, 인라인 구성 8종의 조합이다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::inline_width`로 [런타임 검사](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/inline_width.rs)를 실행한다. 변경 전에는 32개씩 묶은 48개 그룹 중 36개 그룹에서 내재 너비를 거절했고, 나머지 384개 중 16개에서 크기가 달랐다. 변경 후에는 같은 글꼴을 쓴 Chrome과 0.5 CSS px 이내에서 일치했다. 줄 수와 상자의 터치 대상도 비교했다. 한 글리프에 서로 다른 색이 필요한 경우와 한 문단으로 처리할 수 없는 내용은 거절한다.
3. `node --test tools/css-reference/inline-intrinsic-width.test.mjs`로 [원본 화면과 제출 기록](../../../../tools/css-reference/inline-intrinsic-width.test.mjs)을 검사한다. 이전 화면 재사용, 두 번째 강조 글자의 색 누락, 좌표 원점 변경, 중복 조건, 번들과 리비전 불일치를 별도 사본에 주입해 검사가 실패하는지 확인했다.

모바일에서는 위 비교 화면을 실행했다. 1,536개 조합은 고정 글꼴을 쓰는 호스트 런타임에서 검사했다. 실기기와 하드웨어 GPU 성능, 블록과 인라인을 섞은 문단, 폼 컨트롤의 기본 외형, 내재 높이는 이번 범위에 포함하지 않았다. Android 빌드에서 SDK XML 및 compile SDK 버전 경고가, iOS 빌드에서 Metal 레이어 심벌 및 디버그 맵 중복 경고가 남았다.
