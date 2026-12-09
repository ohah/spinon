# C11.4 고정 Blink GridSet runtime 관측 계획

## 상태와 범위

**상태:** 실행 전 계획. Chromium checkout·수정·빌드·장면 실행은 시작하지 않았다.

**공식 상태:** C11.4/C11 미완료 · 공식 완료 `78/214` · 내부 계약 `0.1.0` 유지.

이 계획은 여섯 개 four-fit 장면의 1 LayoutUnit 행 배분 차이를 원인별로 좁히기 위해, 고정 Chromium 157의 실제 `GridSet` 구성과 contribution mutation을 임시 계측한다. Spinon 제품 알고리즘이나 지원 계약은 변경하지 않는다. 계측 결과만으로 제품 수정을 선택하지 않는다.

기존 비교는 [현재 실행 근거](../spec/internal/evidence/c11-4-four-fit-runtime-row-assertion-pass01-2026-11-29/README.md), [7-scene map](../spec/internal/evidence/c11-4-track-sizing-observation-trace-plan-independent-review-pass14-3x20-2026-11-21/oracle-scene-map-pass14.json), [current-source 진단](../spec/internal/evidence/c11-4-four-fit-current-source-pass01-2026-11-30/README.md)에 둔다. 이 계획은 기존 Spinon contribution trace를 다시 구현하지 않는다. Blink 내부 관측 경계만 다룬다.

## 현재 실행 전제

