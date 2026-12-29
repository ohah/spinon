# iOS 검색용 키보드에서 Enter 키 표시 확인

2026-12-29 · 0.1.0-draft · [비교 계획](../../../../plan/u06-keyboard-screen.md) · [한 줄 입력 계약](../../0109-document-controls.md#enter-키-표시)

iPhone 17 Pro Simulator, iOS 26.2, 한국어 키보드, 402 × 874 포인트, 배율 3에서 확인했다. 하드웨어 키 이벤트를 보낸 적 없는 전용 기기에 [같은 입력 예제](../../../../packages/cli/scripts/keyboard/Enter.jsx)를 설치했다. [앞선 실행](../u06-enter-key-2026-12-29/README.md)은 필드 설정까지 확인했다. 이번 화면 비교에서는 일반 앱에 진단 코드를 넣지 않았다.

## 관찰

검색 모드에서 73을 입력하면 앱은 DONE을 요청한다. 이전 iOS 호스트는 필드의 returnKeyType을 Done으로 설정했지만 키보드에는 계속 오른쪽 화살표가 표시됐다. 이 키의 접근성 이름은 이동이었다. 닫고 열어도 같았다. 검색용 WebSearch 대신 기본 키보드로 해당 요청을 전달하자 곧바로 체크 표시와 완료 키가 나타났다. 이때 숫자판이 한글 문자판으로 돌아오고 마침표 전용 키가 사라졌다. 두 빌드에서 키를 눌러 편집을 마치고 다시 열었을 때 73이 유지됐다.

| 앱 | 변경 전 | 변경 후 | 닫기와 다시 열기 | 힌트 제거 후 |
| --- | --- | --- | --- | --- |
| Vite | [이동](before/vite/1.png) | [완료](after/vite/1.png) | [닫기](after/vite/dismiss.png) · [재열기](after/vite/reopen.png) | [이동](after/vite/7.png) |
| Rspack | [이동](before/rspack/1.png) | [완료](after/rspack/1.png) | [닫기](after/rspack/dismiss.png) · [재열기](after/rspack/reopen.png) | [이동](after/rspack/7.png) |

| 단계 | 입력 모드 | 요청 | 이전 키 이름 | 수정한 키 이름 |
| --- | --- | --- | --- | --- |
| 0 | search | 생략 | 이동 | 이동 |
| 1 | search | DONE | 이동 | 완료 |
| 2 | search | go | 이동 | 이동 |
| 3 | search | next | 이동 | 다음 |
| 4와 5 | search | previous와 enter | 이동 | Return 키 |
| 6 | search | send | 이동 | 전송 |
| 7 | search | 제거 | 이동 | 이동 |
| 8 | email | search | 검색 | 검색 |
| 9 | 생략 | 제거 | Return 키 | Return 키 |

## 다시 확인하는 방법

1. 이전 호스트 042e52457과 수정한 호스트에서 위 예제를 같은 App.css와 함께 각각 iOS용 Vite, Rspack으로 빌드한다. 빌드마다 JS, 소스맵과 문서의 바이트 수와 SHA-256을 대조했다. [이전 Vite](before/vite/record.json) · [이전 Rspack](before/rspack/record.json) · [수정 Vite](after/vite/record.json) · [수정 Rspack](after/rspack/record.json)에 호스트 소스, 실행 파일, 앱 식별자와 각 단계의 해시가 있다.
2. 부팅한 전용 Simulator에서 앱만 바꿔 같은 순서로 실행한다. idb ui describe-all로 얻은 활성 항목의 중심을 탭한다. 입력란 Code, 숫자판 전환, 7, 3 순이다. 이전 앱에서만 문자판으로 돌아가는 문자 키를 한 번 더 누른다. 동작 키를 눌러 닫고 Code를 탭한다. 각 탭 뒤 최소 1.35초 후에 simctl io screenshot과 접근성 트리를 저장한다.
3. 앱의 Next와 Code를 차례로 눌러 2부터 9까지 진행한다. 첫 Next는 값을 A73으로 바꾼다. 변경 전 24단계씩 두 앱과 변경 후 23단계씩 두 앱을 확인했다. 화면에서 본 기호와 키의 접근성 이름을 구별한다. 재검사는 저장된 PNG의 크기와 해시를 확인하고 트리에서 키의 위치와 이름, 편집값, 앱의 출력과 다음 탭 대상을 읽는다. PNG의 문자를 자동 판독하지 않는다.
4. 필드 종류는 별도 Simulator에서 [이전과 같은 진단 변경](../u06-enter-key-2026-12-29/field/inspect.diff)을 적용한 Vite 사본으로 확인했다. [기존 필드](../u06-enter-key-2026-12-29/field/1.json)와 [수정 필드](field/1.json) 모두 Done 값이 9이고 키보드 종류는 10에서 0으로 바뀌었다. 이 사본은 idb로 문자열을 입력하므로 화면에서 키를 탭한 네 앱과 구분한다.

```sh
node packages/cli/scripts/keyboard/verify.mjs --field spec/internal/evidence/u06-keyboard-screen-2026-12-29
node packages/cli/scripts/keyboard/screen.mjs spec/internal/evidence/u06-keyboard-screen-2026-12-29
node packages/cli/scripts/keyboard/screen-controls.mjs spec/internal/evidence/u06-keyboard-screen-2026-12-29
```

마지막 명령은 현재 호스트로 수집한 자료의 임시 사본에서 변형 20건을 거부한 뒤 복원된 기록을 다시 확인한다. 단계 반전·누락, 화면 교체, 다른 호스트와 바이너리, 잘못된 키 이름·위치·활성 상태, 가짜 편집값과 설정을 포함한다. 실기기, 다른 키보드와 언어, 한글 조합 도중의 모드 전환, 제출이나 새 포커스 이동은 이 비교에서 확인하지 않았다.
