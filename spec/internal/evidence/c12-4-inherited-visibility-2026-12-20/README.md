# C12.4 · 가시성을 상속한 자손과 다시 보인 자손

[계획](../../../../plan/c12-4-inherited-visibility.md) · [내부 계약](../../0058-c12-4-stacking-context.md) · [입력](../../../../tests/fixtures/css/c12/inherited-visibility.json) · [Chrome 기준](../../../../tests/fixtures/css/references/c12-4-inherited-visibility.json) · [측정값](summary.json) · [검사한 소스 해시](source.sha256)

숨긴 부모의 프레임과 쌓임 맥락은 유지된다. 부모의 가시성을 상속한 파란 자식은 그려지지 않는다. `visible`인 청록색 자식은 다시 보이고 오른쪽에서는 부모 밖의 노란 상자에 가려진다.

| Chrome 157 | Android AVD PixelCopy | iPhone 17 Pro 시뮬레이터 |
| --- | --- | --- |
| [![Chrome 기준](chrome.png)](chrome.png) | [![Android 표면](android.png)](android.png) | [![iOS 화면](ios.png)](ios.png) |

| 표본과 검사 경로 | Chrome | Android API 37 | iOS 26.2 |
| --- | --- | --- | --- |
| (75, 45) | #00bbaa | #00bbaa | #00bbaa |
| (120, 45) | #ffcc00 | #ffcc00 | 픽셀 미측정 |
| 추가 상속 장면 | div 5개 | 프레임 7개, 페인트 5개 | 프레임 7개, 페인트 5개 |
| 기존 26개 장면 | 고정 기준 | 22개 표시, 4개 예상 거부 | 22개 표시, 4개 예상 거부 |

- 추가 장면의 프레임 수와 페인트 수에는 루트와 컨테이너가 포함된다. Android는 [PixelCopy 표본](android.log), iOS는 캡처 이미지와 별도로 [Metal 표면 읽기](ios.log)에서 채널 값을 확인했다. Android 24개 장면 26점과 iOS 11점의 픽셀이 일치했다. 추가 두 장면은 기존 26개 기하 비교에 합산하지 않았다.
- [Android 행렬](android-matrix.log)과 [iOS 행렬](ios-matrix.json)은 각각 좌표 비교 66개 노드, 입력 판정 21건, 최대 좌표 오차 0 CSS px다. 추가 상속 장면은 Chrome과 Rust 스냅샷의 입력 대상을 비교했다. 모바일에서 손가락으로 터치한 기록은 없다.
- 같은 호스트에서 `visibility:collapse` 자식을 거부하고 직전 장면의 문서 리비전을 유지했다. 자식을 제거한 뒤 더 높은 리비전으로 복구했다. 정상 요소 자식은 더 이상 실패 입력으로 사용하지 않는다.
- Chrome과 Rust에서 부모 수준 2를 `auto`로 바꾸면 청록색 자식이 노란 형제보다 위에 온다. Flex의 다시 보인 항목이 자신의 블록 자식을 덮던 반례도 재현했다. 항목 시작점에서 (5, 5), (20, 5), (45, 5)를 검사해 각각 안쪽 블록, 항목, 뒤쪽 컨테이너를 확인했다. 이 두 변형의 모바일 픽셀은 측정하지 않았다.

## 재현 및 한계

1. [고정 입력 생성기](../../../../tools/css-reference/build-c12-4-runtime-matrix.mjs)로 행렬을 만들고 검증 빌드의 입력 해시를 대조한다. Android는 APK 안의 파일을, iOS는 시뮬레이터에 전달한 파일을 비교한다. 일반 빌드와 검증 빌드의 문자열·입력 차이는 측정값의 `binaryChecks`에 남겼다.
2. [Android 표면 비교](../../../../tools/css-reference/capture-c12-4-android-surface-pixels.mjs)와 [iOS 표면 비교](../../../../tools/css-reference/capture-c12-4-ios-metal-surface-pixels.mjs)를 순차 실행한다. iOS 기하 검사에서는 소스 사본에서 실행하도록 Git HEAD 조회를 기준 커밋과 검사 트리 기록으로 교체했다. 입력, 앱과 판정 코드는 동일하다. Android는 선택 기록의 표본 수를 2에서 1로 바꿔도 통과하던 비교기를 수정했다. 저장된 24개 장면의 선택 기록, 입력 해시, 표본 수, 실행 ID, PNG를 수정한 비교기로 다시 검사했다.
3. Rust 렌더러·WGPU 154개, 런타임 5개, 스타일 10개, FFI 14개와 Node 비교 검사 42개가 통과했다. 호스트 V8 초기화가 필요한 기존 FFI 검사 3개는 무시 대상으로 남았다. 변경한 렌더러·FFI의 Clippy와 포맷 검사는 통과했다. 범위를 넓힌 Clippy는 기존 C11 테스트 두 함수의 인자 수 경고로 실패했다.

저장된 기하 비교를 재실행하는 명령은 다음과 같다.

```sh
dir=spec/internal/evidence/c12-4-inherited-visibility-2026-12-20
node tools/css-reference/compare-c12-4-runtime-matrix.mjs "$dir/android-matrix.log"
node tools/css-reference/compare-c12-4-runtime-matrix.mjs "$dir/ios-matrix.json"
```

시뮬레이터 결과로 실기기 GPU, 성능, 전체 CSS·WPT 또는 C12.4 완료를 판정하지 않는다.
