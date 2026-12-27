# X07 스타일 변경과 복구

2026-12-28 KST · [계약](../../0114-style-reload.md) · [사전 판정](../../../../plan/x07-style-reload.md) · [폼](../../../../packages/cli/examples/form/App.jsx)

임시 복사한 같은 예제에서 97531을 입력하고 마지막 버튼까지 끌었다. App.css의 배경과 마지막 버튼을 바꾸고 맨 위로 돌아왔다. 잘못된 종료 태그를 넣은 후 두 번째 색 변경으로 복구했다. 이어서 JS의 Studio를 Orbit으로 교체했다. 별도 실패 시험은 모바일 앱을 백그라운드로 보내고 웹의 style 요소를 지운 상태에서 배경색을 바꿨다.

| 단계 | Chrome 159 · Vite | Android API 37.1 AVD · Vite | iOS 26.2 Simulator · Rspack |
| --- | --- | --- | --- |
| 처음 | [338px](sw-style0.png) | [621px](a-style0.png) | [900px](i-style0.png) |
| 스타일 교체 | [동일 위치](sw-style1.png) | [동일 위치](a-style1.png) | [동일 위치](i-style1.png) |
| 맨 위 복귀 | [입력 유지](sw-style2.png) | [입력 유지](a-style2.png) | [입력 유지](i-style2.png) |
| 잘못된 종료 태그 | [경고](sw-style-error.png) | [기존 세대](sa-style-error.json) | [기존 세대](si-style-error.json) |
| 스타일 복구 | [입력 유지](sw-style3.png) | [입력 유지](a-style3.png) | [입력 유지](i-style3.png) |
| JS 교체 | [전체 리로드](sw-style4.png) | [새 프로세스](a-style4.png) | [새 프로세스](i-style4.png) |
| 교체 실패 | [새 문서](sw-style5.png) | [새 프로세스](a-style5.png) | [새 프로세스](i-style5.png) |

- [검사](verify.py)는 조사 결과의 좌표·색상·번호·세대 및 브라우저에서만 따로 읽은 시험 입력과 임의 표식을 확인한다. `python3 verify.py`로 다시 실행한다. 모바일 입력값은 앱의 캡처로 대조한다. 두 플랫폼 모두 처음 세 빌드에서 PID와 노드 번호가 같다. [Android 이벤트](sa-events.json) · [iOS 이벤트](si-events.json) · [웹 이벤트](sw-events.json). 웹 최초 실행 뒤 서버 이벤트 이름을 style-available로 분리하고 관찰기 교체 시 키를 유지했다. [최종 웹 Rspack](sw2-events.json)에서 세 번 연속 교체한 [상태](sw2-result)를 다시 확인했다.
- [개발·일반 빌드](style-builds)의 SHA-256, 스타일 응답 문자열과 교체 심볼을 대조했다. Android의 공유 라이브러리에서는 응답 문자열을, 별도의 같은 대상 정적 라이브러리에서 심볼을 대조했다. 일반 앱의 시작 화면도 [Android](android7.png)와 [iOS](ios7.png)에서 확인했다.
- CLI 41개, Rust fmt, workspace와 cli-document-preview Clippy, runtime 선별 26개와 버튼 6개, GPU FFI 44개와 fixture 203개가 통과했다. 기존 3개는 제외됐다. 처음 빈 style에 추가·전부 비우기와 소유권 불일치는 Rust 단위 검사로 확인했다. 실기기·전체 JS 상태 보존·모든 CSS 지원은 검증 범위 밖이다.
