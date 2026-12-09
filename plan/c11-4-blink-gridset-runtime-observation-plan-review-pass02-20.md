# C11.4 Blink GridSet runtime 관측 계획 pass02 검토 20개

검토 대상은 [최신 계획](c11-4-blink-gridset-runtime-observation.md), SHA-256 `7bf11e08eb3734fbaa7119eb1b719f52a415efd7e83672eb98fd503b155f2351`이다. 2026-12-01 저장 공간 정리와 repo-local 도구를 재확인한 뒤, 계획의 자원 gate·도구 상태·실행 중단 조건을 서로 다른 실패 관점으로 검토했다. 이 검토는 계획 검토이며 Chromium checkout, 빌드, 실행, runtime trace 또는 구현 검증이 아니다.

| # | 독립 실패 관점 | 공격 및 확인 | 판정 |
|---:|---|---|---|
| 1 | 삭제 대상이 저장소 원본일 가능성 | `build/depot_tools-damaged-c11-4-20261114`가 정상 checkout과 같은 revision이고 tracked 파일 삭제 상태였는지 확인했다. 루트 `.gitignore`가 제외하는 중복 산출물로 분류해 정확한 경로만 제거했다. | 통과 — 정상 checkout은 유지 |
| 2 | 잘못된 형제 디렉터리 삭제 | 삭제 코드는 대상 basename과 `build/` 직계 부모를 검사했다. `build/depot_tools` 정식 checkout은 건드리지 않았다. | 통과 — 경로 한정 |
| 3 | 다른 프로세스의 동시 사용 | 정리 전 `depot_tools`, Ninja, Cargo/Rust, Gradle 관련 프로세스와 열린 파일 핸들을 확인했다. 활성 빌드 프로세스는 보이지 않았다. | 통과 — 확인된 활성 사용자 없음 |
| 4 | 정식 도구 상태 손상 | 유지한 `build/depot_tools`의 revision은 `41c9bd890277c2f551499d171d215dfdf5dab97d`이고 작업 트리는 clean이다. | 통과 — 동일 revision 보존 |
| 5 | 패키지 설치 캐시를 프로젝트 파일로 오인 | Bun·npm의 전역 다운로드 캐시만 정리했다. 저장소의 manifest, lockfile, `node_modules`는 삭제하지 않았다. | 통과 — 의존성 선언·설치물 보존 |
| 6 | Cargo 삭제로 근거 산출물을 잃음 | `target/c11-4-pr-candidate-pass05`는 `.gitignore` 대상 Cargo `target` 출력이었다. tracked source와 `spec/internal/evidence`는 유지하고 `target/debug`도 보존했다. | 통과 — 재생성 캐시만 제거 |
| 7 | 공간 회복량을 과장 | 개별 크기를 단순 합산하지 않고 정리 뒤 `df -h /`의 현재 가용량 25 GiB만 기록했다. | 통과 — 직접 측정값 사용 |
| 8 | APFS 용량 표기 혼동 | `df` 결과의 GiB 표시를 계획에 명시하고 25 GB처럼 십진 단위로 바꾸어 적지 않았다. | 통과 — 단위 명시 |
| 9 | 즉시 사용 가능한 공간과 reserve 혼동 | 25 GiB 전체를 checkout에 쓸 수 있다고 간주하지 않는다. 로컬 reserve와 build peak가 아직 산정되지 않아 gate를 닫았다. | 통과 — reserve 미확정 fail-closed |
| 10 | 오래된 2026-11-30 snapshot을 현재 상태로 오인 | 계획은 400 MiB를 11월 30일 당시 관측으로 보존하고 12월 1일 별도 재측정 결과를 뒤에 추가했다. | 통과 — 시간별 관측 분리 |
| 11 | Chromium source와 DEPS 크기 누락 | 계획의 예산표가 source와 DEPS를 함께 포함하고 동일 환경의 산정 근거가 없으면 fetch하지 않도록 한다. | 통과 — checkout 비용 미측정 상태 표시 |
| 12 | `--git-cache` 설명의 범위 확대 | 공식 안내의 약 30 GB는 공유 Git cache 값으로만 기록했다. checkout 또는 `chrome` 빌드 최소량으로 사용하지 않는다. | 통과 — 수치 범위 제한 |
| 13 | `--no-history`가 공간 gate를 대체한다고 오해 | shallow fetch가 전체 의존성·작업 트리·빌드 산출물의 크기를 증명하지 않는다고 계획에 남겼다. | 통과 — 자동 허가 없음 |
| 14 | 임의의 300 GB gate 부활 | 이전 임의값은 철회한 상태로 유지하고 ChromiumOS 수치를 macOS에 대입하지 않는다. | 통과 — 대상 OS 수치 분리 |
| 15 | `depot_tools` 미설치라고 잘못 보고 | repo-local checkout의 revision과 `fetch --help` 실행을 확인했다. 전역 PATH에 없다는 사실과 도구가 없다는 주장을 구분했다. | 통과 — local/global 구분 |
| 16 | GN 실행 파일 존재를 launcher로 추정 | `gn` script가 존재해도 실제 GN binary는 현재 checkout 밖에서 해석되지 않는다. 계획은 이것을 fetch 전 별도 설치 요구로 과장하지 않고 checkout 이후 확인한다. | 통과 — launcher와 binary 구별 |
| 17 | help 호출을 실제 fetch로 과장 | `fetch --help`만 실행했고 소스 fetch·DEPS sync는 수행하지 않았다고 계획에 명시했다. | 통과 — 실행 사실 경계 |
| 18 | Xcode/toolchain 호환 확인 생략 | Xcode 26.2와 arm64는 host fact일 뿐 pinned Chromium target/toolchain 성공 근거가 아니라고 유지했다. | 통과 — 호환 완료 주장 없음 |
| 19 | 저장 공간 조사만으로 C11.4 완료 처리 | 공식 `78/214`, C11.4/C11 미완료, 계약 `0.1.0`을 변경하지 않았다. | 통과 — 제품 상태 불변 |
| 20 | 다음 작업이 모호하거나 과도하게 확대 | 다음 허용 작업은 같은 macOS·arm64·GN args·`chrome` target에 대한 용량 근거 확보와 reserve를 포함한 공간 예산 검증이다. 조건이 입증되기 전 fetch/build/원인 결론을 금지한다. | 통과 — 실행 gate 명시 |

## 결론

계획은 현재의 25 GiB만으로 Chromium checkout이나 `chrome` build를 시작할 수 있다고 주장하지 않는다. repo-local `fetch`는 실행 가능하지만, 고정 revision의 소스·DEPS 및 동일 target peak build 크기와 별도 reserve를 증명할 자료가 없어 runtime 관측은 아직 시작하지 않았다. 이 계획 검토는 그 실행 증거를 대신하지 않는다.
