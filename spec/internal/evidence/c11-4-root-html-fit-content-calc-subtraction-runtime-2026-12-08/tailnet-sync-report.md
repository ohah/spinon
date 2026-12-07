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

## PR #1399 병합 뒤 선택 문서 동기화

- 동기화 기준은 main의 PR [#1399](https://github.com/ohah/spinon/pull/1399), merge SHA `0e51985153e0279f7ea1b8e405cccb9a6a7c2d18`이다. 상태 대장, 내부 구현 인덱스, 실행 근거와 로드맵을 병합 상태로 고쳤다. C11.4/C11 미완료, `78/214`, 계약 `0.1.0`은 유지한다.
- 일반 저장소 전체 RSPress 빌드는 다른 내부 근거의 JSON·로그 dead link와 근거 디렉터리의 설정 TypeScript route 오류로 실패했다. 이 실패를 이번 문서의 통과나 저장소 전체 링크 검증으로 보지 않는다. 선택한 문서 입력만 만든 RSPress 2.0.22 빌드는 성공했으며 dead-link 검사는 끈 상태다. 별도 JSON에 기록한 URL·해시는 선택 경로만 확인한 결과다.
- 로드맵 HTML은 원본 정적 파일로 복사하고 Markdown 문서는 RSPress 빌드 결과를 복사했다. 별도 JSON에 기재한 Tailnet 응답은 HTTP `200`이며 원본·미리보기 파일·응답 본문 SHA-256이 일치한다. `tailnet-sync-report.html`도 HTTP `200`과 본문 해시를 확인했으나 자기 보고서 안에서 해시를 참조하지 않는다.
- 에이전트 브라우저에서 로드맵의 최근 병합 카드와 칸반 상태를 확인했다. GitHub Pages는 배포하지 않았다.
- 상태 목록의 들여쓰기를 바로잡아 `STATUS.html`과 `spec/STATUS.html`을 포함한 선택 경로 13개를 RSPress 2.0.22로 다시 빌드하고 동기화했다. 저장소 전체 빌드·링크 검증은 아니다.

정확한 Tailnet 경로별 원본·미리보기·HTTPS 응답 SHA-256과 HTTP 상태는 [별도 해시 manifest](./tailnet-postmerge-route-hashes.json)에 기록한다. 이 별도 JSON은 보고서가 기록하는 해시에 영향을 주지 않도록 선택 RSPress 입력에서 제외하고 Tailnet에 원본 파일로 복사한다. 보고서 HTML 자체도 HTTP `200`과 원본 빌드·미리보기·Tailnet 응답 간 해시 일치를 확인했다.

![PR #1399 병합 후 로드맵 캡처](./tailnet-roadmap-postmerge-pass01.png)
