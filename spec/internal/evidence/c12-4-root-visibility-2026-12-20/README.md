# C12.4 · 루트를 숨기고 자식만 다시 표시한 결과

[계획](../../../../plan/c12-4-root-visibility.md) · [내부 계약](../../0058-c12-4-stacking-context.md) · [입력](../../../../tests/fixtures/css/c12/root-visibility.json) · [Chrome 기준](../../../../tests/fixtures/css/references/c12-4-root-visibility.json) · [측정값](summary.json) · [모바일 비교에 사용한 소스 해시](source.sha256)

루트에 `visibility:hidden`을 적용해도 **배치 크기는 260×130 CSS px로 유지됐다**. 자식 하나에 `visibility:visible`을 적용한 뒤에도 배치, 렌더링, 마지막 화면 표시 보고에서 모두 루트 크기를 읽었다. 화면은 320×240, 분홍 자식은 110×60이다.

## 같은 문서에서 요소 네 개를 유지한 결과

| 단계 | Chrome 화면 | 그리기 목록 | (75, 45) 입력 대상 | Android 리비전 | iOS 리비전 |
| --- | --- | --- | --- | --- | --- |
| 처음 | [파란 자식이 위에 있음](chrome-initial.png) | 루트, 컨테이너, 분홍, 파랑 | 파랑 | 20 | 71 |
| 루트 숨김 | [모두 숨김](chrome-hidden.png) | 비어 있음 | 없음 | 21 | 72 |
| 분홍 자식 표시 | [분홍 자식만 보임](chrome.png) | 분홍 | 분홍 | 22 | 73 |

[Android 기록](android.log)과 [iOS 기록](ios.log)에서 각 실행의 노드 ID 네 개와 프레임은 세 단계 내내 같았다. 각 플랫폼에서 마지막 리비전과 화면 표시 보고의 리비전도 일치했다. 입력 대상은 Chrome의 `elementsFromPoint` 결과와 Rust의 좌표 검사로 확인했다. 루트 배경의 (249, 120)은 첫 단계에만 루트가 선택됐고 (295, 180)은 세 단계 모두 대상이 없었다. OS 터치는 실행하지 않았다.

## 마지막 단계의 표면 색

| Chrome 157.0.8103.79 | Android API 37 AVD | iPhone 17 Pro · iOS 26.2 시뮬레이터 |
| --- | --- | --- |
| ![Chrome에서 보이는 분홍 자식](chrome.png) | ![Android PixelCopy로 읽은 표면](android.png) | [iOS 전체 화면](ios.png) |
| CSS (75, 45) | PixelCopy (198, 119) | Metal 표면 (226, 136) |
| `#cc3377ff` | `#cc3377ff` | `#cc3377ff` |

세 환경에서 분홍 자식 안의 한 점을 비교했다. 주변 배경은 다르다. Chrome의 문서 배경은 흰색이고 Android 표면의 (0, 0)은 불투명 검정이다. iOS 화면 캡처는 참고용이며 색은 Metal 표면에서 직접 읽었다. 모바일의 처음과 중간 단계 픽셀, 화면 전체의 색 일치, 브라우저의 문서 배경 전파와 실기기 GPU는 판정 범위에서 제외했다.

## 회귀 검사와 재현

- [Android 기하 비교](android-matrix.log)와 [iOS 기하 비교](ios-matrix.json)는 각각 기존 26개 장면 중 표시 22개와 예상 거부 4개를 확인했다. 노드 66개에서 최대 오차는 0 CSS px였고 입력 판정 21건도 일치했다. 별도 표면 검사는 Android 26개 장면 28점과 iOS 13점을 비교했다. 두 집계의 대상이 다르다.
- [검증 입력 생성기](../../../../tools/css-reference/build-c12-4-runtime-matrix.mjs)로 만든 입력의 해시를 APK 내부 자료와 iOS에 전달한 자료에서 대조했다. [Android 검사](../../../../tools/css-reference/capture-c12-4-android-surface-pixels.mjs)와 [iOS 검사](../../../../tools/css-reference/capture-c12-4-ios-metal-surface-pixels.mjs)를 순차 실행했다. iOS 기하 검사에서는 Git 정보가 없는 소스 사본을 사용해 HEAD 조회를 기준 커밋과 소스 트리 기록으로 대체했다.
- 처음에는 Android 일반 APK에 장면 이름과 표시 로그가 남았다. 요청과 실행을 검증용 빌드에서만 허용한 뒤 일반 Debug APK와 iOS 실행 파일에서 대상 문자열 14개가 모두 사라졌다. 검증 빌드는 Android에서 14개, iOS에서 외부 입력 전용 문자열을 제외한 13개를 확인했다. 이 결과는 `binaryChecks`의 문자열과 해당 입력에 한정한다.
- Rust는 테스트 이름 기준으로 중복을 제외한 325개가 통과했다. 깊이 1,024 장면은 32 MiB 테스트 스택에서 따로 실행했다. 호스트 V8 초기화가 필요한 기존 FFI 검사 3개는 제외했다. Node 검사 44개가 통과했고 로그·요청 ID·이미지·색을 잘못 넣은 27건은 비교기가 거부했다.
- 모바일 비교 뒤에 C15.3 전용 검사에서 빠진 문단 기본값을 복원하고 표본 좌표를 두 개씩 읽도록 정리했다. 텍스트 결합 후 루트 보존을 포함한 전용 검사 7개가 통과했다. 이 변경 파일 4개는 두 모바일 빌드에서 비활성인 C15.3 전용 코드이며 위 모바일 소스 해시에는 포함되지 않는다.
- 포맷 검사와 변경 모듈의 의존성 제외 Clippy 검사는 통과했다. 전체 워크스페이스 Clippy는 기존 `spinon-text-layout/src/normalize.rs`의 `needless_bool` 경고에서 중단됐다. iOS 링크 단계에서는 이전 빌드와 같은 `RawWindowMetalLayer` 중복 심볼 경고 4건이 나왔다.

저장소 루트에서 두 기하 비교와 모바일 소스 해시를 다시 확인할 수 있다.

```sh
dir=spec/internal/evidence/c12-4-root-visibility-2026-12-20
node tools/css-reference/compare-c12-4-runtime-matrix.mjs "$dir/android-matrix.log"
node tools/css-reference/compare-c12-4-runtime-matrix.mjs "$dir/ios-matrix.json"
shasum -a 256 -c "$dir/source.sha256"
```

이 결과는 `RuntimeBlockFlexStackingV1`에서 요소 자식만 가진 HTML `div` 또는 빈 `div`에 적용한다. 직접 텍스트 자식이 있는 숨김 요소와 `visibility:collapse`는 여전히 거부한다. C12.4 전체는 미완료다.
