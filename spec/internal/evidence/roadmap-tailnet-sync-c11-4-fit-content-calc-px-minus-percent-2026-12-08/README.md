# C11.4 `fit-content(calc(px - %))` Tailnet 미리보기 동기화

## 반영 범위

2026-12-08에 C11.4 후보의 구현 로드맵, 상태 대장, CSS 호환 표, 내부 계약 0059, 상위·세부 계획과 실행 근거를 선택 문서로 렌더링해 Tailnet 미리보기에 반영했다. 두 번째 동기화(pass02)가 최종 상태다.

- [로드맵](https://macstudio.tailed42f2.ts.net/spinon/roadmap.html)
- [세부 계획](https://macstudio.tailed42f2.ts.net/spinon/plan/c11-4-root-html-fit-content-calc-length-minus-percentage.html)
- [상위 계획](https://macstudio.tailed42f2.ts.net/spinon/plan/c11-4-grid-track-sizing.html)
- [공식 상태](https://macstudio.tailed42f2.ts.net/spinon/STATUS.html)

전체 문서 빌드는 실행하지 않았다. 고정 RSPress `2.0.22`로 선택 문서 루트만 빌드했다. GitHub Pages는 배포하지 않았다.

## 동기화와 응답 확인

두 pass 모두 49개 route를 대상으로 했고 각 pass에서 파일 39개를 갱신하고 10개는 내용이 같아 그대로 두었다. pass01은 파일 6개를 백업했고, 최종 pass02는 파일 17개를 백업했다. 교체는 임시 파일 작성·`fsync`·같은 디렉터리 원자 rename으로 진행했다. 미리보기 서버 PID `20961`은 재시작하지 않았다.

pass02의 localhost 및 Tailnet 응답 98개가 모두 HTTP 200을 반환했고, 49개 route 각각의 응답 SHA-256이 사전 검사 manifest와 일치했다. [선택 입력 manifest pass01](./selected-root-manifest-pass01.json) · [pass02](./selected-root-manifest-pass02.json) · [사전 검사 pass01](./preflight-pass01.json) · [pass02](./preflight-pass02.json) · [백업·교체 기록 pass01](./copy-and-backup-pass01.json) · [pass02](./copy-and-backup-pass02.json) · [응답 확인 pass01](./served-verification-pass01.json) · [pass02](./served-verification-pass02.json).

최초 사전 시도는 서버가 열어 둔 정적 JS 파일 때문에 변경 전 중단됐다. 해당 파일은 source와 destination hash가 같아 바꿀 필요가 없음을 확인했고, 이후 동기화기는 변경 없는 파일을 먼저 건너뛰도록 수정했다. 실패한 시도에서는 백업이나 파일 변경이 발생하지 않았다.

선택 빌드 경로는 `build/spinon-tailnet-c11-4-px-minus-percent-2026-12-08`과 `build/spinon-tailnet-c11-4-px-minus-percent-pass02-2026-12-08`이다. pass01 백업은 `/Users/yoonhb/Library/Application Support/SpinonPreviewBackups/roadmap-tailnet-sync-c11-4-fit-content-calc-px-minus-percent-2026-12-08`, pass02 백업은 `/Users/yoonhb/Library/Application Support/SpinonPreviewBackups/roadmap-tailnet-sync-c11-4-px-minus-percent-pass02-2026-12-08`에 보존했다.

## 브라우저 확인

에이전트 브라우저 Chrome 158에서 Tailnet 로드맵을 데스크톱과 모바일 viewport로 확인했다. C11.4 세부 계획 페이지와 상위·세부 계획 pass04 검토 페이지도 각각 열어 제목과 링크를 확인했고, 두 계획 검토 표 모두 20개 행을 렌더했다. pass02 로드맵 화면은 [데스크톱 1280×720](./roadmap-desktop-pass02.png), [모바일 390×844](./roadmap-mobile-pass02.png)이다.

- 데스크톱 캡처 SHA-256: `a23a31b88fbb976fc11cea50180469e2495387b8cfe26203dfe8e1e5fcb768e1`
- 모바일 캡처 SHA-256: `bcf4cc7a40c97a5a9163862618f4db7187f690cf95c1f64f9efc954f5602f7fc`
- 모바일에서 `documentElement.scrollWidth`와 `body.scrollWidth`는 모두 390px이었다. 문서 가로 overflow는 없었다.

pass01 화면도 [데스크톱](./roadmap-desktop-pass01.png), [모바일](./roadmap-mobile-pass01.png) 캡처로 남겼다. pass01 캡처는 당시 내용에 대한 기록이며 현재 상태의 증거는 pass02다.

## 범위와 한계

선택한 미리보기 route의 서버 응답 hash와 브라우저 렌더를 확인했다. 전체 RSPress 링크 검사, GitHub Pages 배포, 기능의 GPU pixel parity, CSS 전체 지원 또는 C11.4/C11 완료를 뜻하지 않는다. 공식 상태 `78/214`, C11.4/C11 미완료, 내부 계약 `0.1.0`은 유지했다.
