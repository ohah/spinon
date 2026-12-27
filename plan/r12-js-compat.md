# R12 · J01 비교 계획

- 기준은 저장소의 V8 고정 revision과 대상별 GN 설정, ECMAScript의 값·순서, React reconciler 0.33.0과 scheduler 0.27.0의 production 원본이다. 독립적인 웹 대조군은 같은 React 19.2.8 카운터의 React DOM과 Chrome이다. CSS 번들러 실험과 같은 Vite 8.3.1로 별도 빌드한다. 라이브러리 버전은 실험 입력이다.
- [실험](../spikes/js-compat/)에서 웹과 모바일의 단일 IIFE마다 실제 모듈과 자유 식별자를 수집한다. 개발용 코드, 외부 import, Node 전역 의존, 모바일 react-dom 혼입은 실패다. 정적 참조와 실제 호출은 별도로 기록한다.
- 같은 요소의 초기 0, 클릭 후 1, 제거를 확인한다. 모바일은 메모리 호스트로 reconciler의 실제 commit과 이벤트를 확인한다. 스케줄러는 즉시 작업, 취소, 이어지는 작업, 지연 작업을 구분한다. 작업 큐를 빼면 어디서 실패하는지, 타이머만 있을 때와 MessageChannel 또는 setImmediate까지 있을 때 어떤 경로를 선택하는지 원본과 대조한다. 테스트 큐로 제품 API 지원을 판정하지 않는다.
- Android ARM64 AVD 및 iOS ARM64 시뮬레이터에서 같은 native/v8 어댑터로 평가한다. 다음 평가에 진입할 때 Promise 반응 순서, Map·Set의 중복 키와 순서, 같은 ArrayBuffer를 공유하는 뷰의 값, 고정 UTC 시각, globalThis의 동일성을 대조한다. ICU를 끈 환경은 Intl 부재를 예상한다. 지역화 문자열을 제품 계약으로 고정하지 않는다. 실제 호스트의 전역 유무를 큐 주입 전에 수집한다.
- 원본 결과와 재실행 방법을 함께 남긴다. 실기기, 앱 UI, 제품 어댑터, 스레드 양보, 전체 웹 표면과 Fetch 제공 여부는 이 실험의 판정 범위에서 제외한다.
