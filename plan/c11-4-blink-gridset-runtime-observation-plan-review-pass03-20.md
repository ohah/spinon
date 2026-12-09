# C11.4 Blink GridSet runtime 관측 계획 pass03 검토 20개

**검토 대상:** [갱신 계획](c11-4-blink-gridset-runtime-observation.md) · SHA-256 `c7631c373c7d788e650086efc54dd06ab253294151127fadf44304c194db24ec`.

2026-12-02 저장 공간 확보 후 현재 host 값과 `content_shell` 후보를 반영한 실행 계획을 서로 다른 실패 관점에서 다시 검토했다. 이 표는 계획 검토다. Chromium checkout, GN generation, 빌드, 장면 실행, Blink runtime trace 또는 제품 구현 검증을 했다는 뜻은 아니다.

| # | 독립 실패 관점 | 공격 및 확인 | 판정 |
|---:|---|---|---|
| 1 | 소스와 생성물을 함께 지우는 경로 선택 | 제거 경로는 `.gitignore` 대상 `target/`뿐이었다. Cargo가 생성한 산출물이며 tracked source/evidence 아래가 아니다. | 통과 — 생성물만 정리 |
| 2 | 다른 빌드 프로세스가 target을 사용하는 중 삭제 | 정리 직전 Cargo/Rust/Ninja/Gradle/Xcode 프로세스를 확인했고 해당 빌드는 보이지 않았다. 명령은 `cargo clean --target-dir target`로 한정했다. | 통과 — 범위와 시점 기록 |
| 3 | 실제 삭제 범위가 예상과 다른 상황 | dry-run은 18,401 files·4.8 GiB, 실제 Cargo 보고는 18,401 files·5.8 GiB였다. 대상은 동일한 workspace target directory다. | 통과 — 도구 사전 확인과 결과 대조 |
| 4 | 논리 파일 크기를 APFS 회수량으로 잘못 보고 | `df`는 정리 전 `13,625,212 KiB`, 직후 `18,684,872 KiB`였고 증가분은 약 4.83 GiB다. Cargo의 5.8 GiB와 별도 기록한다. | 통과 — 측정 계층 구분 |
| 5 | 생성물 삭제를 저장소 변경 삭제로 오인 | `git check-ignore`에서 `target/`가 제외됨을 확인했다. uncommitted source/evidence를 `git clean`, checkout, reset으로 제거하지 않았다. | 통과 — Git 작업물 보존 |
| 6 | 비워도 되는 다른 앱/프로젝트 데이터를 과잉 삭제 | V8 source, Spinon evidence/build, Maru·ZNTC 조사 산출물, mise toolchain, simulator·Android·Colima 자료는 건드리지 않았다. | 통과 — 비대상 보존 |
| 7 | 현재 여유 공간만으로 Chromium 실행을 허용 | 가용 약 17.8 GiB를 기록했지만 source/DEPS, target peak, 저장할 binary/trace, 별도 reserve가 측정되지 않아 fetch gate는 닫혀 있다. | 통과 — 실행 조건 불충족 유지 |
| 8 | Content Shell이 더 작아 공간이 충분하다고 추정 | 계획은 Content Shell의 target/output이 더 작다는 주장을 하지 않는다. source/DEPS와 해당 target peak를 같은 host와 GN args에서 측정하도록 했다. | 통과 — 미측정 크기 비교 금지 |
| 9 | `--git-cache` 수치를 전체 checkout/build에 대입 | 약 30 GB는 공유 Git cache 설명 범위로만 남기고, 총 필요 공간 근거로 사용하지 않는다. | 통과 — 공식 수치의 범위 보존 |
| 10 | tool launcher가 GN 준비 완료를 증명한다고 간주 | repo-local `fetch --help` 성공과 `autoninja`·`gn`·`ninja` launcher 존재만 기록한다. GN binary·checkout 이후 실행은 아직 확인하지 않았다. | 통과 — 도구 실행 범위 제한 |
| 11 | pinned source inventory와 실행 target revision 불일치 | pinned revision을 유지하고 checkout 뒤 6개 source file 전체 hash 및 16개 site hash를 대조하기 전 instrumentation을 금지한다. | 통과 — source freshness gate 유지 |
| 12 | Content Shell을 기존 Chrome oracle로 대체 | Chrome 157 바이너리와 hash를 독립 oracle로 유지한다. Content Shell은 진단 후보이지 기준 browser가 아니다. | 통과 — 역할 분리 |
| 13 | 네 mismatch만 맞고 positive control이 다르게 동작 | 기존 일곱 scene 전체를 비교하고 five-fit `207425` control까지 exact LayoutUnit 일치를 요구한다. | 통과 — 음성·양성 장면 모두 포함 |
| 14 | shell의 UA style·font·platform 차이를 Blink 원인으로 오판 | OS/build, locale, viewport/scale, computed font와 입력 hash를 저장하고 하나라도 다른 cohort는 비교에서 제외한다. | 통과 — 실행 환경 동등성 요구 |
| 15 | Content Shell CDP endpoint가 외부에 노출 | remote debugging은 loopback `127.0.0.1`에 임의 전용 port만 열도록 명시했다. fixture resource도 localhost 한정이고 외부 접근은 차단한다. | 통과 — 진단 endpoint 격리 |
| 16 | category-on 계측이 계산 결과를 바꿈 | category-off baseline과 category-on 같은 binary를 모두 실행하고 두 결과와 oracle의 geometry 일치를 요구한다. 계측 patch는 기존 arithmetic을 대체하지 않는다. | 통과 — 관측 영향 감시 |
| 17 | 내부 event가 버려졌는데 trace가 완료로 표시 | dropped/lost count, flush 성공, 필수 inventory site의 runtime 도달 또는 조건부 미도달 근거를 기록한다. 누락이면 `Incomplete`다. | 통과 — 손실을 완료로 승격하지 않음 |
| 18 | DOM identity 또는 layout pass를 추정으로 연결 | A–E fixture identity를 `LayoutGrid`/`GridItemData`에 연결하고 mapping 증거가 없거나 pass가 생략되면 해당 trace를 `Incomplete`로 둔다. | 통과 — 추정 mapping 금지 |
| 19 | Content Shell이 scene oracle와 다르지만 내부 trace로 원인을 단정 | 하나라도 Chrome 157 vector가 다르면 계측을 진행해도 제품 원인 결론을 내지 않고 target 선택 계획을 새로 검토한다. | 통과 — 불일치 중단 경로 |
| 20 | 자원 조사 또는 이 계획 수정으로 완료 수·범위를 부풀림 | C11.4/C11 미완료, 공식 78/214, 계약 0.1.0을 유지하고 Android/iOS·GPU readback·WPT·전체 Grid 적합성은 별도 범위로 남겼다. | 통과 — 상태와 한계 보존 |

## 결론

이번 계획은 `content_shell`을 조건부 진단 target 후보로 삼되, Chrome 157와의 일곱 scene exact parity, pinned source hash, 측정된 target resource budget과 reserve를 모두 갖추기 전에는 checkout/build를 시작하지 않는다. 현재 가용 공간 약 17.8 GiB는 해당 gate를 통과한 값이 아니다. 따라서 이 검토 뒤에도 Blink runtime 관측은 미실행이며 C11.4 완료 판정을 바꾸지 않는다.
