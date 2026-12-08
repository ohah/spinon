# PR #1409 계획 갱신 Tailnet 미리보기 동기화

## 반영

PR #1409 병합 후 갱신된 one-fit mixed-minimum 재검증 계획, pass02 계획 검토, PR #1407 회귀 근거와 비교 자료를 사용자 지정 Tailnet 미리보기에 반영했다. 페이지를 선택된 RSPress root에서 생성했으며 GitHub Pages는 배포하지 않았다.

- 공개 미리보기: https://macstudio.tailed42f2.ts.net/spinon/plan/c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum.html
- 선택된 root: `build/spinon-tailnet-c11-4-plan-pr1409-2026-12-08/root`
- 복사한 미가공 근거 파일: 62개
- 동기화 대상: 119개 경로. 새 파일·변경 파일 43개, 동일 내용 76개
- 변경 전 대상 파일 백업: 18개. 서버 재시작: 없음
- 로컬과 Tailnet 두 endpoint에서 각 경로를 확인: 238/238 HTTP 200 및 SHA-256 일치
- Tailnet backend: Running. 미리보기 서버 PID 20961

## 브라우저 확인

Agent Browser 0.31.1에서 계획 페이지를 열어 제목과 상태를 확인했다. Desktop 1440×900 뷰포트와 mobile 390×844 뷰포트 모두 문서 가로폭이 viewport와 같고 가로 넘침이 없었다. 전체 페이지 캡처와 값은 [브라우저 검증 JSON](./agent-browser-verification.json)에 있다. 검증 뒤 브라우저 세션을 닫았다.

![Desktop 전체 페이지](./tailnet-plan-desktop.png)

![Mobile 전체 페이지](./tailnet-plan-mobile.png)

## 원본 실행 자료

- `preflight.json`: 서버·Tailscale 상태, 변경 전 응답과 원본 파일 목록
- `copy-and-backup.json`: 원자적 복사 결과와 변경 전 백업 경로
- `served-verification.json`: 로컬 및 Tailnet 응답별 HTTP 상태, 크기, SHA-256
- `raw-evidence-assets.json`: 선택 페이지에 복사한 근거 파일 목록과 해시
- `prepare-selected-root.mjs`, `rspress.config.ts`, `copy-raw-evidence-assets.mjs`, `sync-selected-site.mjs`: 재현용 선택 빌드·동기화 도구
