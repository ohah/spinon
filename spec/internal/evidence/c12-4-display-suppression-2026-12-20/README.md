# C12.4 · 배치에서 빠진 자손과 다시 표시된 자손

[계획](../../../../plan/c12-4-display-suppression.md) · [내부 계약](../../0058-c12-4-stacking-context.md) · [입력](../../../../tests/fixtures/css/c12/suppressed-visibility.json) · [Chrome 기준](../../../../tests/fixtures/css/references/c12-4-suppressed-visibility.json) · [측정값](summary.json) · [검사한 소스 해시](source.sha256)

부모의 `visibility:hidden`을 유지하면서 같은 문서에서 `display`만 바꿨다. 부모가 공간을 차지할 때는 `visible`을 명시한 청록색 자식이 보인다. 다시 `none`으로 바꾸면 자식까지 배치에서 빠지고 주황색 형제가 처음 위치로 돌아온다.

| 부모의 표시 방식 | 부모와 두 자식의 프레임 | 주황색 형제의 y | (75, 45)의 입력 대상 | (75, 95)의 입력 대상 |
| --- | --- | --- | --- | --- |
| 처음 `none` | 박스 없음 | 10 | 주황색 형제 | 컨테이너 |
| `block` | 각 (10, 10) 110×60 | 70 | 청록색 자식 | 주황색 형제 |
| 다시 `none` | 박스 없음 | 10 | 주황색 형제 | 컨테이너 |

Chrome 157과 Rust 스냅샷에서 두 좌표의 입력 대상을 비교했다. Chrome 기준의 `hits`는 비교 요소 네 개만 담는다. 빈 배열인 지점도 `elementFromPoint`로 다시 읽어 컨테이너(`stage`)가 선택되는지 측정값에 기록했다. Chrome의 박스 개수가 0이면 Spinon의 내부 프레임은 (0, 0, 0, 0)이다. 크기가 0인 일반 박스는 별도 Rust 검사에서 표시된 자손을 유지했다.

| Chrome 중간 단계 | Chrome 처음과 마지막 단계 |
| --- | --- |
| [![부모가 공간을 차지하는 경우](chrome-block.png)](chrome-block.png) | [![배치에서 제외된 경우](chrome.png)](chrome.png) |

| Android API 37 AVD · PixelCopy | iPhone 17 Pro · iOS 26.2 시뮬레이터 |
| --- | --- |
| [![마지막 Android 표면](android.png)](android.png) | [![마지막 iOS 화면](ios.png)](ios.png) |

- [Android 로그](android.log)와 [iOS 로그](ios.log)에서 각 실행의 여섯 노드 ID가 유지되고 문서 리비전이 두 번 증가했다. Android는 32 → 33 → 34, iOS는 83 → 84 → 85였다. 세 단계의 프레임은 기준과 정확히 일치했다. 루트, 컨테이너, 주황색 형제 순으로 그리기 목록에 들어가고 중간 단계에만 청록색 자식이 마지막에 추가됐다.
- 모바일에서는 마지막 단계의 (75, 45) 한 점을 측정했다. Android 에뮬레이터(ANGLE·SwiftShader)의 PixelCopy와 iOS 시뮬레이터의 Metal에서 직접 읽은 값은 모두 Chrome과 같은 `#ff8800ff`였다. iOS 화면 캡처는 참고용이다. 모바일의 처음과 중간 단계 픽셀, OS 터치와 실기기 GPU는 확인하지 않았다.
- 기존 [Android 기하 비교](android-matrix.log)와 [iOS 기하 비교](ios-matrix.json)는 각각 26개 장면 중 22개 표시와 4개 예상 거부를 확인했다. 노드 66개에서 최대 오차는 0 CSS px였고 입력 판정 21건도 일치했다. 별도 장면 세 개는 이 수에 더하지 않았다. 표면 비교 전체는 Android 25개 장면 27점, iOS 12점이 일치했다. 기존 복구 장면은 `collapse` 거부 후 직전 리비전 유지와 다음 리비전 복구를 확인했다.

## 재현과 한계

1. [검증 입력 생성기](../../../../tools/css-reference/build-c12-4-runtime-matrix.mjs)로 생성한 행렬을 APK 내부 파일 및 iOS에 전달한 파일과 해시로 대조한다. 일반 빌드와 검증 빌드의 표식 차이는 측정값의 `binaryChecks`에서 확인할 수 있다.
2. [Android 표면 검사](../../../../tools/css-reference/capture-c12-4-android-surface-pixels.mjs)와 [iOS 표면 검사](../../../../tools/css-reference/capture-c12-4-ios-metal-surface-pixels.mjs)를 순차 실행한다. iOS 기하 검사에서는 Git 정보가 없는 소스 사본을 사용해 HEAD 조회만 기준 커밋과 소스 트리 기록으로 교체했다. Android는 저장된 25개 장면의 PNG와 로그를 비교기에 다시 넣어 대조했다.
3. Rust 렌더러·WGPU 161개, 런타임 5개, 스타일 10개, FFI 14개와 Node 검사 43개가 통과했다. 호스트 V8 초기화가 필요한 기존 FFI 검사 3개는 제외됐다. 렌더러·FFI의 Clippy와 포맷 검사는 통과했다. 범위를 넓힌 Clippy는 기존 C11 테스트 함수 두 곳의 인자 수 경고로 실패했다.

저장한 두 기하 비교는 저장소 루트에서 다시 실행할 수 있다.

```sh
dir=spec/internal/evidence/c12-4-display-suppression-2026-12-20
node tools/css-reference/compare-c12-4-runtime-matrix.mjs "$dir/android-matrix.log"
node tools/css-reference/compare-c12-4-runtime-matrix.mjs "$dir/ios-matrix.json"
```

이 결과는 제한된 Block/Flex 경로에만 적용한다. 전체 C12.4와 CSS 적합성은 미완료다.
