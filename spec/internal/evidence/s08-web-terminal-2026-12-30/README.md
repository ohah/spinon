# S08 · 웹 터치 취소와 중복 종료

2026-12-30 · 0.1.0-draft · [비교 절차](../../../../plan/s08-web-terminal.md) · [웹 버튼 계약](../../../api/platform.md#웹-터치-중-버튼-교체) · [이전 교체 검사](../s08-button-taps-2026-12-29/README.md)

## 브라우저에서 보낸 입력

macOS의 Chrome 159.0.8154.113에서 새 프로필로 각 문서를 열었다. 402×874 CSS px, 배율 1에서 개발자 도구로 접촉을 보냈다. 두 번들러에서 각각 변경 전 React 앱, browser 설정의 React 앱, 기본 React·Vue·Svelte 앱을 실행했다. 기록의 live는 앱의 호출 수와 보호 처리기 뒤에서 관찰한 이벤트다.

| 순서 | 기본 모드와 변경 전 | browser |
| --- | --- | --- |
| 취소, 이후 이동, 이후 종료, 두 손가락 | 0, 0, 0, 0 | 0, 0, 0, 0 |
| 일반 탭, 추가 종료, 새 탭 | 1, 1, 2 | 1, 1, 2 |
| A를 누른 채 숨김, 같은 자리에서 손을 뗌, B를 다시 탭 | 2, 2, 3 | 2, 3, 4 |

취소 이후 이동과 종료, 일반 탭 이후 추가 종료는 Chrome이 시작 접촉이 없다는 이유로 거부했다. 따라서 이 요청으로 중복 클릭을 관찰한 적은 없다. 교체 시 pointerup은 A에 도착했다. browser 설정에서는 B의 click이 이어졌고 기본 모드에서는 이후 관찰자까지 전달되지 않았다.

## 별도 콜백 시험

다른 문서에서 등록한 캡처 콜백에 시험용 객체를 직접 넣었다. injected의 isTrusted 입력값은 시험 코드가 정했다. DOM을 거친 신뢰 이벤트로 집계하지 않는다. 가드가 있는 번들 8개에서 각각 9건씩, 총 72건이다.

- 변경 전에는 거부해야 할 7건 중 다른 버튼으로 향한 첫 클릭과 두 손가락 중 주 접촉의 클릭만 막았다. 취소 뒤 두 클릭, 정상 탭 뒤 중복 클릭, 재지정 뒤 추가 클릭, 두 번째 손가락의 클릭은 통과했다.
- 변경 후 여섯 번들 모두 7건에 대해 preventDefault와 stopImmediatePropagation을 차례대로 호출했다. 최초 정상 클릭과 새 접촉에서 번호를 재사용한 클릭은 통과했다.

## 재현

[입력 파일 지문](sources.json)과 10개 기록에 대한 비교기는 앱 원본과 번들, 소스맵, 처리기와 입력 순서를 확인한다. 변경 전 처리기는 75ed25fef4f4eae3aa924896583655509813d646에서 보존했다. [이전 자료용 빌드](../../../../packages/cli/scripts/guard/terminal/archive.mjs)는 임시 사본에만 이 파일을 넣는다.

```sh
node --test packages/platform/test/touch.test.mjs
node packages/cli/scripts/guard/terminal/verify.mjs spec/internal/evidence/s08-web-terminal-2026-12-30
```

새로 관찰할 때만 Chrome 159에서 다음 명령을 실행한다. 두 경로 모두 새로 만들어진다.

```sh
d=$(mktemp -d)
node packages/cli/scripts/guard/terminal/capture.mjs "$d/before" original
node packages/cli/scripts/guard/terminal/capture.mjs "$d/after" current
```

실기기, 다른 엔진, 화면에 표시한 프레임 번호와 다음 주 접촉이 시작된 뒤 뒤섞여 오는 과거 이벤트는 이 결과로 판정하지 않는다.
