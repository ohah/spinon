# C11.4 Blink GridSet 자원 재확인 pass04 · 2026-12-10

## 목적과 판정 범위

고정 Chromium 진단 target의 source/DEPS 크기와 build peak을 추정하지 않고도 호스트 여유 공간을 보호할 수 있는지 조사했다. 64 MiB APFS sparsebundle에서 실제 상한 초과 쓰기를 시도해 disk image 상한을 확인했다. 이 결과는 Chromium checkout·CIPD/toolchain·`content_shell` build peak의 측정값이 아니며, 큰 image의 process 감시가 검증됐다는 뜻도 아니다.

## 현재 호스트 표본

- 아키텍처: arm64
- Xcode: 26.2, build 17C52
- `/System/Volumes/Data` `df -Pk` available: `88,364,796 KiB` (약 `84.27 GiB`)
- 같은 시점 APFS container free: `90,485,538,816 bytes` (약 `84.27 GiB`)
- 로컬 `build/depot_tools`: commit `41c9bd890277c2f551499d171d215dfdf5dab97d`, tracked worktree와 index clean
- `.gclient` 검색 결과는 `build/v8-source`와 `build/v8-source-pre-c11-4-20261114`뿐이다. 두 파일 모두 solution URL이 `https://chromium.googlesource.com/v8/v8.git`이며 Chromium checkout이 아니다. 이 V8 자료는 보존했다. `content_shell` 실행물은 찾지 못했다.

## 64 MiB APFS 상한 시험

임시 경로 `/tmp/spinon-apfs-cap.vyDroj`에 다음 설정으로 sparsebundle을 만들고 시험 후 detach 및 삭제했다.

```sh
hdiutil create -size 64m -type SPARSEBUNDLE -fs APFS -volname SpinonCapProof -nospotlight <임시 image 경로>
```

관측 결과:

| 단계 | 결과 |
| --- | --- |
| image volume 총 크기 | `65,496 KiB` |
| 첫 쓰기 | 32 MiB 성공, exit 0 |
| 상한 초과 쓰기 | 48 MiB 요청 중 29 MiB 기록 후 `No space left on device`, exit 1 |
| 상한 도달 시 volume 여유 | `2,228 KiB`, 사용률 97% |
| 호스트 여유, 시험 직전 | `88,363,180 KiB` |
| 호스트 여유, image 기록 중 | `88,297,684 KiB` |
| image 제거 후 호스트 여유 | `88,363,280 KiB` |

시험 직전과 image 제거 후 호스트 여유 차이는 100 KiB다. 제거 후 mount, 임시 경로, `hdiutil` image 항목은 남지 않았다. 기존 Hwpjs RAM disk를 비롯한 다른 disk image는 건드리지 않았다.

## 도구 경로 조사

저장소의 pinned `build/depot_tools` 코드를 읽었다. `fetch.py`는 `--git-cache`일 때 cache 경로를 구성하고, `utils.py`의 macOS 사용자 cache는 `~/Library/Caches/depot_tools`를 사용한다. `gclient sync`는 `--no-history`를 지원하지만 `--cache-dir` 옵션은 `gclient config`에 있다. 따라서 sync 명령에 `--cache-dir`를 전달하지 않고, `fetch --git-cache` 및 `GIT_CACHE_PATH`를 쓰지 않으며 생성된 `.gclient` cache 설정을 검사하도록 계획을 바로잡았다. `DEPOT_TOOLS_UPDATE=0`은 같은 저장소의 README에서 자동 갱신 중지 방법으로 확인했다.

실행 시 고정 depot_tools를 image 안으로 export하고 원본 `build/depot_tools`는 수정하지 않는다. `HOME`, `TMPDIR`, `XDG_CACHE_HOME`, source/DEPS checkout과 `out/C11BlinkObserveBaseline`, `out/C11BlinkObserveInstrumented`를 image 내부로 지정할 계획이다. 이는 파일 쓰기를 전부 image 안에 가둔 실행 근거가 아니다. 실행 전 process-group 감시를 별도로 준비하고, image 밖 쓰기 및 host reserve 저하를 감지하면 target 작업만 중단해야 한다.

## 다음 gate와 미검증 범위

계획 pass09의 20관점 검토와 [실제 PR diff 30관점 검토](plan-pr-diff-review-pass09-30.md)가 끝나고 계획 PR이 병합되기 전에는 Chromium fetch를 시작하지 않는다. image 생성 직전에 `min(52 GiB, min(df_available, host_container_free) - 32 GiB)` 상한을 계산하고, 단계 사이에 image 크기를 늘리거나 줄이지 않는다. 각 단계 시작과 실행 중에 host 여유량·image 사용량을 확인하며 process-group 감시가 성립해야 한다. 32 GiB 중단 기준은 24 GiB reserve, 4 GiB headroom, 4 GiB 추가 완충을 합한 운영상 한도다. 다른 앱이나 OS의 독립 쓰기는 이 절차가 통제하지 못하므로 host 공간이 감소하면 작업을 멈춘다.

`sandbox-exec`는 host에서 찾았고 macOS man page는 deprecated로 표시한다. 이번 pass에서는 격리 profile의 positive/negative control, 자식 process 상속, process-group 종료 감시를 실행하지 않았으므로 쓰기 격리와 감독기는 미검증이다.

이번 pass에서는 Chromium source fetch, `gclient sync`, hooks, GN generation, build, Chrome oracle 또는 런타임 실행을 하지 않았다. `//content/shell:content_shell`의 source/DEPS bytes, hook/toolchain bytes, clean build peak, 보존 artifact 크기, process 감시와 52 GiB image의 실제 동작은 미확정이다. C11.4/C11은 미완료이며 공식 완료 수 `78/214`, 내부 계약 `0.1.0`을 유지한다.