2026-11-30 재확인에서 전체 파일시스템 여유는 약 `400 MiB`다. 고정 Chromium checkout과 이 계측에 쓸 `chrome` 실행물은 현재 없다. read-only host 확인은 `arm64`, Xcode `26.2` build `17C52`였고 `fetch`, `autoninja`, `gn`, `ninja`는 PATH에서 찾지 못했다. 이 공간과 도구 상태로 source fetch나 빌드를 시작하지 않는다. 앞선 계획의 `300 GB` 시작 gate는 철회한다. 그 산술은 `250 GB` 작업 예산과 `50 GB` reserve를 더했지만, 작업 예산을 뒷받침하는 macOS Chromium target 측정이 없었다. 인용한 ChromiumOS 개발 환경 문서의 200 GB repository/build 수치와 500 GB 권장치는 ChromiumOS 개발 환경 값이므로 이 macOS Chromium 작업의 최소량으로 가져오지 않는다([ChromiumOS 자원 안내](https://www.chromium.org/chromium-os/developer-library/getting-started/development-environment/#checking-resource-requirements)). macOS Chromium 안내는 APFS·Xcode·SDK와 `depot_tools`를 요구하고 GN으로 개별 target을 빌드하는 법을 설명한다. `--git-cache`를 쓸 때 약 30 GB라고 적힌 값은 공유 Git cache 크기이며 checkout·빌드 전체의 최소량이 아니다. macOS 안내는 고정 free-space 최소량을 제시하지 않는다([macOS 빌드 안내](https://chromium.googlesource.com/chromium/src/+/main/docs/mac_build_instructions.md)).

빌드를 다시 검토하기 전에는 pinned revision의 진단 실행 target, 정확한 GN args, DEPS checkout 전략, 동시 보존할 baseline/instrumented binary와 trace 산출물을 고정한 공간 예산표를 만든다. 예산표에는 source/DEPS 예상 크기, 단일 build directory의 peak intermediate/output, 보존 artifact, 별도 로컬 reserve를 각각 바이트 단위와 근거로 기록한다. 같은 macOS·arch·GN args·target의 측정 근거가 없으면 숫자를 추측해 gate로 쓰지 않고 Chromium checkout을 시작하지 않는다. 시작 gate는 검증된 target별 peak estimate와 명시된 로컬 reserve의 합이다. 기존 Spinon 소스·증거와 다른 프로젝트 데이터는 공간 확보를 위해 지우지 않는다.

2026-12-01 저장 공간·도구를 다시 확인했다. 기존 `build/depot_tools-damaged-c11-4-20261114`는 정식 checkout과 같은 revision `41c9bd890277c2f551499d171d215dfdf5dab97d`였지만 tracked 파일 다수가 삭제된 손상 상태였고 루트 `.gitignore`가 제외하는 중복 산출물이라 제거했다. Bun install cache 4.3 GB, npm cache 1.4 GB, 무시되는 Cargo target `target/c11-4-pr-candidate-pass05` 13 GB도 재생성 가능한 캐시·빌드 산출물로 분류해 비웠다. 현재 `df -h /` 가용 공간은 25 GiB이며 `target/debug` 4.8 GB와 `build/v8-source` 20 GB는 보존했다. 정식 `build/depot_tools`는 revision `41c9bd890277c2f551499d171d215dfdf5dab97d`에서 clean이고 도구 경로 파일은 있으나 PATH에는 추가되지 않았다. repo-local `fetch --help`는 정상 실행됐다. `gn` launcher는 있지만 현재 Chromium checkout 밖에서 실제 GN binary를 찾지 못했다. 기존 plan의 “도구가 아예 없다”는 표현은 부정확하다. 공식 macOS 안내는 depot_tools의 `fetch --no-history`를 지원하고 `--git-cache`를 쓸 때 약 30 GB라고 명시한 값은 공유 Git cache에 관한 것이다. checkout·DEPS·`chrome` build peak의 합이나 이 작업의 안전한 시작 용량은 여전히 측정되지 않았다. 현재 25 GiB에서 별도 reserve까지 확보할 근거가 없으므로 fetch·GN generation·build는 시작하지 않았다. [공식 macOS Chromium 안내](https://chromium.googlesource.com/chromium/src/+/refs/heads/main/docs/mac_build_instructions.md)도 target별 peak 또는 전체 디스크 최소량을 제시하지 않는다.

2026-12-02 저장 공간을 다시 측정했다. 실행 중인 Cargo/Rust 빌드가 없고 `target/`은 저장소 `.gitignore` 대상이었다. `cargo clean --dry-run --target-dir target`은 18,401개 파일·4.8 GiB를 예고했고, 실제 정리는 18,401개 생성 파일·5.8 GiB로 보고했다. APFS `df -Pk /System/Volumes/Data` 가용량은 정리 전 `13,625,212 KiB`, 정리 후 `18,684,872 KiB`였다. Cargo 논리 산출량과 APFS 가용량 증가는 다르므로 회수량을 5.8 GiB로 단정하지 않는다. 현재 여유는 약 `17.8 GiB`이며 repo source, 미커밋 변경, 증거, `build/v8-source`, `build/spinon`, 시뮬레이터와 다른 프로젝트 자료는 삭제하지 않았다. `build/depot_tools` revision은 clean하고 repo-local `fetch --help`가 통과한다. `autoninja`·`gn`·`ninja`는 repo-local launcher가 있으나 Chromium checkout과 대상별 예산이 없어 GN 실행 또는 Chromium 작업 능력을 확인한 것은 아니다.

2026-12-09 현재 host 표본은 `arm64`, Xcode `26.2` build `17C52`, `/System/Volumes/Data`의 `df -Pk` 가용 `77,248,152 KiB`(약 `73.67 GiB`), APFS container free `79,101,784,064 bytes`(약 `79.10 GB`)다. 두 값의 단위·계층을 분리해 보존한다. `build/depot_tools` revision은 `41c9bd890277c2f551499d171d215dfdf5dab97d`이고 작업 트리는 clean이며 repo-local `fetch --help` exit 0을 확인했다. `fetch`·`autoninja`·`gn`·`ninja` launcher는 repo-local에 있지만 네 도구 모두 PATH에는 없다. 이 값은 2026-12-02의 7.49 GiB 표본을 대체하는 현재 host 표본일 뿐이다. Chromium source/DEPS 크기, 고정 macOS `content_shell` GN args에서의 peak build 크기, 동시 보존 binary·trace 크기와 reserve는 여전히 측정되지 않았으므로 source fetch·GN generation·build gate는 닫혀 있다.

같은 pinned Blink를 포함하는 진단 실행물 후보로 Chromium `content_shell` target을 검토한다. 고정 source revision의 [Content Shell 실행 안내](https://chromium.googlesource.com/chromium/src/+/6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f/docs/testing/web_tests_in_content_shell.md)는 단순 브라우저 실행과 `--remote-debugging-port=9222`를 통한 외부 DevTools Protocol 연결을 설명하며, 같은 revision의 [GN target 정의](https://chromium.googlesource.com/chromium/src/+/6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f/content/shell/BUILD.gn)는 macOS `Content Shell.app` target을 포함한다. 이 사실만으로 전체 source/DEPS 또는 peak build 용량이 작거나 현재 공간으로 충분하다고 추론하지 않는다. 또한 Content Shell을 Chrome과 동등한 oracle로 간주하지 않는다. 실행 후보로 채택하려면 먼저 계측 전 pinned Content Shell의 일곱 장면 최종 row vector가 기존 Chrome 157 oracle와 LayoutUnit 단위로 모두 같아야 한다. 하나라도 다르면 관측 원인 결론을 내지 않고 target 선택을 다시 계획·검토한다. Content Shell source/DEPS·GN args·target peak·baseline/계측 산출물·별도 reserve의 재현 가능한 크기 근거를 얻기 전에는 fetch·GN generation·build를 시작하지 않는다.

2026-12-02 자원 재확인 pass02 당시 최신 표본: 앞선 Cargo 정리 뒤 `df -h`에서 여유가 약 15 GiB로 보였지만, 후속 같은 볼륨 재측정은 `/`와 `/System/Volumes/Data` 모두 `55,723,172 KiB`(약 53.1 GiB)를 보고했고 `diskutil`의 APFS container free는 57.1 GB였다. 두 측정 시점 사이 추가 삭제는 없었으므로 차이의 원인을 추정하지 않는다. 이번 정리에서 제거한 것은 ignore 대상 `target/`의 3,509개 Cargo 생성 파일이며 Cargo 보고량은 3.4 GiB다. `build/v8-source`, `build/spinon`, 모든 Android/iOS simulator 데이터, 다른 프로젝트 자료는 보존했다. 최신 여유 공간 역시 source/DEPS와 exact `content_shell` build peak·보존 artifact·별도 reserve가 검증된 예산이 아니므로 fetch/build gate는 닫혀 있다. [자원 재확인 pass02](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-resource-recheck-pass02-2026-12-02/README.md) · [당시 계획 검토 pass04](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-resource-recheck-pass02-2026-12-02/plan-review-pass04-20.md).

2026-12-02 종료 확인 pass03: pass02 정리 기록 뒤 별도 대형 삭제 없이 `df -Pk` 가용량이 55,723,172 KiB에서 46,434,256 KiB로 달라졌다. 최신 표본은 15:59:10 KST에 `/`와 `/System/Volumes/Data`에서 같은 `46,434,256 KiB`(약 44.28 GiB), `diskutil` APFS container free `47.5 GB`를 보고했다. 종료 확인 중간에도 48,711,448 KiB/49.9 GB와 46,437,028 KiB/47.6 GB 표본이 있었다. 실행 중 빌드, 100 MiB 초과 열린 삭제 파일, swap은 찾지 못했다. 저장소 `build/`는 약 22 GiB이며 `target/`은 정리 뒤 없다. OS update snapshot 3개가 모두 non-purgeable이고 하나가 APFS container 최소 크기를 제한한다고 나왔으나 free-space 변동의 직접 원인이라고 입증하지 않았으며 snapshot은 제거하지 않았다. 원인은 미확정으로 둔다. Chromium source fetch·GN·build는 여전히 시작하지 않았다. [종료 재측정 및 읽기 전용 진단](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-resource-recheck-pass02-2026-12-02/README.md) · [pass05 계획 변경 검토 20개](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-resource-recheck-pass02-2026-12-02/plan-review-pass05-20.md).

2026-12-02 종료 재측정 pass04: 16:10:32 KST에 `/`와 `/System/Volumes/Data`는 모두 `39,146,408 KiB`(약 37.29 GiB), APFS container free는 `40.1 GB`를 보고했다. 16:07:33의 직전 표본은 `40,404,656 KiB`/`41.4 GB`였고, 재측정 사이 별도 대형 삭제는 하지 않았다. `/private/tmp`는 약 49 GiB였으며 HWPJS 작업 경로 중 `hwpjs-pages-cli` 약 14 GiB, `hwpjs-hyperlink-integration` 약 8.2 GiB와 HWPJS 브라우저·로컬 GUI 서버가 관찰됐다. 이것이 전체 가용량 변화의 정확한 원인이라고 확정하지 않으며, 다른 프로젝트의 활성 작업·자료이므로 정리하지 않았다. OS update snapshot 3개도 보존했다. 현재 여유 공간은 감소 추세의 마지막 표본일 뿐 안정된 용량 보장이 아니다. 고정 Chromium `content_shell` source/DEPS, exact GN args peak, baseline·계측 binary/trace와 reserve가 미측정이므로 fetch·GN·build gate는 닫힌 상태다. [종료 재측정 및 보존한 다른 프로젝트 자료](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-resource-recheck-pass02-2026-12-02/README.md) · [pass06 계획 변경 검토 20개](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-resource-recheck-pass02-2026-12-02/plan-review-pass06-20.md).

2026-12-02 계획 용량절차 정합성 pass07: 단계별 자원 재측정 이후에도 실행 절차가 pass02의 `55,723,172 KiB`를 “최신”으로 표시하던 문구를 제거하고 마지막 paired 표본 `39,146,408 KiB`/`40.1 GB`와 일치시켰다. pass02·pass03·pass04의 historical review 링크를 각각 pass04·pass05·pass06에 고정하고 현재 계획 검토는 pass07로 연결했다. 새로운 source/DEPS 또는 build peak 수치를 만들어내지 않았으며 Chromium fetch/build gate는 유지한다. [pass07 계획 변경 검토 20개](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-resource-recheck-pass02-2026-12-02/plan-review-pass07-20.md).

2026-12-02 자원 재확인 pass08: 16:52:20 KST의 `/`와 `/System/Volumes/Data` `df -Pk` 가용량은 둘 다 `20,461,676 KiB`(약 `19.51 GiB`)였고 `diskutil info`의 APFS container free는 `20,952,756,224 bytes`(`20.95 GB`)였다. 16:37:41 KST에는 Bun install cache 정리 후 `23,773,904 KiB`/`24.3 GB`였으므로 이후 가용 공간은 약 `3.16 GiB` 감소했다. Bun cache `527 MiB`·27,077개 파일은 `bun pm cache rm` 성공으로 제거됐고 이후 해당 cache 경로는 없었다. 정리 전후 감소가 동시에 관측됐지만 그 원인을 cache 삭제, 특정 프로세스, 프로젝트 또는 APFS snapshot으로 귀속하지 않는다. `target/`은 이미 없고 repo `build/`는 약 `22 GiB`; 다른 프로젝트·시뮬레이터·Spinon source와 evidence는 보존했다. pinned revision의 `DEPS` 단일 파일은 191,215 bytes이나 전체 source/DEPS footprint를 나타내지 않는다. Gitiles archive HEAD는 `Content-Length`를 주지 않았고 range 요청도 `200`으로 응답해 1 KiB 안전 상한에서 중단됐다. 이 probe 역시 total source size 추정치가 아니다. 따라서 당시의 19.51 GiB 표본만으로도 시작 예산을 세우지 않았으며 fetch·GN generation·build gate는 닫힌다. [pass08 자원 측정과 한계](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-resource-recheck-pass03-2026-12-02/README.md) · [pass08 계획 snapshot](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-resource-recheck-pass03-2026-12-02/plan-pass08.md) · [pass08 계획 검토 20개](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-resource-recheck-pass03-2026-12-02/plan-review-pass08-20.md).

## 2026-12-02 host resource pass09

17:29:45 KST의 paired 표본에서 df -Pk는 /와 Data 모두 4,757,480 KiB(4.54 GiB), APFS container는 4,871,659,520 bytes(4.87 GB) free를 보고했다. 16:52:20 KST의 19.51 GiB/20.95 GB 표본보다 약 14.97 GiB 감소했다. 17:20:09 KST에도 5.62 GiB/6.04 GB였으므로 감소가 이어진다. 어느 표본도 감소 원인을 특정하지 않는다.

17:21 KST 15초 fs_usage disk I/O 집계에서 가장 큰 단일 경로 기록은 Codex 로그 DB 약 8.2 MB, 다른 프로젝트 HWPJS의 Git 작업 약 7.3 MB였다. 이 짧은 표본은 약 14.97 GiB 변화를 설명하지 않으며 쓰기 귀속 근거가 아니다. 확인 시점에 cargo, rustc, xcodebuild, ninja, gn, fetch 프로세스는 없었다. swap은 0, /private/var/vm은 비어 있었고, Data 볼륨 snapshot은 없었다. OS update snapshot 3개는 보존했다. 선택한 임시 프로필에서 500 MiB 초과 파일을 찾지 못했다.

상위 캐시 표본은 ~/.cache 약 6.4 GiB, ~/Library/Caches 약 1.9 GiB였지만 Maru·ZNTC 작업물, Spinon Chrome candidate cache 등을 포함해 현재 소유·필요성을 확인하지 못한 자료는 제거하지 않았다. Xcode DerivedData 약 101 MiB와 별도 Bun cache 약 80 MiB는 관측했으나 임의로 지우지 않았다. 전체 home 크기 scan은 45초 동안 결과를 내지 않아 중단했다. 원인 확인과 더 큰 안전한 정리 대상은 미확정이다. 따라서 4.54 GiB에서 Chromium fetch, GN generation, build, trace를 시작하지 않는다. C11.4/C11 미완료, 공식 78/214, 계약 0.1.0 유지. [상세 측정·보존 범위](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-resource-recheck-pass04-2026-12-02/README.md) · [계획 검토 20개](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-resource-recheck-pass04-2026-12-02/plan-review-pass09-20.md).

## 2026-12-02 host resource pass10

17:52:34 KST paired 표본에서 df -Pk는 /와 Data 모두 989,096 KiB(약 0.94 GiB), diskutil info의 APFS container free는 1,012,834,304 bytes(1.01 GB)였다. 17:49경 441 MiB / 462.0 MB까지 감소했다가 Homebrew cleanup --scrub 이후 늘었다. Homebrew는 약 514.4 MB를 정리했다고 보고했다. df 및 APFS 증가량은 비슷한 규모지만 동일 단위의 reclaim 보증으로 간주하지 않는다.

bun pm cache rm은 성공했고 bun install cache를 비웠다. Homebrew의 잘못된 --cache 옵션은 exit 1로 아무 변경도 하지 않았고, 올바른 --scrub 호출만 수행됐다. 이 cleanup이 정리한 것은 오래된 formula versions와 다운로드 cache다. 16:52:20 KST 이후의 큰 가용 공간 감소 원인은 미확정이며, 0.94 GiB에서도 Chromium fetch/build/trace는 시작하지 않는다. C11.4/C11 미완료, 공식 78/214, 계약 0.1.0 유지. [pass10 상세와 정리 범위](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-resource-recheck-pass05-2026-12-02/README.md) · [계획 검토 20개](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-resource-recheck-pass05-2026-12-02/plan-review-pass10-20.md).

## Pinned Blink 정적 source 사전 조사

2026-11-30에 고정 revision `6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f`에서 GridSet sizing·mutation·layout invocation 경계를 정적으로 조사했다. [source-site inventory](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-2026-11-30/source-site-inventory-static.json)는 6개 pinned source 파일의 전체 hash, 16개 관측 지점, 줄 범위 hash, 예상 runtime event ID를 기록한다. [조사 요약](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-2026-11-30/source-audit.md)은 이 자료의 의미와 한계를 설명한다. 이는 source 구조를 읽었다는 증거이며 Chromium checkout·수정·빌드·브라우저 실행·trace 수집 증거가 아니다.

이 조사에서 실행 trace에 반드시 추가할 경계를 확인했다.

- `GridSet` 전역 ordinal만으로 실제 행 번호를 정하지 않는다. `BuildSets`에서 `GridRange.start_line`, range ordinal, range-local set ordinal, 전역 set ordinal, 반복 오프셋과 `track_count`를 기록해 물리 행 범위를 매핑한다. `collapsed` range는 set을 만들지 않으므로 물리 행 슬롯을 별도로 기록하고, 각 range의 track 개수 합과 실제 Grid line 범위를 대조한다.
- `fit_content_limit`, fixed max, fixed base는 `track_count`를 곱한 set 집계 값이다. 원시 집계값과 행당 정규화값을 같이 기록한다. set geometry의 offset/cache/finalize 결과도 같은 ordinal과 연결한다.
- `ResolveIntrinsicTrackSizes`의 `std::sort`는 같은 span·flex 비교값의 동률 순서를 보장하지 않는다. 필터 전 item ordinal, 입력 순서, 정렬 후 순서, span group, flexible 분류를 모두 기록한다. `GridItemData.node`·resolved position·set indices를 scene map의 A–E DOM identity와 연결하지 못한 trace는 `Incomplete`다.
- `sets_to_grow`와 `sets_to_grow_beyond_limit`의 원래 목록, vector alias 여부, sort 뒤 각 목록의 순서를 따로 남긴다. 소스는 두 목록이 별도 vector일 수 있음을 보이므로 beyond-limit 순서가 첫 목록 정렬을 따라간다고 가정하지 않는다.
- 나눗셈마다 LayoutUnit raw 예산, ratio 분자·분모, 정수 quotient·remainder, growth cap, 연산 전후 남은 공간·ratio·growable track count를 남긴다. 진단 patch는 원래 식의 C++ 정수 형 변환·연산 순서를 보존하고, 관측값을 만들기 위한 추가 산술이 결과 경로를 대체하지 않게 한다. 제안값과 `planned_increase` 병합, commit 결과는 구분한다.
- item contribution commit 외에 indefinite growth-limit 동기화, `MaximizeTracks`, `ExpandFlexibleTracks`, `StretchAutoTracks`도 기록하거나 해당 고정 scene·sizing invocation에서 실행되지 않은 근거를 남긴다. base 증가가 `EnsureGrowthLimitIsNotLessThanBaseSize`를 통해 growth limit도 바꾸는 간접 mutation을 포함한다.
- layout invocation마다 process-local ordinal, grid ordinal, axis, `SizingConstraint`, initial/recalculation 사유를 기록하고 해당 invocation의 track geometry finalize와 연결한다. intrinsic measurement 또는 추가 layout pass를 마지막 결과라고 추정하지 않고 전부 기록한다.

Checkout 후 pinned 파일의 전체 hash와 inventory 줄 범위 hash가 모두 일치해야 instrumentation을 시작한다. 다르면 source drift로 실행을 중단하고 계획·검토를 갱신한다. build 중 도달하지 않은 경로도 정적 목록에서 삭제하지 않고 trace에 `not reached` 및 조건 근거로 남긴다.

## 고정 입력

- Chromium source revision: `6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f`.
- Existing independent oracle: Chrome `157.0.8103.79`, executable SHA-256 `23010a3aeff294b54c6e8dc9a88e61388ec4655e2c10216c8a4ae2c050bfcb1b`.
- 진단 실행 target 후보: 고정 source revision의 Chromium `content_shell`. 이는 Chrome 157 oracle를 대체하지 않으며, 아래 exact row-vector gate를 통과해야만 내부 계측에 쓴다.
- Scene map: `oracle-scene-map-pass14.json`, SHA-256 `e21347ce9cd424e9ee46c60b13a180da0bb82c53869a04aaed63b0979b441d0d`.
- Main HTML generator fixture `root-html-grid-repeated-text-row-span-four-fit-mixed-auto-minimum-precomparison.html` SHA-256 in that map: `66593c91c6861a227afec578f4d9b3cde2d27d87e396462c6ca63a7b374f0e6b`.
- Scene 순서: four-fit `36929`, `46145`, `64577`, `73793`, `101441`, `103745`, five-fit positive control `207425`.
- 해당 map은 실행 입력의 출발점일 뿐이다. Chromium checkout 후 HTML, CSS, 폰트·이미지 등 모든 입력 바이트와 runner 설정을 별도 manifest에 다시 고정한다. 입력 hash 또는 scene projection이 기존 map과 다르면 해당 장면은 실행 대상에서 제외하고 원인을 먼저 해결한다.
- 기존 Chrome 157 row vector와 새로 만든 고정 revision Chromium 실행의 최종 row vector가 일치해야 내부 trace를 해석할 수 있다. 다르면 build/platform/input 차이로 분류하고 GridSet 원인 결론을 내지 않는다.
- OS version/build, CPU architecture, Xcode·SDK·`depot_tools` revision, GN args, locale, viewport·device scale, 사용 폰트와 실제 computed font를 환경 manifest에 기록한다. 폰트나 페이지 입력이 달라진 장면은 oracle 비교 cohort로 취급하지 않는다.

## 관측 대상과 기록 형식

정적 inventory의 16개 source site를 checkout에서 재검증하고 runtime 도달성을 `source-site-inventory-runtime.json`에 추가한다. `grid_item_data`→`GridSet` identity, contribution query, candidate eligibility/order, arithmetic, proposal/commit, free-space 후속 sizing, final geometry까지 각 site의 runtime event 또는 조건부 `not reached` 근거를 기록한다. 코드 위치만 존재하거나 줄 hash만 일치하는 것은 runtime 관측으로 세지 않는다.

각 장면은 새 Chromium 프로세스에서 단독 실행한다. 고정 fixture의 대상은 `#grid`이고 직접 자식 item 식별자는 scene map의 A–E다. pinned Blink의 `LayoutGrid`·`GridItemData`를 이 fixture identity에 연결해 기록한다. 내부에서 DOM ID를 얻지 못하면 DOM preorder와 Grid item ordinal의 대응을 trace와 입력에서 독립 검증한다. 대응을 증명하지 못하면 해당 trace는 `Incomplete`다. 같은 pinned `content_shell` binary에서 관측 category를 끈 대조 실행과 켠 실행을 모두 수행한다. 장면마다 최종 CSS row vector를 DevTools Protocol에서 읽어 기존 oracle과 먼저 비교한다. 한 페이지에 Grid가 여러 개 있거나 layout pass가 여러 번이면 각 pass와 grid ordinal을 기록하고 최종 pass를 임의로 추정하지 않는다.

계측 event는 disabled-by-default 전용 category로 제한한다. 주소·포인터 값은 식별자로 쓰지 않는다. `GridSet` 식별자는 해당 layout pass 안에서 안정적인 ordinal과 첫 track index·track count의 조합으로 만든다. LayoutUnit은 float 문자열 대신 raw 정수와 단위 정의를 기록하고, 무한 성장 한도는 별도 sentinel로 표현한다.

최소 기록 필드는 다음과 같다.

1. source revision, binary/build args, scene ID, process/run ID, 입력·manifest hash.
2. sizing pass와 단계 ID, item scene-local ordinal, span의 시작·끝 track, contribution 종류.
3. 사용 가능한 공간의 종류와 raw value, set eligibility, 성장 잠재량 및 정렬 순서.
4. 각 관련 `GridSet`의 ordinal·track range·track count, base size·growth limit의 단계 전후 값.
5. 각 set의 `item_incurred_increase`와 `planned_increase`, limit까지의 분배와 limit 초과 분배를 구분한 제안값.
6. 제안의 batch/commit 순서와 실제 track 상태 변경 결과.
7. 최종 row vector, 누락·중복·잘림·계측 실패 여부.

Event capture가 실패하거나 trace가 잘리면 해당 장면은 `Incomplete`로 남기고 정상 결과로 해석하지 않는다. product behavior를 바꾸는 분기, 계측 오류를 숨기는 fallback, 동률 순서 보정은 넣지 않는다.

Trace event buffer 용량, 실제 event 수, dropped-event/lost-event 상태를 함께 기록한다. 누락 event가 한 건이라도 있거나 trace 종료·flush가 정상 확인되지 않으면 그 장면의 자료는 판정에서 제외한다. fixture 및 리소스는 localhost에서만 제공하고 외부 네트워크 접근은 차단한다. Content Shell의 DevTools Protocol endpoint도 `127.0.0.1`에만 열고 실행마다 임의의 전용 port를 사용한다.

## 실행 절차

1. pinned revision 접근, Xcode 및 repo-local `depot_tools` 상태를 확인하고 `content_shell` 후보의 target별 공간 예산표를 만든다. 예산표는 source/DEPS, 정확한 GN args에서 생성한 `content_shell` peak build directory, 보존 binary/trace, 별도 로컬 reserve를 분리한다. 동일 macOS·arch·GN args·target의 측정 가능한 크기 근거가 없거나 현재 free bytes가 검증된 peak estimate와 reserve 합계보다 작으면 source fetch·build를 시작하지 않는다. ChromiumOS 수치나 임의의 `300 GB` 값을 이 판정에 사용하지 않는다. 현재 host는 arm64·Xcode 26.2 build 17C52이며 clean한 repo-local `depot_tools` revision `41c9bd890277c2f551499d171d215dfdf5dab97d`와 `fetch --help`를 재확인했다. repo-local `fetch`·`autoninja`·`gn`·`ninja` launcher는 모두 존재하지만 PATH에는 없고, repo-local GN launcher 밖에서 실제 GN 실행은 검증하지 않았다. 2026-12-09 표본에서 `/System/Volumes/Data`의 `df -Pk` 가용량은 `77,248,152 KiB`(약 `73.67 GiB`), `diskutil info`의 APFS container free는 `79,101,784,064 bytes`(약 `79.10 GB`)다. 이전 2026-12-02 19:13:43 KST의 7.49 GiB 및 pass11 자원 재확인 기록은 역사값으로 유지한다. 현재도 Chromium source/DEPS·Content Shell peak·동시 보존 산출물·reserve 계량이 없어 fetch/build gate는 닫혀 있다. [2026-12-09 host 재확인](#2026-12-09-host-resource-refresh) · [이전 pass11 자원 재확인](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-resource-recheck-pass06-2026-12-02/README.md) · [pass11 계획 검토](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-resource-recheck-pass06-2026-12-02/plan-review-pass11-20.md).
2. Spinon checkout 바깥의 고유한 경로에 Chromium source를 가져온다. Chromium HEAD가 아닌 고정 revision을 checkout하고 `git rev-parse HEAD`, source tree 상태, `depot_tools` revision과 전체 toolchain manifest를 저장한다.
3. gate를 통과한 경우 고정 revision에서 계측하지 않은 기본 `content_shell` target을 빌드해 대조 binary로 보관한다. macOS에서는 공식 안내에 따라 `Content Shell.app` 실행물을 확인한다. 일곱 scene의 최종 row vector가 Chrome 157 oracle와 모두 LayoutUnit 단위로 일치하지 않으면 후속 계측을 멈춘다. 고정 Chrome 157은 기존 scene map과 연결된 독립 oracle로만 사용하고 pinned revision의 대조·계측 binary를 대신하지 않는다.
4. 정적 inventory hash를 checkout source와 대조하고 runtime event schema를 고정한다. 필요한 위치만 임시 계측하고 patch hash를 고정한 뒤 동일 revision에서 계측 binary를 만든다. inventory 밖의 추가 sizing mutation이 발견되면 빌드 전에 계획과 20관점 계획 검토를 다시 갱신한다.
5. 일곱 장면 각각을 먼저 계측 전 대조 binary, 계측 binary의 category off, 같은 계측 binary의 category on으로 새 프로세스에서 각각 실행한다. 각 실행에서 scene projection·최종 row vector를 확인한다. 먼저 네 four-fit oracle mismatch를 다시 재현하고 five-fit `207425` 대조는 일치해야 한다.
6. trace parser가 inventory의 필수 event 전부를 받았는지 검증한다. 수집 완료가 확인되면 동일 장면을 fresh process에서 한 번 반복해 event 순서·값의 재현성을 비교한다. 안정되지 않으면 root-cause 결론을 보류하고 반복 원인을 분류한다.
7. 각 scene에 대해 최종 Blink set 배치와 Spinon 단계별 contribution/replay 기록을 나란히 놓고, 어떤 첫 단계에서 값 또는 순서가 달라지는지 보고한다. 관측 증거가 가설을 구분하지 못하면 다음 계획을 만들기 전 미확정 이유와 필요한 관측 지점을 남긴다.

## 사전 판정 기준

계획 산출물만으로는 구현 또는 검증 완료를 표시하지 않는다. 실행 시 아래 조건을 전부 충족해야 `Blink 관측 완료`로 기록할 수 있다.

- 모든 scene 입력·runner·binary·source revision·계측 patch의 hash가 실행 전후 일치한다.
- 계측 전 대조 Content Shell binary의 최종 geometry가 기존 Chrome 157 oracle과 일곱 장면 모두 LayoutUnit 단위로 일치한다.
- 계측 binary의 category-off geometry가 대조 binary와, category-on geometry가 category-off 및 기존 oracle과 모든 장면에서 LayoutUnit 단위로 일치한다.
- inventory의 모든 실제 sizing mutation 지점이 관측되거나 명시된 이유로 제외되고, 각 trace에서 필수 event가 누락 없이 검증된다.
- 각 장면의 반복 실행에서 ordinal mapping과 결정적 sizing 값이 같고, 불안정하면 차이를 기록해 결론을 보류한다.
- 네 four-fit mismatch와 five-fit control을 모두 설명하거나, 구체적인 미확정 경계를 남긴다. 이유를 설명하지 못해도 완료된 기능이나 제품 원인으로 확대하지 않는다.

Android/iOS, GPU pixel readback, WPT, 전체 Grid 적합성은 이 Blink source diagnostic의 acceptance 기준이 아니다. 이후 Spinon 구현 수정이 승인되면 별도 구현 계획, 독립 oracle, 플랫폼 경로, 새 구현 실패 검토와 PR 검토가 필요하다.

## 보존할 산출물

새롭고 비어 있는 `spec/internal/evidence/c11-4-blink-gridset-runtime-observation-YYYY-MM-DD/` 경로에만 결과를 저장한다. 최소 산출물은 README, source/toolchain/binary/patch/input manifests, 정적·runtime `source-site-inventory` 두 파일, trace schema, 원본 trace, parser와 버전, scene별 최종 geometry 요약, off/on 비교, 반복 비교, 실패·제외 목록이다. 기존 evidence를 수정하거나 재사용 경로에 덮어쓰지 않는다. 외부 Chromium checkout과 빌드 산출물은 evidence 디렉터리에 복사하지 않는다.

## 2026-12-09 host resource refresh

현재 free-space 표본은 Chromium 실행 gate를 열지 않는다. Content Shell source/DEPS 및 같은 macOS·arm64·GN args·target의 build peak에 관한 검증 가능한 측정이 없으므로 다음 허용 단계는 이 수치를 임의 추정으로 채우는 것이 아니다. 공식 Chromium 자료나 현재 host와 같은 target의 보존 가능한 기존 실행물을 통해 재현 가능한 예산 근거를 확보할 수 있는지 read-only로 조사한다. 해당 근거가 나오지 않으면 checkout/build를 시작하지 않고 필요한 최소 측정 조건과 미확정 원인을 기록한다. 저장 공간 정리를 이유로 사용자 프로젝트, repository source/evidence, V8 checkout, simulator 데이터를 삭제하지 않는다.

2026-12-09 read-only 자원 근거 조사: 공식 macOS 빌드 문서는 Xcode/macOS SDK, APFS, GN/Ninja와 arm Mac 설정을 요구하지만 Content Shell target peak나 고정 free-space 최소량은 제공하지 않는다. 공식 Content Shell 문서는 Mac에서 `Content Shell.app`으로 실행하고 필요하면 CDP port를 열 수 있음을 설명한다. WPT를 실행할 때는 `blink_tests` target을 빌드하라고 구분하므로 이 계획의 단순 Content Shell diagnostic에 그보다 넓은 WPT harness를 끌어오지 않는다. 문서들은 동일 macOS·arm64·GN args·Content Shell target의 저장 공간 예산을 증명하지 않는다. workspace와 사용자 cache의 읽기 전용 경로 검색에서도 Chromium source `content/shell/BUILD.gn` 및 Content Shell 실행 파일을 찾지 못했고, `autoninja`·`ninja`·`gclient`·`gn gen`·`content_shell` 프로세스는 관측되지 않았다. 따라서 79.10 GB APFS container free를 target peak와 비교할 수 없으며 fetch/build gate는 닫힌 채 유지한다. [공식 macOS 빌드 안내](https://chromium.googlesource.com/chromium/src/%2B/main/docs/mac_build_instructions.md) · [Content Shell 실행 안내](https://chromium.googlesource.com/chromium/src/%2B/6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f/docs/testing/web_tests_in_content_shell.md).

계획 검토 기록: [초기 20개 실패 관점 검토](c11-4-blink-gridset-runtime-observation-plan-review-20.md) · [2026-12-01 host/storage 갱신 후 20개 실패 관점 검토](c11-4-blink-gridset-runtime-observation-plan-review-pass02-20.md) · [2026-12-02 Content Shell 후보·저장 공간 갱신 후 20개 실패 관점 검토](c11-4-blink-gridset-runtime-observation-plan-review-pass03-20.md) · [2026-12-02 저장 공간 재확인 pass11 검토](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-resource-recheck-pass06-2026-12-02/plan-review-pass11-20.md) · [2026-12-09 host 갱신 계획 검토 20개](c11-4-blink-gridset-runtime-observation-plan-review-2026-12-09-20.md).
