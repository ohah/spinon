# S08 · 기본 글꼴 설정과 블록 계산값

2026-12-29 · 0.1.0-draft · [판정 계획](../../../../plan/s08-font-default.md) · [열 번의 관찰](observation.json) · [기존 모바일 원본](../s08-block-2026-12-28/README.md)

## 브라우저에서 달라진 곳

macOS ARM64, Chrome 159.0.8154.113에서 같은 HTML을 DPR 1·2로 열었다. 모든 문서의 lang은 en, 두 로케일은 en-US였다. 조건마다 임시 프로필을 따로 열었다. 각 행의 수치는 한 배율에서 Chrome 154의 고정 기록과 비교한 값이며 두 배율이 같았다.

| serif 설정 | standard 설정 | 선언이 없는 7곳 | 고정 계산값 일치 | 직사각형 필드 일치 |
|---|---|---|---:|---:|
| 기본 | 기본 | "Apple SD Gothic Neo" | 45/45 | 36/36 |
| Courier | 기본 | "Apple SD Gothic Neo" | 45/45 | 36/36 |
| Courier | Helvetica | Helvetica | 38/45 | 36/36 |
| Courier | Georgia | Georgia | 38/45 | 36/36 |
| 기본 | 기본 | "Apple SD Gothic Neo" | 45/45 | 36/36 |

standard를 바꿨을 때 root, group, first, second, hidden, hidden-child, last에서만 font-family가 달라졌다. hero가 선언한 Arial, sans-serif와 hero-child가 상속한 값은 모든 조건에서 같았다. 이 실험은 해당 환경이 처음에 왜 특정 글꼴 이름을 골랐는지까지 설명하지 않는다.

## 모바일 결과 해석

[스타일 장치 생성](../../../../crates/spinon-style/src/stylo_dom/cascade/device.rs)에서 Font::initial_values()를 사용한다. Cargo.lock에 고정된 Stylo 0.22.0의 properties/longhands.toml은 font-family의 초기값을 computed::FontFamily::serif()로 정하고 values/computed/font.rs는 이를 GenericFontFamily::Serif로 만든다. [일곱 요소의 기존 결과](../s08-block-2026-12-28/results.jsonl)도 두 플랫폼에서 모두 serif였다. 각 이름은 계산값이다. 글자가 없는 이 장면에서는 기기 글꼴 파일 선택이나 한글 글리프를 검사할 수 없다.

## 재현

저장소 루트에서 실행한다. 첫 줄은 CI에서 수행한다. 둘째 줄은 같은 Chrome 실행 파일로 새 경로에 기록한다. [검사 도구](../../../../tools/css-reference/s08/font-default.mjs)는 화면 배율, 언어, 환경과 아홉 요소의 전체 레코드를 비교한다.

```sh
node tools/css-reference/s08/font-default.mjs --verify spec/internal/evidence/s08-font-default-2026-12-29/observation.json
node tools/css-reference/s08/font-default.mjs --capture new-observation.json
```

원본을 두 번 수집해 바이트 단위로 일치했다. 입력을 누락하거나 순서·상속·배율·좌표 등을 바꾼 22건은 모두 거부했다. 공통 관찰 코드를 분리한 뒤 기존 웹 검사도 새로 실행했다. 두 JSON과 PNG, 브라우저 정보가 이전 기록과 같았다. 기존 Android AVD와 iOS Simulator 기록을 함께 재생한 엄격 검사도 이전과 같았다. 웹은 통과하고 두 모바일은 실패했다. 새 모바일 실행과 실기기 측정은 포함하지 않았다.
