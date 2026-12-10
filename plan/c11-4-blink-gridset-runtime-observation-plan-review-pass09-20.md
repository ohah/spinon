# C11.4 Blink GridSet 계획 pass09: APFS 상한·호스트 쓰기 격리 검토

**검토 대상 plan SHA-256:** `81fb687943c6881c93c414822c7edfb99679dc80e47092bcedc10af9d552bb8d`

| # | 적대적 관점 | 결과 |
|---:|---|---|
| 1 | 계획 수정을 제품 동작/API 완료로 오인하는가 | 이 변경은 자원 관측 계획뿐이며 C11.4/C11 미완료, 공식 `78/214`, 내부 계약 `0.1.0`을 유지한다. |
| 2 | 이전 host 표본과 최신 표본의 날짜가 섞이는가 | 12월 9일 표본을 과거 기록으로 표시하고 12월 10일 pass04 값을 별도 명시했다. |
| 3 | `df -Pk` 값을 bytes로 바꾸면서 단위 오차가 생기는가 | 가용 1 KiB block 수에 1,024를 곱하고 APFS container byte 값과 비교하도록 고정했다. |
| 4 | `df`와 APFS container 여유 중 큰 값만 선택하는가 | 두 계층을 독립 재측정한 뒤 bytes 기준 작은 값만 계산 입력으로 쓴다. |
| 5 | 여유 공간이 reserve보다 작을 때 음수 image를 만들 수 있는가 | `free_min_bytes <= 32 GiB`면 중단하고, 내림한 용량이 1 GiB보다 작아도 image를 만들지 않는다. |
| 6 | GiB와 GB 또는 반올림이 상한을 넘기는가 | binary GiB 정의와 1 GiB 단위 내림을 기록했다. 실제 image 생성 뒤 보고된 용량도 계산 상한과 대조한다. |
| 7 | image bundle의 바깥 저장 위치가 host reserve 계산에서 빠지는가 | bundle은 Data volume과 같은 host APFS container에 둔다고 지정하고 bundle·mount 경로를 따로 기록한다. |
| 8 | APFS image의 내부 가상 용량을 host 실제 사용량으로 오인하는가 | 내부 volume 사용량, bundle 할당, host free를 별도 보존하고 서로 대체하지 않는다. |
| 9 | 작은 64 MiB 시험을 대형 image 동작 증거로 확대하는가 | 시험은 용량 초과 `ENOSPC`만 확인했다고 제한하고 52 GiB image는 미검증으로 남겼다. |
| 10 | image 용량을 52 GiB보다 크게 만들 가능성을 검사하는가 | 생성 직후 `df`와 `diskutil`의 실제 volume 용량이 계산 상한 이내인지 확인하도록 했다. |
| 11 | process group이 image 밖 쓰기를 막는다고 가정하는가 | 계획은 process group이 저장 경계가 아님을 명시하고 별도 write sandbox gate를 요구한다. |
| 12 | deprecated `sandbox-exec`를 이미 검증한 보안 보장처럼 기술하는가 | host에 명령이 있고 deprecated라는 사실만 확인했다. profile 동작은 검증 전이며 실패하면 fetch·GN·build를 하지 않는다. |
| 13 | 자식이 새 session을 만들면 쓰기 제한이 사라지는가 | fork와 새 session child에 대한 positive/negative control을 요구하며 미통과 시 gate를 닫는다. |
| 14 | 종료 신호 뒤에도 자식이 남아 측정 오염이나 추가 쓰기를 하는가 | process group 종료 뒤 잔존 자식 부재를 확인하고, 벗어난 자식을 확실히 추적·종료하지 못하면 실패로 판정한다. |
| 15 | 외부 앱의 쓰기나 1초 사이 급격한 소비를 reserve 보장으로 오인하는가 | OS·외부 앱은 제어하지 못하며 1초 표본도 완전한 방지가 아님을 명시하고 여유 감소 시 중단한다. |
| 16 | `depot_tools` cache가 사용자 홈에 남는가 | `HOME`, `TMPDIR`, `XDG_CACHE_HOME`을 image로 지정하고 `HOME/Library/Caches/depot_tools` 경로를 근거로 확인한다. |
| 17 | optional Git cache가 명령 또는 환경으로 다시 활성화되는가 | `fetch --git-cache` 미사용과 `GIT_CACHE_PATH` 명시적 unset을 모두 요구한다. |
| 18 | `gclient sync`에 잘못된 cache 인자를 넣거나 `.gclient` cache를 놓치는가 | sync에는 `--cache-dir`를 전달하지 않고 생성된 `.gclient`에 cache 설정이 없는지 검사한다. |
| 19 | hook·GN·baseline build의 순서와 baseline artifact 덮어쓰기가 모호한가 | baseline과 계측 output tree를 각각 고정하고 둘 다 보존해 동시 사용량을 상한에 포함한다. `runhooks`, `gn gen`, 두 build는 단계별 기록을 남긴다. 32 GiB 중단선은 OS 요건이나 측정치가 아닌 운영상 보수값으로 표시한다. |
| 20 | 표본 high-water를 절대 peak 또는 WPT·Chrome 적합성으로 확대하는가 | 1초 사용량은 sampled high-water로만 부르고 transient peak 한계를 남긴다. `content_shell`은 Chrome oracle/WPT 실행을 대신하지 않는다. |

## 판정

계획 문서에는 현재 확인하지 않은 격리·감독 동작을 통과 사실로 쓰지 않고 실행 전 gate로 남겼다. 64 MiB 상한 시험과 12월 10일 host snapshot만으로 Chromium 크기나 build peak을 추정하지 않는다. 이 계획 PR이 병합된 뒤에도 sandbox positive/negative control, 자식 process 제한 상속, 중단·잔존 process 확인이 통과하기 전에는 Chromium fetch·GN·build를 시작하지 않는다. 해당 control이 실패하거나 image 밖 쓰기를 막거나 추적하지 못하면 계획을 다시 수정하고 gate를 유지한다.
