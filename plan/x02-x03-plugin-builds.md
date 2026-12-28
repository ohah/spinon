# X02·X03 · 독립 번들러 설정과 청크 개발 서버

2026-12-28 · 0.1.0-draft · [Vite JavaScript API](https://vite.dev/guide/api-javascript.html#build) · [Rspack JavaScript API](https://rspack.rs/api/javascript-api/) · [그래프](../spec/internal/0124-embedded-graph.md)

- React 문서 프로젝트에 CLI와 독립적으로 Vite 8.3.1의 build, Rspack 2.2.7의 compiler.run과 close를 호출한다. 플러그인과 고정 설정, 출력 검사를 한 빌드 단위로 반환한다. Vite는 write를 끄고 Rspack은 shouldEmit에서 일반 출력을 막는다. 검증된 설정, 진입점, 경계 진단과 최종 원본 해시를 확인한다. 다른 빌드 결과의 혼입과 같은 출력 경로의 덮어쓰기를 막는다.
- Node 24.20.0, React 19.2.8에서 글꼴·이미지·CSS·동적 JS가 있는 [문서 입력](../packages/cli/scripts/check-embedded.mjs)을 사용한다. 독립 빌드와 CLI 빌드의 JS·맵·HTML·리소스별 길이 및 SHA-256, 그래프 연결이 같아야 한다. 임시 ID와 소요 시간은 제외한다. 두 번들러 간 파일명과 개수 차이는 허용한다. 구문 오류, 계산형 동적 요청, 미지원 프레임워크와 출력 충돌을 검사한다.
- 개발 중에는 청크 단위의 완전한 세대를 만든다. 웹은 루프백 주소에 해당 세대의 파일만 제공하고 모바일은 전용 가상 장치에 로컬로 전달한다. 구문 오류가 있으면 기존 세대를 유지한다. 수정 후 재시작과 상태 초기화, 늦게 요청한 모듈이 새 세대의 코드인지 대조한다. Chrome 159와 Android 37.1 AVD 및 iOS 26.2 시뮬레이터에서 두 번들러를 실행한다.
- 임의 플러그인 순서와 설정 병합, 순환 HMR, 외부 네트워크 전송, 서명 OTA와 실기기 설치는 별도다.

## 지연 모듈 원본 진단

초기 검사에서 청크 개발 앱의 기존 진단에는 파일 정보가 없어 app.js가 아닌 모듈의 좌표를 결정할 수 없었다. 웹에서 현재 세대의 파일명, 모바일에서는 V8이 부여한 실제 모듈 ScriptId와 매니페스트 순번을 대조한다. 거짓 sourceURL, 미등록 순번, 오래된 세대나 모듈 정보 없는 좌표는 원본 파일로 추정하지 않는다. 지연 파일의 첫 행 콘솔 호출이 탭 이후에만 label.js의 해당 행으로 나타나야 한다. 두 번들러의 개발용 웹, Android AVD와 iOS 시뮬레이터에서 세대별로 대조하고 본문과 절대 경로가 남지 않는지 확인한다.
