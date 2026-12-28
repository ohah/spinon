# J11 · class 속성과 토큰 목록

2026-12-28 · 0.1.0-draft · [기준](https://dom.spec.whatwg.org/#interface-domtokenlist) · [앞선 목록 검사](j11-dom-collections.md)

- 구현 전 빈 페이지와 실제 앱에서 같은 함수를 실행한다. Chrome 159의 관찰값과 WHATWG DOM의 DOMTokenList, classList의 SameObject·PutForwards 규칙을 기준으로 한다. Android 17 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator와 웹에서 Vite 8.3.1·Rspack 2.2.7, Node 24.20.0, React 19.2.8의 프로덕션 번들을 쓴다.
- 분리된 요소의 속성 부재와 빈 값, 중복·순서·대소문자, ASCII 공백과 그 밖의 문자, 원문 value와 직렬화, 값 대입, 반복과 순번을 확인한다. add·remove·toggle·replace의 반환값과 속성, 명시한 undefined와 강제 값, 누락 인수·Symbol·빈 토큰·잘못된 수신자, 변환 중 재진입과 예외 뒤 보존을 대조한다. 새 타이머에서 보관한 목록을 다시 읽는다.
- 두 번의 실제 버튼 입력에서 행마다 값·순서·예외 이름이 모두 맞아야 한다. 잘못된 인수 목록과 호스트 커밋 거부로 일부만 반영되는 일이 없어야 한다. 별도 복제본에 의존하지 않고 속성 API 및 className과 양방향으로 동기화한다. 레이아웃과 CSSOM, 실기기, GC 시점은 판정에서 제외한다.
- Chrome 159는 class 속성이 없을 때 인수 없는 add()가 빈 속성을 만들었다. 속성이 없고 토큰도 없으면 갱신을 종료하는 표준과 차이가 있다. 비공개 구현에서는 Chrome의 관찰값을 따른다. 같은 상태에서 remove('x')는 속성을 만들지 않았다.
