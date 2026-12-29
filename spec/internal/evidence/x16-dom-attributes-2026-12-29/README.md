# X16 · 속성 순서와 사용자 데이터, 지정 루트가 있는 관찰자

2026-12-29 · 0.1.0-draft · [실행 계획](../../../../plan/x16-dom-attributes.md) · [시나리오와 판정](../../../0009-conformance-scenarios.md#dom-앱-일괄-검사) · [이전 19종](../x16-dom-observers-2026-12-29/README.md)

## 앱을 다시 빌드해 실행한 결과

한국 시각 08시 19분 45초부터 09시 33분 40초까지 macOS ARM64에서 진행했다. Node 24.20.0, Bun 1.4.2, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7을 사용했다. 앱의 Rust, V8 및 두 모바일 호스트 입력은 [키보드 모드 힌트 반영 시점](https://github.com/ohah/spinon/commit/f3877cdc4b69a149db86025271ec4f8b22ef87a8)과 같다. 이후의 계산 스타일 및 연속 입력 변경은 포함하지 않았다.

웹 Chrome 159, Android 17 API 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator에서 입력 22종 583행을 비교했다. 프로덕션 앱 132개에서 버튼을 각각 두 번 누르고 264회 입력 전후의 화면 396장을 확인했다. [목록](matrix.json)은 입력별 기준과 결과 1,012개 파일의 지문과 개수를 기록한다.

| 추가 입력 | 확인한 내용 | 행 수 |
| --- | --- | ---: |
| [속성](records/attributes/vite/chrome.json) | 추가·삭제·토글 뒤의 이름 순서와 복제 | 25 |
| [사용자 데이터](records/dataset/rspack/chrome-2.625.json) | 이름 변환, 열거 및 속성과의 동기화 | 24 |
| [지정 루트](records/roots/rspack/chrome-3.json) | 루트와 대상의 위치, 교차 비율과 알림 | 37 |

첫 실행에서 events 입력의 iOS 화면 수집 중 simctl이 30초 제한을 넘겼다. 처음 완료한 11종은 검사기를 다시 통과하고 파일별 내용이 일치하는지 확인해 새 폴더로 복사했다. 미완료 화면은 사용하지 않았다. events를 포함한 나머지 11종은 두 번들러와 세 플랫폼에서 다시 시작했다. [일괄 검사기](../../../../tools/conformance/dom.mjs)로 전체 목록과 원본을 대조했다. 자동 재시도나 부분 성공 처리는 추가하지 않았다.

## 저장 기록의 판정

[재현 모드](replay.json)의 종료값은 0이고 [엄격 모드](strict.json)는 2다. 13개 시나리오에서 자료 폴더 38개와 파일 2,573개, 검사기 호출 45건을 대조했다. 플랫폼별로 통과 27개, 실패 3개, 부분 검증 3개, 차단 5개, 해당 없음 1개다. 두 모바일의 기본 글꼴 이름과 웹의 버튼 교체 중 클릭은 계속 불일치한다. 실기기 결과와 공개 DOM 전체의 적합성은 별도다.

```sh
p=spec/internal/evidence/x16-dom-attributes-2026-12-29
bun run test:conformance:dom --verify "$p"
bun run test:conformance:dom --verify-observers spec/internal/evidence/x16-dom-observers-2026-12-29
node --test tools/conformance/check.test.mjs
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
```
