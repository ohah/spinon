# PR #1401 병합 후 문서·로드맵 동기화

## 반영 내용

PR [#1401](https://github.com/ohah/spinon/pull/1401)은 `2026-12-08T03:01:54Z` Rebase and merge됐고 merge SHA는 `2889eae70440f0a36e05b142376be51868b3155f`다. 상위 계획, 세부 계획, CSS 지원표, 상태 대장, 내부 계약 0059 및 공개 로드맵을 실제 병합 결과에 맞췄다. 제한 AST와 7개 신규 accepted scene의 범위를 기록하고 C11.4/C11 미완료, 공식 `78/214`, 내부 계약 `0.1.0`은 유지했다.

## 선택 문서 빌드와 Tailnet 동기화

RSPress `2.0.22`로 선택 문서 루트만 빌드했다. 전체 문서 빌드가 아니며 GitHub Pages는 배포하지 않았다. 최초 병합 내용 반영은 [pass03 빌드·manifest·응답 영수증](./rspress-build-pass03.log)과 동기화 자료에 보존했다. pass05 계획 상태 검토 링크까지 추가한 최종 상태는 [pass04 빌드](./rspress-build-pass04.log), [선택 입력 manifest](./selected-root-manifest-pass04.json), [사전 검사](./preflight-pass04.json), [백업·교체 기록](./copy-and-backup-pass04.json), [응답 검증](./served-verification-pass04.json)에서 확인할 수 있다.

최종 pass04는 85개 선택 파일에서 57개 route를 만들었다. 47개 route를 갱신하고 10개는 내용이 같아 그대로 두었다. 변경 전 파일 21개를 `/Users/yoonhb/Library/Application Support/SpinonPreviewBackups/roadmap-tailnet-sync-c11-4-fit-content-calc-px-minus-percent-pass04-2026-12-08`에 보존했다. Localhost와 Tailnet의 route별 응답 114개가 모두 HTTP 200이었고, 응답 SHA-256은 source manifest와 모두 일치했다([실행 요약](./publication-summary-pass04.log)). 미리보기 서버 PID `20961`은 재시작하지 않았다.

pass03은 53개 route 중 43개를 갱신하고 10개를 유지했으며, 변경 전 파일 19개를 별도 pass03 백업에 보존했다. 해당 106개 응답도 HTTP 200과 source hash 일치를 확인했다. 최종 pass04 선택 root에는 새 plan pass05 및 PR 변경분 검토 문서 route를 포함했다. 전체 RSPress 링크 검사, 전체 docs tree 게시 또는 기능의 GPU pixel parity를 주장하지 않는다.

## 브라우저 확인

Agent Browser의 HeadlessChrome `158`에서 공개 로드맵, 세부 계획과 검토 route를 열었다. 화면의 PR 번호와 merge SHA, 두 개의 병합 후 plan review 링크를 확인했다. 세부 계획 검토 표는 20행, PR 변경분 검토 표는 30행으로 렌더됐다. 모바일 viewport `390×844`에서 문서 가로 폭은 `390px`이었고 가로 overflow가 없었다.

- 최신 데스크톱 `1280×720`: [pass04 화면](./roadmap-desktop-pass04.png), SHA-256 `85b7e6f1a55875de20efd784ad2074bfd4c0f0c1d1d5c8e2308004c928f36a`
- 최신 모바일 `390×844`: [pass04 화면](./roadmap-mobile-pass04.png), SHA-256 `f4599e809f6afb8716b48d7e6f0e3e04540f6bcf5011f23d9c8e3eaf26676e86`
- pass03의 최초 post-merge 화면은 [데스크톱](./roadmap-desktop-pass03.png)과 [모바일](./roadmap-mobile-pass03.png)에 기록했다. 모바일 화면 위쪽은 두 pass 사이 동일했고, 새 plan review 링크는 화면 아래 문단에 추가됐다.

이 확인은 선택 문서 route의 HTTP/hash 및 화면 렌더를 확인한 것이다. 전체 문서 사이트 배포나 GitHub Pages 동기화는 수행하지 않았다.
