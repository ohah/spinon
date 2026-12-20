# Flex 안의 Grid 비율 행

[계획](../../../../plan/c10-3-flex-grid-rows.md) · [기준선 계약](../../0053-c10-3-4-flex-baseline.md) · [두 행 HTML](../../../../tests/fixtures/css/c10/flex-grid-rows.html) · [Chrome 좌표와 추가 사례](../../../../tests/fixtures/css/references/flex-grid-rows.json)

## 여러 행에 걸친 셀의 마지막 줄

아래 두 번째 예제에서 왼쪽의 긴 연두색 셀이 두 행을 차지한다. 오른쪽 아래 그림과 왼쪽 글자, 바깥의 큰 글자가 같은 높이에서 끝난다. [실행 HTML](../../../../tests/fixtures/css/c10/flex-grid-row-span.html) · [Chrome 수치](span/chrome.json) · [Android 기록](span/android.json) · [iOS 기록](span/ios.json)

| Chrome 159 · Ahem | Android API 37 · SwiftShader | iOS 26.2 · Metal |
| --- | --- | --- |
| ![Chrome에서 본 행 정렬](span/chrome.png) | ![Android에서 본 행 정렬](span/android.png) | ![iOS에서 본 행 정렬](span/ios.png) |

- Grid 높이는 58px다. 첫 행이 두 줄에 48px를 쓰고 간격이 8px이므로 둘째 행에 2px가 남는다. 16px 그림 아래에 Ahem 기준선부터 문단 하단까지 6px가 필요해 Chrome에서는 둘째 행이 22px로 늘어난다. 그림 하단은 이 예제의 상단에서 72px다. 첫 번째 예제도 내용이 지정한 높이를 넘치며 그림 일부가 주황색 배경 아래에 보인다.
- 처음에는 Taffy가 마지막 줄까지 셀의 시작 행에서 묶었다. 행의 최솟값이 작아져 추가 사례 61, 62, 65에서 6px 차이가 났다. 마지막 줄의 여유 높이를 끝 행에서 계산하도록 수정했다. 화면의 두 번째 예제는 65번이다. 번호는 `edgeCases`의 0부터 시작하는 인덱스다.
- 수정 뒤 두 번째 예제의 상단과 그림 하단 사이 거리는 Android 189 물리 px, iOS 216 물리 px였다. 배율을 적용하면 둘 다 72 CSS px다.

## 높이를 바꾼 결과

Grid는 너비 192px, 간격 8px다. [기본 HTML](../../../../tests/fixtures/css/c10/flex-grid-rows.html)의 `.grid` 높이만 바꿨다. 다음은 Chrome에서 읽은 두 행의 높이로, 단위는 CSS px다.

| 행 지정 | 104px | 124px | 확인한 동작 |
| --- | --- | --- | --- |
| 1fr 1fr | 48 + 48 | 58 + 58 | 간격을 빼고 반씩 나눔 |
| 40% 1fr | 41.5938 + 54.4062 | 49.5938 + 66.4062 | 첫 행이 전체 높이의 40% |
| 1fr 25% | 70 + 26 | 85 + 31 | 마지막 행이 전체 높이의 25% |
| 1fr 36px | 62 + 36 | 80 + 36 | 두 줄 글자와 그림에 필요한 첫 행 높이 확보 |
| 1fr 5fr | 44 + 52 | 44 + 72 | 위 여백과 그림, 기준선 아래 공간을 첫 행에 확보 |

| Grid 높이 | Chrome 159 | Android | iOS |
| --- | --- | --- | --- |
| 104px | ![Chrome 104px](104/chrome.png) | ![Android 104px](104/android.png) [로그](104/android.json) | ![iOS 104px](104/ios.png) [로그](104/ios.json) |
| 124px | ![Chrome 124px](124/chrome.png) | ![Android 124px](124/android.png) [로그](124/android.json) | ![iOS 124px](124/ios.png) [로그](124/ios.json) |

## 측정과 재현

- Chrome 159를 360 × 780 CSS px, DPR 1로 열어 Ahem과 PNG를 불러왔다. 높이를 104 → 124 → 104px로 바꾸고 `getBoundingClientRect()`와 인라인 표식으로 좌표와 기준선을 읽었다. 처음과 마지막의 좌표와 화면 파일이 같았다. Rust에서는 높이별로 문서를 새로 만들었다. 요소 37개와 문단 15개의 양 끝을 비교했고 다음 블록은 각각 622px와 722px에서 시작했다.
- 추가 입력 132개는 `edgeCases[].scene`의 `@png`에 원본의 첫 이미지 주소를 넣었다. Chrome에서는 `Range.getClientRects()`와 Ahem의 기준선 위치를 사용했다. 기본 입력에서 인라인 표식과 대조했다. 숨긴 셀, 빈 셀, 0fr과 0%, 비율 합과 간격이 넘치는 경우, 세 행, 정렬이 다른 셀을 포함했다. Rust와 Chrome의 좌표·크기·기준선 차이는 1/64 CSS px 이내였다.
- Android API 37 ARM64 에뮬레이터는 1080 × 2400에서 2.625배, iPhone 17 Pro iOS 26.2 시뮬레이터는 1206 × 2622에서 3배다. 두 높이 모두 정렬 대상 H와 그림 하단 차이는 최대 Android 1 물리 px, iOS 0 물리 px였다. 그림당 네 곳에서 RGB를 읽었고 각 채널은 Chrome과 같았다. 글꼴에 영향을 받는 셀 위치는 각 시스템 글꼴의 실제 문단 높이와 줄 수를 반영해 검사했다.
- 검증용 복사본의 `examples/bootstrap/index.html`을 세 입력으로 바꿔 앱을 각각 빌드했다. 화면 검사는 저장된 PNG와 실행 기록을 읽는다. 기본 HTML로 되돌려 다시 빌드한 Android 디버그 APK와 iOS 시뮬레이터 앱 모두 기본 화면의 상자 세 개를 그렸다. 두 실행 바이너리에서 검증용 HTML과 Ahem 파일 바이트를 찾지 못했고, Rust 테스트 실행 파일에서는 기본 비교 HTML과 Ahem을 확인했다.
- 실기기 성능과 같은 런타임에서 스타일이 바뀌는 경우는 검증하지 않았다. 추가 132개 전체는 Chrome과 Rust에서 비교했고 모바일에서는 두 높이와 행을 걸치는 예제 네 개를 실행했다.

```sh
cargo test --locked -p spinon-runtime --lib grid_rows_
node --test tools/css-reference/flex-grid-rows.test.mjs
```
