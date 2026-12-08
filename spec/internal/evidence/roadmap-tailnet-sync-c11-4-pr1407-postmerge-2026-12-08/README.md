# PR #1407 병합 후 상태 문서·Tailnet 동기화

## 병합 상태

PR [#1407](https://github.com/ohah/spinon/pull/1407)은 `2026-12-08T13:22:37Z` Rebase and merge됐고 merge SHA는 `0fc1b085854bba620b32d9b3db91c223c6f51f09`다. 로컬 `main`을 해당 원격 SHA로 fast-forward했다. C11.4/C11 미완료, 공식 `78/214`, 내부 계약 `0.1.0`은 유지했다.

## Tailnet 동기화

RSPress `2.0.22`로 현재 병합 상태의 선택 문서 root 60개 파일을 빌드했다. 입력 목록과 hash는 [선택 root manifest](./selected-root-manifest.json), raw log/JSON 43개 전달 기록은 [raw evidence asset manifest](./raw-evidence-assets.json), 빌드 출력은 [RSPress build log](./rspress-build.log)에 있다. 전체 문서 tree는 빌드하거나 배포하지 않았다.

선택 사이트 81개 경로에서 70개를 교체하고 내용이 같던 11개는 유지했다. 교체 전 파일 5개를 `/Users/yoonhb/Library/Application Support/SpinonPreviewBackups/roadmap-tailnet-sync-c11-4-pr1407-postmerge-2026-12-08`에 보존했다. 변경 전 응답 140건을 대조했고, 반영 후 localhost와 Tailnet의 경로별 응답 162건은 모두 HTTP 200이며 선택 source와 SHA-256이 일치한다. [사전 검사](./preflight.json), [백업·교체 기록](./copy-and-backup.json), [서빙 응답 검증](./served-verification.json), [요약](./publication-summary.log), [후속 변경 검토](./post-merge-doc-sync-review-30.md)를 참조한다.

Tailnet backend는 `Running`, 미리보기 서버 PID `20961`이었다. 서버를 재시작하지 않았으며 GitHub Pages 배포도 하지 않았다. 동기화는 선택 파일만 원자적으로 교체했고, 기존 서버와 다른 문서 경로는 그대로 두었다.

## 브라우저 확인

Agent Browser의 Chrome에서 [공개 로드맵](https://macstudio.tailed42f2.ts.net/spinon/roadmap.html)을 열어 PR #1407의 병합 시각·SHA·지원 경계·검증 링크를 확인했다. 계획 review 표는 20행, 구현/runtime review 표는 20행, PR diff review 표는 30행으로 렌더됐다. 각 페이지 제목과 route도 확인했다.

모바일 viewport `390×844`에서 문서 너비는 `390px`, PR 카드 너비와 내부 scroll width는 `362px`로 가로 overflow가 없었다. 데스크톱은 `1280×720`에서 확인했다.

- [데스크톱 로드맵 캡처](./roadmap-desktop-card.png), SHA-256 `500bb496887e36d1971db0a7086cdfcae18b70860ef56b78f203725e01656611`
- [모바일 로드맵 캡처](./roadmap-mobile-card.png), SHA-256 `8b7ea39837b89c3f923c0107cc245289dae799401b90ac3bca5ef44943281df6`

빠른 링크: [로드맵](https://macstudio.tailed42f2.ts.net/spinon/roadmap.html) · [복구 계획](https://macstudio.tailed42f2.ts.net/spinon/plan/c11-4-root-html-one-fit-row-span-legacy-zero-control-auto.html) · [계획 검토](https://macstudio.tailed42f2.ts.net/spinon/plan/c11-4-root-html-one-fit-row-span-legacy-zero-control-auto-plan-review-pass03-20.html) · [구현 근거](https://macstudio.tailed42f2.ts.net/spinon/internal/evidence/c11-4-root-html-one-fit-row-span-legacy-zero-control-auto-runtime-2026-12-08/README.html) · [구현/runtime 검토](https://macstudio.tailed42f2.ts.net/spinon/internal/evidence/c11-4-root-html-one-fit-row-span-legacy-zero-control-auto-runtime-2026-12-08/implementation-runtime-review-20.html) · [PR diff 검토](https://macstudio.tailed42f2.ts.net/spinon/internal/evidence/c11-4-root-html-one-fit-row-span-legacy-zero-control-auto-runtime-2026-12-08/pr-diff-review-30.html)
