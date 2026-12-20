# C12.4 · 구조 요소를 숨겼을 때 다시 보이는 자손

[계획](../../../../plan/c12-4-semantic-visibility.md) · [내부 계약](../../0058-c12-4-stacking-context.md) · [입력](../../../../tests/fixtures/css/c12/semantic-visibility.json) · [Chrome 기준](../../../../tests/fixtures/css/references/c12-4-semantic-visibility.json) · [측정값](summary.json) · [검사한 소스 해시](source.sha256)

`main`에 `visibility:hidden`을 주면 일곱 구조 요소의 배치 공간은 유지된다. `visibility:visible`을 직접 지정한 `article`과 `footer`만 다시 보인다. `article` 위의 `nav`는 더 높은 쌓임 순서에도 불구하고 숨김을 상속하므로 입력 대상에서 빠진다.

## 같은 Chrome 문서에서 main의 스타일을 바꾼 결과

| 숨김 | 표시 | 배치 제외 |
| --- | --- | --- |
| ![청록색 article과 노란색 footer](chrome.png) | ![파란색 nav와 빨간색 header가 드러난 상태](chrome-visible.png) | ![구조 요소가 모두 사라진 배경](chrome-none.png) |
| `visibility:hidden` | `visibility:visible` | `display:none` |
| 일곱 요소 중 2개를 그림 | 일곱 요소를 모두 그림 | 일곱 요소의 배치와 그리기를 모두 생략 |

Chrome for Testing 157.0.8103.79에서 320×240 CSS px, DPR 1로 고정했다. 일곱 요소에는 모두 `display:block`과 `position:absolute`를 명시했다. [Rust 검사](../../../../crates/spinon-style-to-render/src/stacking/tests/c12_4_semantic_visibility.rs)는 상태별로 문서를 구성하고 각 요소의 프레임과 그리기 순서를 검사했다. 좌표별로 Chrome의 `elementsFromPoint`에서 일곱 요소 중 맨 위에 있는 요소와 Rust가 선택한 요소를 비교했다. 일곱 요소가 모두 빠지는 지점에서는 Rust가 선택한 바깥 상자를 적었다.

| 위치 (CSS px) | 숨김 | 표시 | 배치 제외 |
| --- | --- | --- | --- |
| (75, 45) | article | nav | 컨테이너 |
| (160, 45) | footer | footer | 컨테이너 |
| (75, 25) | 컨테이너 | header | 컨테이너 |
| (195, 80) | 컨테이너 | main | 컨테이너 |
| (275, 100) | 루트 | 루트 | 루트 |

## 모바일에서 숨김 상태를 그린 결과

[Android 실행 기록](android.log)과 [iOS 실행 기록](ios.log)에는 루트와 컨테이너를 포함해 프레임이 9개씩 남았다. 두 환경의 그리기 순서는 루트 → 컨테이너 → article → footer였다. [Android 표면 이미지](android.png)는 PixelCopy 결과다. [iOS 전체 화면](ios.png)은 구성을 확인하는 자료이며 색은 Metal 표면에서 직접 읽었다.

| CSS 위치 | Chrome RGBA | Android API 37 AVD · PixelCopy | iPhone 17 Pro · iOS 26.2 시뮬레이터 · Metal |
| --- | --- | --- | --- |
| article (75, 45) | `#16a085ff` | (198, 119) 일치 | (226, 136) 일치 |
| footer (160, 45) | `#fac031ff` | (421, 119) 일치 | 미측정 |
| 숨긴 header (75, 25) | `#112233ff` | (198, 66) 일치 | 미측정 |

각 표본의 최대 채널 오차는 0이었다. 별도 복구 장면에서 잘못된 가시성 값으로 인한 오류 뒤에도 Android는 리비전 26, iOS는 77을 유지했다. 유효한 입력을 적용하자 각각 30과 81로 갱신됐다. 모바일에서 이 장면의 표시 전환, 전체 픽셀 일치, OS 터치와 실기기 GPU는 측정하지 않았다.

## 회귀 검사와 재현

- [Android 기하 기록](android-matrix.log)과 [iOS 기하 기록](ios-matrix.json)에서는 각각 기존 26개 장면의 정상 22개와 예상 거부 4개를 확인했다. 두 플랫폼 모두 노드 66개의 최대 오차는 0 CSS px였고 입력 판정 21건이 일치했다. 별도 표면 검사는 새 장면을 포함해 Android 27개 장면 31점과 iOS 14점을 비교했다.
- [검증 입력 생성기](../../../../tools/css-reference/build-c12-4-runtime-matrix.mjs)가 만든 기존 26개 장면과 추가 4개 장면은 유지하고 다섯 번째 추가 장면을 넣었다. [Android 검사](../../../../tools/css-reference/capture-c12-4-android-surface-pixels.mjs)와 [iOS 검사](../../../../tools/css-reference/capture-c12-4-ios-metal-surface-pixels.mjs)에는 같은 입력을 전달했다. iOS 기하 검사는 Git 정보가 없는 소스 사본에서 실행해 HEAD 조회를 기준 커밋과 검사 대상 소스 트리 기록으로 대체했다.
- 일반 Debug APK와 iOS 기본 실행 파일에서는 지정한 검증용 문자열 15개가 모두 빠졌다. 검증 빌드에서는 Android에 15개, iOS에 외부 입력에만 있는 `hidden-third`를 제외한 14개가 있었다. APK 안의 입력도 별도로 대조했다. 이 결과는 검사한 빌드와 문자열에 한정한다.
- 기존 구현에서는 새 Rust 검사 중 구조 요소의 배치와 Flex 검사 2개가 실패했다. 수정 후 3개가 모두 통과했다. 렌더링 관련 Rust 검사 287개와 32 MiB 테스트 스택에서 따로 실행한 깊이 1,024 검사 1개가 통과했다. Sticky와 스크롤 제스처 검증 기능을 함께 켠 빌드에서는 중복을 포함해 116개가 통과했다. Node 검사 46개가 통과했다. 장면 순서·요소 이름·표본 등을 변형한 입력 58건과 저장된 로그·이미지·색을 변형한 27건을 비교기가 거부했다.
- 서식 검사와 `spinon-style-to-render`의 의존성 제외 Clippy는 통과했다. 전체 워크스페이스 Clippy는 기존 `spinon-style/src/stylesheet_registry/raw_style.rs` 75행의 `needless_bool`에서 중단됐다. Android는 SDK XML 버전과 Gradle 플러그인의 compile SDK 37.2 경고가 남았다. iOS에는 Swift 경고와 이전 빌드에서도 관찰한 `RawWindowMetalLayer` 중복 심볼 경고 4건이 남았다.

저장소 루트에서 두 기하 비교와 검사 대상 파일을 재확인할 수 있다.

```sh
dir=spec/internal/evidence/c12-4-semantic-visibility-2026-12-20
node tools/css-reference/compare-c12-4-runtime-matrix.mjs "$dir/android-matrix.log"
node tools/css-reference/compare-c12-4-runtime-matrix.mjs "$dir/ios-matrix.json"
shasum -a 256 -c "$dir/source.sha256"
```

이 결과는 `RuntimeBlockFlexStackingV1`의 빈 상자 또는 요소만 직접 자식으로 갖는 상자에 적용한다. 기존 `div`와 일곱 구조 요소에 한정한다. 직접 텍스트 자식이 있는 숨김 요소와 `visibility:collapse`는 거부한다. 기본 스타일과 접근성 역할은 검증 범위에 포함하지 않았다. C12.4 전체는 미완료다.
