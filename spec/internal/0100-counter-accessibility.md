# 내부 인터페이스 0100 · 화면이 확인된 카운터의 접근성

**0.1.0-draft** · S07 · U08 · [사전 기준](../../plan/s07-counter-accessibility.md) · [실행 근거](evidence/s07-counter-accessibility-2026-12-27/README.md)

[0099의 시험 앱](0099-counter-app.md)에서 확인에 성공하면 해당 프레임의 숫자를 접근성 이름으로 쓴다. 별도의 버튼 문구를 덧붙이지 않는다. 예를 들어 `<button onClick={increment}>2</button>`의 웹 이름은 `2`이며 모바일에서도 같다. 노출 영역은 글자 외곽이 아니라 렌더러가 선택하는 버튼의 물리 픽셀 상자 전체다. 새 화면 제출·표면 교체·앱 비활성화 때 기존 요소를 제거한다. 승인되지 않은 화면에는 새 요소를 만들지 않는다.

- [Android](../../spikes/js-compat/counter-app/CounterActivity.java)는 그림을 추가하지 않는 View 한 개를 사용한다. 클래스 이름은 android.widget.Button, 설명은 숫자이며 영역은 물리 픽셀 단위다. 손가락 입력은 기존 GLES 뷰로 통과시킨다. 접근성 클릭은 현재 View·세대·프레임이 모두 일치할 때만 직렬 작업자로 보낸다.
- [iOS](../../spikes/js-compat/counter-app/ios.mm)는 UIAccessibilityElement의 버튼 특성·라벨을 지정하고 영역을 UIView 지점으로 바꾼다. 접근성 활성화 요청 때 컨테이너가 사라졌거나 비활성·세대 교체·프레임 불일치이면 NO를 반환한다. YES는 UI가 요청을 보낸 결과다.
- [공통 작업자](../../spikes/js-compat/counter-app/host.h)의 Activate는 프레임을 재검사하고 해당 상자 중심으로 누르기와 떼기를 전달한다. 전달 성공과 React의 변경은 별도로 확인한다. 다른 노드의 탐색 순서, 중첩된 컨테이너, 확대 변환, 음성 출력, 키보드 탐색은 정의하지 않는다.
