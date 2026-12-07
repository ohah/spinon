# C11.4 제한 slice Tailnet 미리보기 동기화 보고서

- 확인일: 2026-12-08
- 미리보기: `https://macstudio.tailed42f2.ts.net/spinon/`
- 문서 서버 프로세스를 재시작하지 않고 기존 Tailnet 미리보기 저장소만 갱신했다.
- GitHub Pages는 배포하지 않았다.

## 응답 해시

아래 SHA-256은 미리보기 저장 파일과 Tailnet HTTPS 응답 본문을 각각 계산해 대조했다. 전부 HTTP `200`이며 해시가 일치했다. 계획 해시는 `59cfe43f712a632dc1772f44ed6a02c6c4f88b939b9c9506bc0ae4953878614d`이며 계획 pass04와 source manifest의 참조를 일치시켰다.

| 경로 | SHA-256 |
|---|---|
| `roadmap.html` | `adba7db68d06b8d769c9ac8e81681eb4a03bf36be234d1bbbd365fdcb3871d90` |
| `plan/c11-4-root-html-fit-content-calc-subtraction.html` | `0ab8ff8b2ff4adce1deee50df692143ea1f2ee76797114bf53adc54aaae687fc` |
| `plan/c11-4-root-html-fit-content-calc-subtraction-plan-review-pass04-20.html` | `984499d380f022eaf1bfc709692c08c59f84c2128b9775100cd5ec8ee9756ca3` |
| `spec/internal/evidence/c11-4-root-html-fit-content-calc-subtraction-precomparison-2026-12-08/README.html` | `efc4e69a0e192419153c41dc70edf19fa4ce9d3dfcd62a8c34bcef3ad5ec6c97` |
| `spec/internal/evidence/c11-4-root-html-fit-content-calc-subtraction-runtime-2026-12-08/README.html` | `b7de0c90fc532ba00e7e32034c374633ae69c2bce908c75a2288fd2ea3aa49c0` |
| `spec/internal/evidence/c11-4-root-html-fit-content-calc-subtraction-runtime-2026-12-08/implementation-runtime-review-20-pass01.html` | `149112c4699fcd01430c44a4260c3f2a70325e5d9e47f68a408b4b4de89b27b3` |
| `spec/internal/evidence/c11-4-root-html-fit-content-calc-subtraction-runtime-2026-12-08/source-manifest.json` | `4ba4eda3e302b56968fd97b0b4951d38a28784b8a7ac2d90f0d9326309e66266` |
| `STATUS.html` | `62c8c1636428ea371189572ead522c086981ca7854f13857b5d352a393c61953` |

## 브라우저 확인

에이전트 브라우저에서 로드맵의 C11.4 카드, 계획, 계획 pass04, 비교 모델, 실행 근거, 구현/runtime pass01, 공식 상태 경로를 확인했다. 계획 pass04와 구현/runtime pass01은 각 20행의 검토 표가 렌더링됐다. 구현/runtime 링크를 RSPress의 실제 `/spec/internal/` 경로로 바로잡아 404 화면을 피했다.

![Tailnet 로드맵 캡처](./tailnet-roadmap.png)

![Tailnet 계획 검토 pass04 캡처](./tailnet-plan-review-pass04.png)

캡처는 문서 페이지가 브라우저에서 렌더링되는 증거이며 레이아웃 픽셀 동등성 검증은 아니다.
