# U08·X16 · Android 접근성 링크의 역할과 활성화

2026-12-28. [아홉 요소의 초기 관찰](../spec/internal/evidence/x16-html-2026-12-28/README.md)에서 같은 링크를 Chrome은 link, Simulator는 AXLink, Android는 Button으로 보고했다. Android의 새 비교는 접근성 서비스가 받아 보는 노드의 텍스트 범위와 활성화 경로를 확인한다.

- 전용 Android 37.1 AVD에 Vite와 Rspack의 [출석 기록](../packages/cli/examples/record/App.jsx) 프로덕션 빌드를 설치한다. 변경 전후의 앱을 대상으로 별도의 테스트 패키지에서 UiAutomation으로 이름·클래스·클릭 가능한 텍스트 범위와 상태를 확인한다.
- 저장은 Button으로 유지한다. 다시 쓰기는 TextView의 전체 문구에 ClickableSpan 하나가 있어야 하며 버튼으로 노출되거나 같은 문구가 두 번 붙으면 실패다. 실제 저장 뒤 OS에서 받은 텍스트 범위를 활성화하면 다시 초기 상태가 되어야 한다. 테스트가 다른 창·대상을 만나면 입력하지 않는다. URL 이동을 추가하지 않는다.
- X16과 동일한 다섯 단계 터치 검사도 다시 실행한다. 일반 터치와 접근성 활성화는 따로 판정한다. TalkBack이 어떤 문구로 읽는지와 실기기 결과는 이 범위 밖이다.
