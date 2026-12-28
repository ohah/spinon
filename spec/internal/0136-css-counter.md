# 0136 · 단일 번들 카운터의 문서 읽기와 CSS

2026-12-28 · 0.1.0-draft · S06·S10 · [계획](../../plan/s10-css-counter.md) · [실행](evidence/s10-css-counter-2026-12-28/README.md)

## 실행

비공개 [개발 CLI](../api/cli.md)에서 같은 [React 카운터](../../packages/cli/examples/counter/App.jsx)와 [CSS](../../packages/cli/examples/counter/App.css)를 읽는다. 아래 명령의 web을 android 또는 ios로 바꾸고 --device로 가상 기기를 고른다. --bundler는 vite 또는 rspack이다. 모바일 개발 세션은 앱을 설치하고 종료할 때 정리한다.

```sh
node packages/cli/src/main.mjs dev --project packages/cli/examples/counter --platform web --bundler vite
```

- [빌드](../../packages/cli/src/bundle.mjs)는 App.css를 HTML style로 넣는다. 각 대상의 초기 앱 코드는 app.js 한 개다. 소스맵과 껍데기 HTML, 개발 서버가 추가하는 진단 코드까지 한 파일이라는 뜻은 아니다. HTML은 웹의 브라우저 또는 모바일의 루트 문서 입력으로 전달된다. 개발용 위치 정보는 앱의 속성 계약과 구분한다.
- 웹은 React DOM, 모바일은 React reconciler와 스피논 문서 렌더러를 사용한다. 모바일은 JS에서 바꾼 상태를 렌더러가 문서에 커밋하고 Stylo·Taffy와 GPU 호스트가 새 화면을 만든다. 양쪽 앱은 버튼 콜백에서 현재 커밋을 동기 조회하고 그 뒤에 카운트를 바꾼다. 상태 변경 호출 직후 커밋을 기다리지 않고 읽은 결과는 판정하지 않는다.
- 이 문서의 body 바로 아래 첫 자식은 main#app이다. firstChild·nextSibling·parentNode를 따라가며 같은 노드 객체, localName·id·className·getAttribute와 nodeType·textContent를 비교한다. 기대 구조나 값이 다르거나 읽기 중 예외가 발생하면 앱은 조회 실패를 표시한다. 두 번째 클릭으로 완료 상태가 되면 버튼은 비활성이다. 세 번째 입력으로 누계를 바꾸지 않는다.
- 고정 너비와 안쪽 여백을 적용한 블록 안에서 행을 Flex로 배치한다. 제목의 아래 여백과 행의 가로 양끝·세로 중앙 정렬이 상자에 반영된다. 글자색은 상속하거나 버튼에서 명시하며 글꼴 크기를 CSS px로 지정했다. 상태별 클래스는 버튼 배경색을 바꾼다. [화면 조사](0113-document-inspect.md)에서 웹은 CSS px를 쓰고 모바일의 물리 픽셀 상자는 배율로 나누며 글꼴 크기·상자 모델은 이미 CSS 단위다.
- CSS 파일 크기나 UTF-8, 스타일 종료 태그 오류는 PROJECT다. 개발 빌드가 실패하면 성공한 화면으로 기록하지 않는다. 미지정 배경은 웹의 투명색과 모바일의 null로 나타날 수 있다. 이 예제는 글리프 모양·기본 글꼴·포커스 스타일, 임의 Flex 및 DOM 호환성, 정식 출시를 보장하지 않는다.
