# C23.4 · 도형으로 자른 상자

2026-12-27에 [12개 견본](../../../../tests/fixtures/css/c23/root-html-clip-path.html)을 Chrome 159와 두 모바일 앱에서 열었다. [V8 스크립트](../../../../tests/fixtures/css/c23/root-html-clip-path-update.js)로 본문의 클래스를 바꾸면 각 도형의 크기와 위치가 바뀐다. 상자 43개의 위치와 크기는 유지된다.

| 실행 환경 | 처음 | 변경 후 | Chrome과 대조한 점 |
| --- | --- | --- | --- |
| Android API 37 ARM64 에뮬레이터, GL과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) | 677 + 652 |
| iPhone 17 Pro iOS 26.2 시뮬레이터, Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) | 677 + 652 |

## 비교 방법

1. [계획](../../../../plan/c23-4-root-html-clip-path.md)에 따라 도형마다 9열 7행을 읽었다. 각 지점에서 가로와 세로로 앞뒤 2px 안의 25개 정수 좌표가 모두 같은 요소를 가리킬 때만 비교했다. [Chrome 기준](../../../../tests/fixtures/css/references/root-html-clip-path.json)에 제외한 점은 `-`로 표시했다. 1,512점 중 183점을 제외했다.
2. 바깥 상자, 안쪽 상자, 자식의 색을 서로 다르게 정했다. Chrome에서 픽셀과 입력 대상이 같은 요소를 가리키는지 먼저 확인했다. Rust에서 그리기 명령을 합성한 색과 같은 위치에서 입력을 받는 요소를 대조했다. 별도 문서에서는 절대 위치와 고정 위치 자손이 도형에 잘리되 원래 위치를 유지하는지 확인했다.
3. 두 앱에서는 기본 스크립트로 연 상태와 그 끝에 변경 스크립트를 더한 상태를 각각 빌드했다. 설치한 APK 또는 실행 파일, HTML, 스크립트 원본과 번들 및 화면의 SHA-256을 남겼다. 두 환경 모두 문서와 그리기 트리 버전은 2에서 3으로 바뀌고 상자 43개와 글 1개가 표시됐다.
4. CSS 좌표에 기기 배율을 곱한 다음 화면 위쪽 여백을 더해 PNG에서 RGB를 읽었다. 채널 허용 차이는 3이고, 두 환경의 두 상태에서 관찰한 최대 차이는 0이었다. 실기기, 모바일 터치, 가장자리의 색과 입력은 이 비교에 포함하지 않았다.

## 발견한 차이

너비가 0인 도형이 화면에 그려지지 않아도 경계에 걸친 1픽셀은 안쪽 요소의 입력으로 잡혔다. 처음 10번째 견본의 (53, 301)에서 Chrome은 `aside`, Rust는 `article`을 선택했다. 입력 영역의 교차를 검사하기 전에 도형이 비었는지 확인하도록 바꾸고, 너비와 높이가 각각 0인 경우와 둘 다 0인 경우를 검사했다.

## 다시 검사하기

첫 명령은 Chrome 159와 `agent-browser`를 사용한다. 두 번째 명령은 저장한 앱 화면과 실행 기록을 읽는다.

```sh
node tools/css-reference/verify-root-html-clip-path.mjs
node --test tools/css-reference/root-html-clip-path.test.mjs
cargo test --locked -p spinon-runtime --lib -- flex_tests::clip_path::
cargo test --locked -p spinon-render --lib -- empty_clip_never_catches
```

[검사 기록](checks.log) · [계약 0081](../../0081-c04-12-root-html-default-runtime.md#도형으로-자른-상자)
