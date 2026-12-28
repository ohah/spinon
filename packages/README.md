# JavaScript 워크스페이스

루트 [`package.json`](../package.json)의 Bun 워크스페이스에는 구현된 패키지만 추가합니다. [로컬 CLI](cli)는 생성·빌드·실행·진단 명령을 제공한다. [선택형 라우터](../spec/api/router.md)는 앱 내부 위치와 방문 기록을 관리한다. 문서 생성기인 [`@spinon/docs`](docs/package.json)는 내부 도구 패키지입니다. [React 문서 어댑터](../spec/internal/0102-react-document.md)는 비공개 검증 경로다. [Vue](../spec/api/vue.md), [Svelte](../spec/api/svelte.md)와 React 문서 어댑터는 [공통 명령 생성기](renderer/src/document.mjs)를 사용한다. Vite·Rspack 통합은 각각 실제 코드가 준비될 때 독립 패키지로 추가하며 공개 API와 지원 범위는 `spec/` 명세에 먼저 정의합니다.

예정 구조와 책임은 [모노레포 구현 계획](../docs/plans/implementation.md), 공식 지원 상태는 [상태 대장](../spec/STATUS.md)을 기준으로 합니다. 이 인덱스는 구현 또는 패키지 배포를 뜻하지 않습니다.
