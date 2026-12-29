# S08 · 기기별 표준 글꼴을 명시한 블록 비교

2026-12-29 · 0.1.0-draft · [계획](../../../../plan/s08-standard-font.md) · [내부 계약](../../0046-c08-block-paint.md#호스트의-표준-글꼴) · [16회 관찰](results.jsonl) · [원본 및 파일 해시](artifacts.json)

Android 17 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator에서 각각 화면 크기 320×240 CSS px, 배율 1과 2로 실행했다. 각 행은 두 플랫폼과 두 배율에서 결과가 같았다. [Chrome 154 블록 기준](../../../../tests/fixtures/css/references/c08-block-flow-v1.json)과 [Chrome 159의 설정별 관찰](../s08-font-default-2026-12-29/README.md)을 그대로 사용했다.

| 처음 설정 → 관찰할 설정 | 대조 기준 | 일치한 계산값 | 좌표·크기 최대 오차 | 표본 일치 | 원본 예시 |
|---|---|---:|---:|---:|---|
| 미지정 → 미지정 | Chrome 154 | 38/45 | 0 CSS px | 6/6 | [Android](default/android/1.txt) · [iOS](default/ios/2.txt) |
| 미지정 → Apple SD Gothic Neo | Chrome 154 | 45/45 | 0 CSS px | 6/6 | [Android](matched/android/2.txt) · [PixelCopy](matched/android/2.png) · [iOS](matched/ios/1.txt) |
| 미지정 → Georgia | Chrome 159의 standard-b | 45/45 | 0 CSS px | 6/6 | [Android](alternate/android/1.txt) · [iOS](alternate/ios/2.txt) |
| Helvetica → 미지정 | Chrome 154 | 38/45 | 0 CSS px | 6/6 | [Android](reset/android/2.txt) · [iOS](reset/ios/1.txt) |

표준 글꼴을 지정하면 Stylo 기기의 초기값이 바뀐다. 선언이 없는 일곱 요소는 그 값을 따랐다. hero와 hero-child에는 작성자 글꼴 Arial, sans-serif가 유지됐다. 설정 없는 비교와 초기화한 비교에서는 일곱 곳이 serif로 남는다. 따라서 [SC-CSS-001](../../../0009-conformance-scenarios.md)의 기존 모바일 실패 두 건을 유지한다. 이 문서에는 글자를 그리는 표본이 없다. 기기의 글꼴 설치 여부, 실제 글자 모양과 너비, 실기기 동작이나 출시 지원을 판단할 수 없다.

## 실패 경로와 재현

기존 동작에서 설정을 받기 전에는 이름과 상속, 동시 계산의 세 검사에서 지정한 이름 대신 serif를 얻었다. [스타일 검사](../../../../crates/spinon-style/src/stylo_dom/cascade/runtime_layout_tests/standard_font.rs)는 부모가 다른 이름을 지정한 경우의 initial과 inherit, 일반 글꼴과 같은 이름, 인용부호와 이스케이프, 동시 계산도 확인한다.

[검증 앱](../../../../tools/css-reference/s08/block.h)은 첫 행에서만 기존 배율 변경 절차를 쓴다. 나머지는 크기와 배율을 고정하고 이름만 바꾼다. 입력을 넘긴 뒤 원본을 덮어쓰고 잘못된 호출 여섯 건을 거부한 뒤에도 다음 환경에서 정상 값이 적용됐다. 환경 번호 0에서 1로 바뀔 때 9개를 다시 계산했으며 같은 설정 재적용은 번호 1을 유지했다. 제출 전과 이전 번호 조회는 -12였다. [검사기](../../../../tools/css-reference/s08/standard-font.mjs)는 잘못된 값과 순서를 구별한다. 저장값에 가한 변형 144건을 거부했다.

- Rust 1.100.0, ARM64 Android와 iOS Simulator의 release 정적 라이브러리를 기본, c04-runtime-gpu, s08-block-fixture-test 조합으로 빌드했다. Rust 도구 모음의 llvm-nm으로 정의된 외부 심볼을 확인하고 strings로 기록 형식을 확인했다. 두 GPU 조합에는 표준 글꼴 함수가 있고, S08 생성·관찰 심볼과 관찰 문자열은 시험 조합에만 있다. 바이트 수는 정적 라이브러리 크기다.
- [빌드](../../../../spikes/js-compat/counter-app/build.sh)에서 시험 기능과 s08 모드를 선택한다. [실행기](../../../../tools/css-reference/s08/run.sh)에 플랫폼, 전용 가상 기기, 앱 빌드 경로, 새 앱 ID, 출력 디렉터리와 위 표 순서의 번호 0~3을 넘긴다. Android는 PixelCopy PNG, iOS는 Metal 표본을 기록한다.
- 저장한 원본을 다시 검사할 때는 저장소 루트에서 다음 명령을 실행한다.

```sh
node tools/css-reference/s08/standard-font.mjs spec/internal/evidence/s08-standard-font-2026-12-29 --verify
```
