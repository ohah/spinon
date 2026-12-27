# 내부 인터페이스 0101 · 카운터의 웹·모바일 단일 번들

**0.1.0-draft** · S06 · [판정 기준](../../plan/s06-counter-build.md) · [빌드](../../spikes/js-compat/counter-app/bundle.mjs) · [실행 결과](evidence/s06-counter-build-2026-12-27/README.md)

## 호출과 산출물

저장소의 시험 도구에서 사용하는 내부 빌드다. Node 24와 [고정 의존성](../../spikes/js-compat/package.json)을 사용한다. Vite 8.3.1이 같은 [React 19.2.8 카운터](../../spikes/js-compat/counter.jsx)를 읽으며 macOS에서 두 결과를 한 번에 만든다.

```sh
app=spikes/js-compat/counter-app
node "$app/bundle.mjs" "$OUT/scripts" development
node "$app/web.mjs" "$OUT/scripts"
```

- 첫 인자는 새 출력 디렉터리다. 상위 경로는 호출자가 준비한다. 두 번째 인자는 development 또는 production이며 생략하면 production이다. 모바일 [패키지 빌드](../../spikes/js-compat/counter-app/README.md)에서는 SPINON_COUNTER_MODE를 통해 지정한다. 이 모드는 JS 라이브러리 선택을 바꾼다. Rust는 두 경우 모두 release다.
- index.html과 web.js는 브라우저용이다. React DOM의 createRoot가 app 요소를 소유한다. web.mjs는 저장된 웹 스크립트의 해시를 확인하고 로컬 루프백에서 해당 HTML과 JS를 실행한다. 브라우저 세션은 실행별로 분리하고 종료한다.
- mobile.js는 내장 V8용이다. 같은 바이트를 renderer.inc로 감싸 [시험 앱](0099-counter-app.md)에 연결한다. 세션이 열리면 example.counter()가 단일 루트를 마운트한다. [React 호스트](0085-react-button-host.md)는 개발 모드에서 현재 브라우저 이벤트가 없으므로 이벤트 종류 null, 시각 −1.1을 반환하고 스케줄러 이벤트를 따로 보관하지 않는다. 이 값은 측정 시각이 아니다.
- 화면 제출 전 JS의 document.documentElement.textContent와 Rust 문서의 버튼 숫자가 일치해야 한다. JS 평가 실패나 불일치가 있으면 시험 앱은 세션 오류 −2를 반환한다. 프레임 확인과 입력은 [0099](0099-counter-app.md)의 수명 규칙을 따른다.
- report.json에는 모드와 대상별 SHA-256, 포함 모듈, 전역 참조가 있다. 스크립트는 각각 ES2022 대상 IIFE 한 개다. 출력 청크 수·남은 import·React 구현·대상 모듈 혼합 여부를 검사한다. 잘못된 모드나 기존 출력 경로는 오류로 종료한다. 쓰기 중 실패하면 부분 결과가 남을 수 있다. 결과는 호출자 소유이며 새 경로로 재시도한다.

일반 앱 진입점이나 CSS 자원, 정식 매니페스트, 청크 로더, HMR, OTA와 공개 CLI는 제공하지 않는다. 상호작용과 이름 비교는 고정 카운터에 한정한다.
