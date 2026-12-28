# D06 · 저장소 회귀 검사 실행

2026-12-29 · 0.1.0-draft · [계획](../../../../plan/d06-host-regression.md) · [실행 범위](../../../../tools/ci/README.md) · [워크플로](../../../../.github/workflows/regression.yml)

macOS ARM64에서 고정한 버전으로 bun install --frozen-lockfile --ignore-scripts와 bun run test:ci를 실행했다. [표준 출력에서 추린 결과](summary.txt)는 Rust 438개, Bun 23개, Node 69개와 적합성 검사기 7개가 통과했다. 개발용 발행과 수신은 임시 키와 로컬 주소로 수행했다. 이전에 수집한 12개 시나리오의 판정을 재현했다. 모바일 글꼴과 웹 터치 차이가 남아 있다. 전체 적합성은 미충족이다.

[실패 경로](interruption.txt)는 임시 디렉터리의 대역 실행 파일을 PATH 앞에 두고 각각 별도로 실행했다. Node가 24.19.0을 반환하면 버전 단계에서 종료했다. Cargo가 37을 반환하거나 SIGTERM으로 종료되면 셸은 37과 143으로 종료했고 그 뒤 단계를 실행하지 않았다. 절대 경로는 제거했다. [actionlint 버전](actionlint.txt)에서 워크플로 구문 검사를 통과했다.

이 자료는 자동화에 넣은 명령을 로컬에서 검증한 결과다. GitHub 실행 상태는 해당 커밋의 Actions에서 확인한다. 에뮬레이터·시뮬레이터 재실행, 실기기 측정, 배포와 실제 서버 복구는 포함하지 않는다.
