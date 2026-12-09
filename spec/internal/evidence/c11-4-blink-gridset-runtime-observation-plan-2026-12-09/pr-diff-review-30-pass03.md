# C11.4 고정 GN 프로필·resource snapshot PR diff 검토

**검토 범위:** C11.4 Blink 관측 plan, pass03 host snapshot, pass06 plan 검토 문서

| # | 독립 검토 관점 | 판정 |
|---:|---|---|
| 1 | 변경 파일이 이 계획·증거 세 건으로 제한됐는가 | 통과 — 제품 코드와 다른 roadmap 문서는 수정하지 않았다. |
| 2 | 계획의 이전 Chrome 기준선 결과가 바뀌었는가 | 통과 — 기존 pass01 scene 수와 mismatch 표본을 변경하지 않았다. |
| 3 | 고정 Chromium revision이 모든 새 링크와 일치하는가 | 통과 — build/debug/target 문서가 모두 `6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f`를 가리킨다. |
| 4 | macOS와 arm64 값이 현재 host와 일치하는가 | 통과 — 현재 `arm64` host snapshot과 맞춘다. |
| 5 | `target_os = "mac"` GN 문법이 올바른가 | 통과 — pinned GN source에서 target OS 인자와 Mac host 기본 경로를 확인했다. |
| 6 | `target_cpu = "arm64"`가 pinned Mac target에 유효한가 | 통과 — pinned GN 기본 설정은 Mac에서 arm64를 선택하며 profile도 이를 명시한다. |
| 7 | `is_debug`와 `is_component_build`가 문서 설명과 맞는가 | 통과 — pinned Mac 안내의 Debug/component 기본 조합을 명시했다. |
| 8 | `symbol_level = 1` 설명이 기능을 과장하는가 | 통과 — backtrace 가능 수준으로 한정하고 실제 sizing 값은 trace에 기록한다. |
| 9 | official build 또는 Google branding을 잘못 켰는가 | 통과 — 두 GN 인자를 false로 고정한다. |
| 10 | target label이 pinned BUILD 파일의 macOS target을 가리키는가 | 통과 — `content_shell` mac app bundle 정의와 연결된다. |
| 11 | GN 출력 경로가 source checkout 밖을 가리키는가 | 통과 — `out/C11BlinkObserve`로 고정했고 checkout 내부 output이다. |
| 12 | GN profile을 빌드 허가처럼 표현했는가 | 통과 — profile만으로 fetch·GN·build를 허용하지 않는다고 명시한다. |
| 13 | source/DEPS checkout 크기를 근거 없이 수치화했는가 | 통과 — 미측정으로 남기고 다른 OS·설정의 수치 대입을 금지한다. |
| 14 | build peak intermediate/output을 최종 앱 크기로 대체했는가 | 통과 — clean target peak를 별도 입력으로 요구한다. |
| 15 | baseline·instrumented artifact와 trace 보존 공간을 누락했는가 | 통과 — 각 항목은 미측정 resource gate로 유지한다. |
| 16 | local reserve의 값이 정해졌다고 잘못 보고했는가 | 통과 — 수치가 미정임을 pass06 검토에도 blocker로 남긴다. |
| 17 | 같은 free-space 값을 APFS와 `df`에서 합산했는가 | 통과 — 계층별 값을 분리 기록한다. |
| 18 | KiB·GiB·GB 변환에 오류가 있는가 | 통과 — `76,337,696 KiB`는 약 `72.80 GiB`, APFS는 `78.17 GB`다. |
| 19 | host snapshot의 시각과 기록된 수치가 이번 관찰과 맞는가 | 통과 — `2026-12-09 13:36:54 KST` 측정값을 새 pass03으로 기록한다. |
| 20 | 이전 pass02 snapshot을 덮어썼는가 | 통과 — pass02는 보존하고 pass03을 별도 파일로 추가했다. |
| 21 | repo-local depot_tools의 revision을 다른 checkout과 혼동했는가 | 통과 — 기록한 revision은 `build/depot_tools`에서 읽었다. |
| 22 | Chromium source checkout이나 Content Shell binary가 이미 있다고 가정하는가 | 통과 — repo-local `build/` 검색 결과에서 찾지 못했다고 범위를 한정한다. |
| 23 | 이번 변경 중 source fetch·GN generation·build를 실행했는가 | 통과 — 실행하지 않았고 gate는 닫혀 있다. |
| 24 | 유효성 검사를 테스트 결과로 과장했는가 | 통과 — 문서 검토·hash·용량 관찰만 기록하며 제품 테스트 통과를 주장하지 않는다. |
| 25 | C11.4 또는 CSS Grid 완료 상태를 바꿨는가 | 통과 — 미완료 상태를 유지한다. |
| 26 | 공식 완료 수 `78/214`를 늘렸는가 | 통과 — 변경하지 않는다. |
| 27 | 내부 계약 숫자 버전을 올렸는가 | 통과 — `0.1.0`을 유지한다. |
| 28 | PR로 GitHub Pages나 외부 게시를 실행하는가 | 통과 — 게시 스크립트나 Pages 설정을 수정하지 않는다. |
| 29 | 기존 사용자 변경 또는 Spinon source/evidence를 삭제했는가 | 통과 — 새 evidence만 추가하며 사용자 WIP와 기존 자료를 보존한다. |
| 30 | 남은 미확정 지점이 명확하고 실행 차단으로 연결되는가 | 부분 통과 — 동일 target peak와 reserve 값이 없다. 이 문서가 그 사실을 숨기지 않고 다음 실행 gate로 연결한다. |

## 결론

문서 변경은 고정 GN profile, 현재 자원 snapshot, 미측정 항목의 경계를 일치시킨다. local reserve와 target byte budget은 여전히 미확정이므로 이 PR은 Chromium fetch·GN generation·build를 승인하지 않는다.
