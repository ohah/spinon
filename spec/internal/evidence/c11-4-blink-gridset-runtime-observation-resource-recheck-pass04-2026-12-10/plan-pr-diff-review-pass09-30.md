# C11.4 Blink 자원 관문 계획 PR 변경분 검토

**기준:** `main` / `origin/main` `3779f993da6f5703c833c01fe9058b132043669f`

**대상:** C11.4 Blink GridSet 계획, pass09 계획 검토, `spec/STATUS.md`, pass04 자원 근거와 이 검토 기록.

| # | 적대적 관점 | 결과 |
|---:|---|---|
| 1 | 문서 PR에 제품 코드나 실행 산출물이 들어오는가 | 변경 대상은 계획·상태·검토 자료로 제한한다. Chromium source나 build output은 추가하지 않는다. |
| 2 | 기존에 수정된 대량 WIP가 이 작업에 섞이는가 | 검토 범위는 C11.4 계획, 상태 대장, pass04 evidence와 두 검토 문서다. 다른 수정 파일은 stage하지 않는다. |
| 3 | 변경이 제품 API나 외부 동작을 새로 지원한다고 주장하는가 | 제품 인터페이스와 동작 지원을 추가하지 않는다. |
| 4 | C11.4 또는 C11 완료 상태가 바뀌는가 | 두 체크는 미완료로 유지한다. |
| 5 | 공식 완료 수가 바뀌는가 | `78/214`를 유지한다. |
| 6 | 계약 숫자 버전을 올리는가 | 출시 전 `0.1.0`을 유지한다. |
| 7 | pass01의 mismatch 후보를 원인 확정으로 승격하는가 | 20개 ±1 LayoutUnit 후보와 원인 미확정 상태를 유지한다. |
| 8 | 과거 12월 9일 값과 12월 10일 표본을 현재 한 값처럼 합치는가 | 12월 9일을 과거로, pass04를 별도 최신 표본으로 구분한다. |
| 9 | `df -Pk`의 KiB 수치를 bytes로 잘못 환산하는가 | 1 KiB block 수에 1,024를 곱한 값을 APFS container bytes와 비교하도록 적었다. |
| 10 | `df`와 container free의 계층 차이를 숨기는가 | 둘을 별도 원본으로 보존하고 계산에는 작은 값을 쓴다. |
| 11 | 상한 수식이 여유 부족 때 음수 또는 과대 image를 허용하는가 | 32 GiB 이하에서 중단하고 1 GiB 단위로 내린다. |
| 12 | 52 GiB/32 GiB를 Chromium 측정값으로 제시하는가 | pass04 host 표본에 적용한 운영 상한 계산이며 actual image와 target 크기는 미측정이라고 분리한다. |
| 13 | reserve 숫자를 OS 요구량이나 입증된 안전 한도로 오해하는가 | 24+4+4 GiB 구성은 작업상 운영값이라고 명시한다. |
| 14 | pass04 표본에서 수식 적용 결과가 맞는가 | 약 84.27 GiB에서 `min(52, 84.27-32)`의 1 GiB 내림 결과는 52 GiB다. |
| 15 | bundle의 host 저장 공간 사용량을 image volume 용량과 혼동하는가 | bundle·mounted volume·host free를 구별해 기록한다. |
| 16 | 64 MiB 결과로 대형 APFS image나 Chromium footprint를 보증하는가 | 소형 상한 초과의 `ENOSPC`만 확인했다고 기록한다. |
| 17 | host 여유가 항상 보호된다고 주장하는가 | 외부 앱·OS 사용량과 표본 사이의 급격한 감소를 막지 못한다고 명시한다. |
| 18 | 1초·5초 sampling을 절대 peak 측정으로 부르는가 | sampled high-water로 한정하고 image capacity만 최대 상한으로 기록한다. |
| 19 | deprecated `sandbox-exec`가 이미 검증된 격리라고 표현되는가 | 명령 존재·deprecated 사실만 확인했고 positive/negative control 전에는 build gate를 닫는다. |
| 20 | sandbox에서 새 session을 만든 child가 빠질 수 있는가 | fork·새 session 상속 control과 잔존 process 확인을 선행 조건으로 둔다. |
| 21 | process group만으로 바깥 쓰기를 차단한다고 보는가 | process group은 저장 경계가 아니라고 명시하고 write sandbox를 별도 요구한다. |
| 22 | child를 추적·종료하지 못해도 fetch가 시작되는가 | 벗어난 자식을 확실히 탐지·종료할 수 없으면 gate 실패다. |
| 23 | depot_tools 사용자 cache가 host에 남는가 | `HOME`, `TMPDIR`, `XDG_CACHE_HOME`을 image로 지정하고 depot_tools cache 경로를 명시한다. |
| 24 | Git object cache가 환경변수나 옵션으로 다시 켜지는가 | `--git-cache`를 사용하지 않고 `GIT_CACHE_PATH`를 unset하며 `.gclient` 설정도 확인한다. |
| 25 | `gclient sync`에 존재하지 않는 cache 인자를 넘기는가 | sync 명령에서 `--cache-dir`를 쓰지 않는다. |
| 26 | hooks, GN generation, baseline과 계측 build 자원 사용이 섞이는가 | 각 단계를 따로 실행해 각각 기록한다. |
| 27 | 계측 build가 비교에 필요한 baseline binary를 덮어쓰는가 | baseline·계측 output tree를 분리 보존하고 둘의 동시 사용량을 상한에 넣는다. |
| 28 | `ENOSPC`에서 자동 확장·재시도가 다른 증거를 덮는가 | 중단 시 image와 로그를 보존하고 더 큰 image로 자동 재시도하지 않는다. |
| 29 | 20관점 계획 검토와 상태·근거 링크가 최종 내용에 대응하는가 | pass09 계획 검토 SHA-256이 최종 계획 hash와 일치하며 새 relative link의 경로를 확인했다. |
| 30 | 문서 배포·외부 공개를 PR로 자동 수행하는가 | GitHub Pages 배포는 실행하지 않는다. Tailnet 미리보기는 계획 PR 병합 후 별도 동기화 대상으로 남긴다. |

## 판정

이 변경은 계획과 현재 상태를 동기화하며 Chromium 실행 허가를 주지 않는다. pass04의 host 표본 및 64 MiB APFS 시험을 넘는 주장은 하지 않는다. plan PR 병합 후에도 쓰기 격리·process 감독 control이 실패하면 fetch·GN·build를 시작하지 않고 남은 경계를 근거와 함께 다시 계획한다.
