# C11.4 고정 Blink `GridSet` runtime 관측 계획

## 상태와 범위

**상태:** pass01에서 main-owned Chrome 기준선 138,240 scene과 RuntimeSession 표본 3,840 scene을 재생성했다. 그중 ±1 LayoutUnit 후보 20개는 2026-12-10 candidate-replay pass01에서 임시 진단으로 actual 값을 다시 관측했고 원본 stdout과 20/20 대조를 보존했다. 이는 후보 subset 결과이며 3,840 표본 전체 재실행·전체 RuntimeSession matrix·원인 확정은 아니다. 64 MiB APFS image의 통제 경로에서 파일·process·network 경계를 확인했지만, 52 GiB image와 Chromium 도구 자체는 실행하지 않았다. 새 mount의 host reserve/profile/hash/process 확인과 outbound risk 재검토가 끝나기 전에는 fetch·GN·build를 시작하지 않는다.

**공식 상태:** C11.4/C11 미완료 · 공식 완료 `78/214` · 내부 계약 `0.1.0` 유지. [공식 구현 상태](../spec/STATUS.md)

이 계획은 four-fit Grid row sizing에서 보고된 1 LayoutUnit 차이를 고정 Chromium revision의 실제 `GridSet` 생성·기여량 변경 단계와 대조하는 내부 원인 분석을 다룬다. 제품 API·지원 계약이나 Spinon 알고리즘을 바꾸지 않는다. 이전 초안은 여섯 four-fit 사례와 네 mismatch 사례를 혼용했고, 입력 scene map과 source inventory를 작업 폴더의 미병합 자료에 의존했다. 따라서 그 개수·scene ID·원인 주장을 재현된 기준값으로 취급하지 않는다. 첫 단계에서 main에 있는 입력으로 Chrome oracle를 다시 실행하고 새로운 manifest를 만들어야 한다.

기존 four-fit mixed row-span 제품 범위는 [C11.4 계획](c11-4-root-html-repeated-text-row-span-four-fit-mixed-auto-minimum.md)을 따른다. 이 계획은 그 실행 trace를 재구현하지 않으며 Blink 내부 관측 경계만 추가한다.

## 재현 가능한 기준선 gate

기준 fixture는 main에 병합된 `tests/fixtures/css/c11/root-html-grid-repeated-text-row-span-four-fit-mixed-auto-minimum-precomparison.html`이다. `origin/main`의 해당 파일 SHA-256은 `66593c91c6861a227afec578f4d9b3cde2d27d87e396462c6ca63a7b374f0e6b`이다. 실행 전 현재 `origin/main`의 fixture hash를 다시 확인하고, scene generator·CSS/HTML 입력·runner 설정의 bytes를 새 manifest에 기록한다.

이전에 언급한 `oracle-scene-map-pass14.json`, Chrome executable hash, scene ID 목록은 `origin/main`에 없다. 새 manifest를 만들 때 Chrome `157.0.8103.79` 실행 파일의 실제 SHA-256과 버전, 입력 hash, 각 scene의 ID·최종 row vector·LayoutUnit 차이를 다시 수집한다. four-fit 후보 전체와 five-fit positive control을 명시하고, 실제 mismatch subset을 결과로부터 결정한다. 이전 문서의 “6개 장면” 또는 “4개 mismatch” 수치를 미리 강제하지 않는다. mismatch가 재현되지 않거나 positive control이 기준과 다르면 Blink checkout이나 계측으로 진행하지 않고 계획을 다시 검토한다.

## 현재 실행 전제와 resource gate

2026-12-09 13:36 KST의 과거 read-only host 표본은 arm64, Xcode 26.2 build 17C52, `/System/Volumes/Data` 가용 `76,337,696 KiB`(약 `72.80 GiB`), APFS container free `78,169,800,704 bytes`(약 `72.80 GiB`)다. repo-local `build/depot_tools`는 revision `41c9bd890277c2f551499d171d215dfdf5dab97d`에서 clean이다. 상세 표본은 [host resource snapshot](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-plan-2026-12-09/host-resource-snapshot-pass03.md)에 둔다.

2026-12-10 pass04 read-only 표본은 arm64, Xcode 26.2 build 17C52, `/System/Volumes/Data` 가용 `88,364,796 KiB`(약 `84.27 GiB`), 같은 APFS container free `90,485,538,816 bytes`(약 `84.27 GiB`)다. 두 수치는 같은 계층의 중복값이 아니므로 계산에는 bytes로 환산한 작은 값을 쓴다. 측정값과 도구 조사는 [pass04 자원 재확인](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-resource-recheck-pass04-2026-12-10/README.md)에 보존한다.

이 free-space 표본은 Chromium source fetch 또는 빌드 허가가 아니다. 고정 macOS·arm64·GN args·target에 대한 source/DEPS 크기, `content_shell` peak intermediate/output, 보존할 baseline·계측 binary와 trace 크기 및 별도 reserve가 측정되지 않았다. 저장 공간 확보를 위해 Spinon source/evidence, V8, simulator 또는 다른 프로젝트 데이터를 지우지 않는다.

### 2026-12-10 상한이 있는 자원 측정 경로

64 MiB APFS sparsebundle을 임시로 만들어 용량 상한을 확인했다. 32 MiB 쓰기는 성공했고, 이어서 요청한 48 MiB 쓰기는 `No space left on device`와 exit code 1로 중단되어 29 MiB만 기록됐다. 볼륨은 97% 사용 상태에서 멈췄다. detach 후 임시 image를 제거했고 테스트 mount와 경로가 남지 않았으며, 호스트 여유 공간은 시험 전후 약 100 KiB 차이였다. 이 결과는 APFS image의 크기 상한만 검증한다. Chromium checkout 크기·도구 캐시의 실제 위치·동일 target 빌드 peak을 측정한 결과는 아니다.

동일 target의 자원 측정은 binary GiB(`1 GiB = 1,073,741,824 bytes`) 단위 상한을 사용한다. image를 만들기 직전에 `/System/Volumes/Data`의 `df -Pk` 가용 블록을 bytes로 환산하고 같은 host APFS container의 free bytes를 다시 읽어 작은 값을 `free_min_bytes`로 둔다. `free_min_bytes <= 32 GiB`이면 중단한다. 아니면 image 가상 용량을 `floor_to_GiB(min(52 GiB, free_min_bytes - 32 GiB))`로 계산한다. 결과가 1 GiB 미만이면 image를 만들지 않는다. image bundle은 `/System/Volumes/Data`와 같은 APFS container에 있는 저장 경로에 만들고, 생성 직후 `df`와 `diskutil`로 실제 volume 용량이 계산한 상한을 넘지 않는지 확인한다. 단계 사이에 image 크기를 늘리거나 줄이지 않는다. 각 단계 시작 전에 host 여유량과 image 사용량을 다시 읽는다. 작업 중 `/System/Volumes/Data`의 `df`는 1초, APFS container free는 5초 간격으로 확인하고 어느 한쪽이 32 GiB 이하가 되면 해당 작업의 감독 프로세스를 중단한다. 32 GiB는 OS 요구량이나 측정한 peak이 아니라 24 GiB 작업상 reserve, 4 GiB headroom, 4 GiB 추가 완충을 합한 운영 중단 기준이다. 이 감시는 외부 앱·OS의 독립 쓰기를 막지 못하며 1초 사이의 급격한 host 공간 감소도 완전히 방지하지 못한다. 외부 사용량이 줄면 원인과 무관하게 해당 단계와 후속 단계를 멈춘다. 64 MiB 검증을 실제 52 GiB image 또는 host 감시 검증으로 확대 해석하지 않는다.

checkout, 고정 `depot_tools` export, `out/C11BlinkObserveBaseline`, `out/C11BlinkObserveInstrumented`, 로그, 임시 디렉터리와 사용자별 캐시는 image 내부에 둔다. 두 GN output tree를 함께 보존해 baseline binary가 계측 build에 의해 덮이지 않게 하고, 두 tree의 동시 사용량도 image 상한에 포함한다. image bundle의 저장 경로와 mount 경로를 별도로 기록한다. 작업 원본 `build/depot_tools`는 수정하지 않고 확인한 commit `41c9bd890277c2f551499d171d215dfdf5dab97d`를 image 안으로 export한다. `HOME`, `TMPDIR`, `XDG_CACHE_HOME`도 image 내부 경로로 지정하고, `DEPOT_TOOLS_UPDATE=0`으로 도구 자동 갱신을 끈다. 로컬 `depot_tools`의 macOS cache 경로가 `~/Library/Caches/depot_tools`임을 확인했으므로 `HOME`도 image 내부여야 한다. `fetch`에는 `--git-cache`를 주지 않고 `GIT_CACHE_PATH`를 명시적으로 unset한다. 로컬 `fetch` 구현은 `--git-cache`일 때만 cache 경로를 설정한다. 각 단계에서 생성된 `.gclient`를 검사해 `cache_dir`가 지정되지 않았는지 확인한다.

process group은 디스크 쓰기 경계를 만들지 않는다. macOS `sandbox-exec`는 deprecated이며 host 진단 도구로만 쓴다. 2026-12-10의 64 MiB 통제 image에서는 exact profile allowlist, image 안/밖 쓰기, 사용자 경로 읽기 차단, outbound on/off 차이, 새 session 자식 종료와 잔존 process 부재를 확인했다. 새 52 GiB image 경로는 아직 만들지 않았으므로 같은 확인을 새 mount에서 다시 해야 한다. 통제 결과는 [network·격리 evidence](../spec/internal/evidence/c11-4-gridset-observation-network-controls-2026-12-10/README.md)에 있다.

profile은 기본 deny에 image 밖 쓰기 거부를 둔다. 사용자 데이터 노출을 줄이기 위해 `/Users`, `/System/Volumes/Data/Users`, `/Volumes`, Homebrew/local 경로, 알려진 임시 경로를 읽기 거부 목록에 둔다. profile에 `(allow file-read*)`가 남아 있어 이 목록에 포함되지 않은 host 경로 읽기까지 막지는 못한다. 이 점과 deprecated `sandbox-exec` 때문에 이를 완전한 보안 격리로 보지 않는다. network acquisition 전용 profile은 write-only profile에 `(allow network-outbound)`만 추가하며, host/destination allowlist는 지원하지 않는다. inbound allow 규칙은 없지만 별도 inbound packet test는 하지 않았다. 이 넓은 egress 한계를 승인된 고정 도구의 제한 실행으로 관리하고, user home·다른 volume·host 임시 디렉터리·Homebrew/local 경로·secret 환경 변수를 subprocess 입력에서 배제한다. 예상하지 못한 추가 egress나 파일 접근이 요구되면 중단하고 계획과 20관점 검토를 갱신한다.

supervisor는 process table을 약 100 ms 간격으로 읽고 host 여유 공간을 1초, APFS container 여유를 5초 간격으로 표본화한다. 매우 짧은 process나 표본 사이의 급격한 공간 감소를 놓칠 수 있고, PID를 다시 확인·종료하는 사이의 재사용 경쟁도 절대 배제하지 않는다. 통제는 관측한 자식이 이 제한된 방식으로 정리되는지 확인한 결과이지, 모든 daemon·새 session·외부 process를 추적한다는 보장은 아니다. 새 mount control에서 잔존 process가 있거나 감독기가 정확히 추적하지 못하면 Chromium 실행을 시작하지 않는다.

image 사용량과 단계별 산출물은 같은 시점의 원본 `df`·`diskutil` 출력 및 checkout/output 경로의 allocated-byte 측정으로 기록한다. 1초 표본에서 확인한 사용량은 sampled high-water mark이며 짧은 transient peak의 절대 최댓값이라고 부르지 않는다. image 용량 자체는 가능한 최대 사용량 상한으로 별도 기록한다. `du` 경로 합계, image volume 사용량 변화, host free 변화는 서로 다른 값으로 보존하며 하나를 다른 값의 대체치로 쓰지 않는다. `ENOSPC`가 발생하면 image와 로그를 보존하고 더 큰 image로 자동 재시도하지 않는다.

2026-12-10 pass04 표본에 위 계산을 적용하면 image 최대 가상 용량은 52 GiB이고 운영상 host 중단 기준은 32 GiB다. 이 상한은 정확한 Chromium 크기 추정치나 host의 절대 reserve 보장을 대신하지 않는다. 64 MiB profile control은 52 GiB image·Chromium 크기·build peak을 측정하지 않았다. pass10 계획 변경과 20관점 검토가 검토·병합되고, image 생성 직전 host 재측정 및 **새 mount 경로**의 profile hash·write/read/network·process control을 확인하기 전에는 Chromium fetch·GN generation·build를 실행하지 않는다.

고정 revision의 [macOS Chromium 빌드 안내](https://chromium.googlesource.com/chromium/src/+/6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f/docs/mac_build_instructions.md)는 Xcode·SDK와 build setup을 설명하지만 이 target의 peak 공간을 보증하지 않는다. [Content Shell 안내](https://chromium.googlesource.com/chromium/src/+/6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f/docs/testing/web_tests_in_content_shell.md)는 실행과 CDP 연결을, 같은 revision의 [GN target 정의](https://chromium.googlesource.com/chromium/src/+/6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f/content/shell/BUILD.gn)는 macOS target을 설명한다. WPT 실행에 필요한 `blink_tests`는 이 계획의 단순 Content Shell 진단 target과 구분한다. Content Shell은 Chrome oracle를 대체하지 않는다.

### 고정 진단 빌드 프로필

resource 산정과 실행 결과가 서로 다른 빌드 구성을 가리키지 않도록 Chromium revision `6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f`에서 다음 프로필을 고정한다.

```gn
target_os = "mac"
target_cpu = "arm64"
is_debug = true
is_component_build = true
symbol_level = 1
is_official_build = false
is_chrome_branded = false
```

대상은 `//content/shell:content_shell`이다. 기준 빌드 GN output은 `out/C11BlinkObserveBaseline`, 계측 빌드는 `out/C11BlinkObserveInstrumented`로 분리하며 args는 동일하게 유지한다. `symbol_level = 1`은 최소 backtrace 심볼을 남기며, trace에는 진단할 상태값을 별도로 기록한다. 공식 macOS 안내가 명시한 기본 Debug/component 구성을 기준으로 하고, host의 기본값에 기대던 OS·CPU도 명시한다. 이 GN 프로필은 공간 예산이나 빌드 허가가 아니다. 각 인자는 pinned [macOS 빌드 안내](https://chromium.googlesource.com/chromium/src/+/6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f/docs/mac_build_instructions.md), [macOS 디버깅 안내](https://chromium.googlesource.com/chromium/src/+/6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f/docs/mac/debugging.md), [GN 기본 설정](https://chromium.googlesource.com/chromium/src/+/6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f/build/config/BUILDCONFIG.gn), [Content Shell target](https://chromium.googlesource.com/chromium/src/+/6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f/content/shell/BUILD.gn)에 고정한다.

현재 공개된 pinned 안내에서 이 프로필의 source/DEPS checkout bytes나 clean `content_shell` build peak은 찾지 못했다. 특히 다른 OS·다른 GN args·다른 revision의 Chromium 수치를 이 Mac target 예산으로 대입하지 않는다. 상한 image는 해당 미측정 크기를 안전하게 관찰하기 위한 실행 경계일 뿐, target이 상한 안에 들어온다고 보증하지 않는다. 상한에 닿으면 해당 단계의 측정은 불완전으로 남기고 다음 단계를 진행하지 않는다.

같은 revision의 macOS 빌드 안내는 선택형 `fetch --git-cache`가 가져오는 모든 저장소를 공유 Git object mirror에 두며 Chromium의 경우 약 30 GB라고 설명한다. 이 값은 Git cache의 대략치이지 작업 트리·DEPS checkout·CIPD/hook 도구·동시 보존할 `out/C11BlinkObserveBaseline`·`out/C11BlinkObserveInstrumented` build peak·보존 artifact·reserve를 합한 크기가 아니다. 이 진단은 전체 Git 이력이 필요하지 않으므로 image 안에서 `fetch --no-history --nohooks chromium`으로 checkout을 만들고, `gclient sync --revision src@6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f --no-history --nohooks`로 source와 DEPS를 고정한다. `fetch`의 `--git-cache` 옵션과 `GIT_CACHE_PATH`는 사용하지 않고 `.gclient`의 cache 설정도 확인한다. `gclient runhooks`, `gn gen`, baseline 및 계측 target build를 각각 별도 단계로 실행하며 같은 image 상한과 host 감시 아래 둔다. 이 절차는 정확한 크기를 사전 보증하지 않는다. [고정 revision의 macOS 빌드 안내](https://chromium.googlesource.com/chromium/src/+/6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f/docs/mac_build_instructions.md)

## 고정 source 조사와 계측 준비

Pinned revision은 Chromium `6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f`로 고정한다. 이전 작업 폴더에 있던 source-site inventory와 source audit는 `origin/main`에 없으므로 기존 16개 관측 지점, line hash, event 도달성 주장을 재사용하지 않는다. source checkout이 resource gate를 통과한 뒤, instrumentation 전에 main-owned 정적 inventory를 새로 만든다.

정적 조사에서는 다음 질문에 pinned source의 파일·symbol·line hash로 답한다.

- `GridSet`과 physical track 범위의 매핑, range·반복·collapsed track 처리.
- set aggregate 값과 per-track 값의 단위 및 정규화 경계.
- item contribution 후보의 입력 순서·정렬 기준·동률 처리.
- growth 대상 목록의 소유·별칭 여부와 proposal, batch, commit 순서.
- LayoutUnit 나눗셈의 raw 정수·분자·분모·몫·나머지와 잔여 공간 갱신 순서.
- contribution commit 뒤 base/growth limit를 변경할 수 있는 후속 sizing phase.
- grid layout invocation·axis·constraint·recalculation과 최종 geometry 관계.

Inventory는 관측 후보와 제외 이유를 모두 담는다. 특정 수의 source site를 선결하지 않는다. Build 후 도달하지 않은 지점은 삭제하지 않고 `not reached`와 조건을 기록한다. source hash·symbol·line 범위가 pinned checkout과 일치하지 않으면 계측을 중단하고 계획 및 20관점 검토를 갱신한다.

## 관측 실행 입력

Chrome oracle와 pinned Content Shell은 별도 실행물로 기록한다. 먼저 기준 fixture의 각 scene을 같은 host의 Chrome oracle에서 실행하고, 그 결과를 새 scene manifest로 고정한다. Content Shell baseline은 resource gate를 통과한 뒤 빌드한다. Content Shell의 scene projection과 최종 row vector가 Chrome oracle와 LayoutUnit 단위로 일치하지 않으면 계측하지 않는다.

각 실행 manifest에는 source revision, binary 및 patch hash, fixture·CSS·asset·runner hash, OS/build·architecture·Xcode·SDK·`depot_tools`, GN args, locale·viewport·device scale, 실제 사용 font와 computed font를 기록한다. 입력 또는 environment가 다른 scene은 같은 oracle 비교 cohort로 세지 않는다.

## trace 형식과 계측 한계

각 scene은 새 Chromium process에서 단독 실행한다. Grid·item identity를 DOM ID 또는 independently checked DOM preorder와 source-side ordinal로 대응한다. 대응이 증명되지 않으면 trace는 `Incomplete`다. layout pass와 grid ordinal을 모두 기록하며 마지막 pass를 임의로 고르지 않는다.

계측 event는 전용 disabled-by-default category로 제한한다. 주소·포인터 값을 identity로 사용하지 않는다. `GridSet`에는 pass-local ordinal, first track index, track count를 기록한다. LayoutUnit은 raw integer와 unit definition으로 남기고 무한 growth limit은 별도 sentinel로 표현한다.

최소 trace 필드는 다음과 같다.

1. source revision, binary/build args, scene·process·run ID, 입력 manifest hash.
2. sizing pass·phase, item identity, span, contribution kind.
3. available space kind/raw value, eligibility, growth potential, order.
4. 관련 `GridSet`의 ordinal·track range/count와 base/growth limit 전후 값.
5. 각 contribution proposal, limit 안팎의 proposed increase.
6. batch·commit 순서와 실제 track state mutation.
7. 최종 row vector, 누락·중복·잘림·계측 실패 상태.
8. event count, dropped/lost count, trace 종료·flush 확인.

제품 동작을 바꾸는 branch, 계측 실패를 감추는 fallback, sort tie 보정은 넣지 않는다. dropped event가 한 건이라도 있거나 종료·flush 확인이 없으면 scene은 `Incomplete`다. Fixture와 CDP endpoint는 loopback에만 열고 실행마다 전용 port를 쓴다.

## 실행 절차

1. read-only host snapshot을 갱신하고 main fixture hash를 확인한다. Chrome oracle의 실제 binary를 식별한 뒤 scene 후보·입력·geometry manifest를 새로 생성한다. mismatch subset과 positive control이 재현되지 않으면 여기서 멈춘다.
2. host 재측정으로 image 상한과 32 GiB 중단 기준을 bytes 단위로 계산한다. image bundle과 mount가 `/System/Volumes/Data`의 같은 APFS container에 있는지 확인한다. image 용량은 단계 사이에 바꾸지 않는다.
3. 새 mount에 맞춰 write-only/network profile을 생성하고 hash를 기록한다. supervisor가 각 profile/flag 조합을 exact allowlist로 검사하는지, image 안/밖 write, user-data 경로 차단, DNS/HTTPS on/off, process group 밖의 새 session child 종료, report 실패를 positive/negative control로 확인한다. profile mismatch는 대상 시작 전에 실패해야 한다. control 하나라도 실패하거나 잔존 process가 있으면 중단한다. 기존 64 MiB 결과를 새 mount 결과로 재사용하지 않는다.
4. 네트워크가 필요한 source acquisition에만 `--network-outbound`와 network profile을 함께 적용해 image 내부 고유 경로에서 `fetch --no-history --nohooks chromium` 및 pinned `gclient sync --revision src@6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f --no-history --nohooks`를 단계별로 실행하고 source·DEPS bytes를 측정한다. 두 명령은 URL allowlist가 없는 broad outbound를 가진다. `GIT_CACHE_PATH`는 subprocess 환경에서 제외하고 생성된 `.gclient`에 `cache_dir`가 없는지 검사한다. `ENOSPC`, host 여유 기준 도달, profile 위반 또는 image 밖 쓰기 관측이면 즉시 중단하고 산출물과 한계를 보존한다. shared `--git-cache` mirror는 사용하지 않는다.
5. source·DEPS를 성공적으로 동기화하면 `.gclient`, pinned `DEPS`, hook 명령과 CIPD package 선언을 hash와 함께 inventory하고, 실행될 command 및 필요한 network 단계가 검토 가능한지 확인한다. command를 검토할 수 없거나 입력이 pinned revision 밖에서 바뀌었으면 hook을 실행하지 않는다. 검토 가능한 clean 상태에서 `gclient runhooks`가 CIPD를 내려받아야 하는 경우에만 같은 outbound 예외를 명시적으로 사용해 실행하고 footprint를 별도 측정한다. 예상하지 않은 목적지·파일 접근, 실패 또는 중단이 있으면 결과를 보존하고 후속 단계를 진행하지 않는다. 실제 hook/tool 동작은 사전 curl control로 증명된 것이 아니다.
6. hook 단계가 끝난 경우에만 write-only profile로 `out/C11BlinkObserveBaseline`의 `gn gen`과 계측 전 `//content/shell:content_shell` build를 각각 실행한다. network가 필요한 동작이 발견되면 허용 범위를 즉시 넓히지 말고 중단해 계획과 20관점 검토를 갱신한다. source·generated files·baseline output footprint와 binary identity를 단계별로 보존하고, guard 실패나 image cap 도달 시 관측을 중단한다.
7. pinned source에서 정적 source-site inventory를 만들고 scene fixture와 연결한다. inventory와 runtime event schema를 고정한 다음 필요한 지점만 임시 계측한다. patch hash를 기록한 뒤 동일 args의 `out/C11BlinkObserveInstrumented`에 `gn gen`과 계측 `content_shell` build를 실행해 별도 footprint와 binary identity를 보존한다. Inventory 밖 sizing mutation을 발견하면 build 전에 계획과 20관점 검토를 갱신한다.
8. 각 manifest scene을 baseline binary, 계측 binary/category-off, 동일 binary/category-on에서 fresh process로 실행한다. geometry는 세 조건 모두 비교한다.
9. parser가 inventory의 모든 필수 event와 buffer 상태를 검증한 뒤 동일 scene을 새 process에서 반복한다. event/value 순서가 불안정하면 root cause를 보류한다.
10. pinned Blink의 최종 set placement와 main-owned Spinon comparison evidence를 단계별로 대조한다. 비교 입력이나 Spinon trace가 main에서 확인되지 않으면 그 경계를 추가 evidence로 먼저 고정하고 원인을 단정하지 않는다.

## 완료 판정

이 계획만으로는 구현·C11.4·CSS 지원 완료를 표시하지 않는다. `Blink 관측 완료`에는 다음을 모두 요구한다.

- main-owned fixture와 scene manifest, Chrome binary identity, source·build·patch·input hash가 보존된다.
- manifest의 mismatch cases와 positive control이 Chrome oracle에서 재현된다.
- baseline Content Shell, category-off, category-on geometry가 manifest의 모든 비교 scene에서 LayoutUnit 단위로 일치한다.
- 정적 inventory의 모든 실제 sizing mutation이 관측되거나 명시적 이유와 함께 제외되고 필수 event 누락이 없다.
- 반복 실행의 mapping과 결정적 sizing 값이 같거나, 불안정성을 기록해 결론을 보류한다.
- 차이의 첫 단계가 증거로 좁혀졌거나 구체적인 미확정 경계를 남긴다. 원인을 못 찾았어도 제품 기능·원인 확정으로 확대하지 않는다.

Android/iOS, GPU pixel readback, WPT, 전체 Grid 적합성은 이 진단의 완료 기준이 아니다. 이후 제품 수정은 별도 구현 계획과 독립 oracle, 플랫폼 검증, 새 구현/runtime 20관점 검토 및 PR diff 30관점 검토를 요구한다.

## 보존할 산출물

새롭고 비어 있는 `spec/internal/evidence/c11-4-blink-gridset-runtime-observation-YYYY-MM-DD/`에 README, host/toolchain/source/binary/patch/input manifests, Chrome scene manifest, 정적·runtime source inventory, trace schema·원본 trace·parser, scene별 geometry, category off/on 비교, 반복 결과, 실패·제외 목록을 보존한다. 이전 미병합 작업 폴더 자료를 증거로 복사하거나 기존 evidence를 수정·덮어쓰지 않는다. Chromium checkout·build artifacts는 evidence 디렉터리에 복사하지 않는다.

## 2026-12-09 pass02 호스트 자원 표본 (과거 기록)

pass02 당시의 호스트·저장 공간 표본은 [기록](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-plan-2026-12-09/host-resource-snapshot-pass02.md)에 보존한다. 그 표본의 `df` 가용량 71.91 GiB와 APFS 컨테이너 여유 77.18 GB는 서로 다른 계층의 과거 측정값이다. 현재 표본은 [pass03 읽기 전용 기록](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-plan-2026-12-09/host-resource-snapshot-pass03.md)이며, 두 기록 모두 Chromium source/DEPS 크기나 빌드 peak의 추정치가 아니다. 같은 타깃의 재현 가능한 자원 예산이 없으므로 fetch·GN 생성·build gate는 계속 닫혀 있다.

## 2026-12-10 pass04 APFS image 상한 사전 확인

새 host 및 64 MiB APFS sparsebundle 시험은 [pass04 근거](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-resource-recheck-pass04-2026-12-10/README.md)에 있다. 64 MiB 용량 상한·`ENOSPC` control과 2026-12-10의 sandbox/network control은 [별도 evidence](../spec/internal/evidence/c11-4-gridset-observation-network-controls-2026-12-10/README.md)에 보존한다. 후보 20개 actual 재생도 확인했지만 전체 3,840 sample·전체 138,240 scene RuntimeSession은 미실행이다. Chromium checkout·hooks·`content_shell`은 실행하지 않았고 source/DEPS·peak은 미측정이다. pass10 계획 검토와 변경 PR이 병합되어도 새 mount 재검증 및 최신 자원 gate가 통과하기 전에는 대형 image나 Chromium 도구를 시작하지 않는다.

## 2026-12-09 pass01 기준선·RuntimeSession 결과

병합된 fixture SHA-256을 확인하고 pinned Chrome 157.0.8103.79에서 138,240 scene을 새로 수집했다. verifier는 138,240/138,240 scene을 통과했으며 main-owned 이전 scene stream과도 138,240/138,240 byte-identical하다. RuntimeSession 표본 3,840 scene에서 20개 ±1 LayoutUnit 후보가 나왔다. 별도 2026-12-10 candidate-replay pass01 stdout으로 이 후보 actual 20/20을 다시 대조했고 14개 `+1 LU`, 6개 `-1 LU`를 확인했다. 전체 3,840 표본·전체 RuntimeSession matrix는 재실행하지 않았고 원인은 미확정이다. Uniform endpoint positive control 11,520 scene은 통과했다. 원본·후보 목록은 [pass01 evidence](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-2026-12-09/README.md), [candidate JSON](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-2026-12-09/runtime-candidate-diff-pass01.json), [2026-12-10 control/replay evidence](../spec/internal/evidence/c11-4-gridset-observation-network-controls-2026-12-10/README.md)에 있다. Chromium source/DEPS와 Content Shell peak/reserve는 미측정이라 fetch·GN·build gate는 계속 닫혀 있다. C11.4/C11 미완료, 공식 78/214, 계약 0.1.0 유지.

## 2026-12-10 pass10 network·candidate replay gate 보정

쓰기 전용 sandbox는 DNS/HTTPS를 허용하지 않아 Chromium acquisition에 사용할 수 없다. 별도 network mode는 기본 deny와 동일한 파일 write boundary를 두고 `network-outbound`만 추가한다. 이 권한은 모든 host로 나가는 연결을 허용하므로 목적지 allowlist가 아니다. profile/flag 불일치는 target 실행 전에 거부하며, 외부 파일 읽기·쓰기 경계, 알려진 사용자/volume/temp 경로 거부, HTTPS on/off, 새 session child 회수와 report/preflight 실패를 작은 control로 검사했다. `sandbox-exec`의 deprecated 상태와 `file-read*` broad allow의 잔여 한계는 남는다. 세부 원본·해시·범위는 [network/격리 및 RuntimeSession 후보 replay 근거](../spec/internal/evidence/c11-4-gridset-observation-network-controls-2026-12-10/README.md)와 그 [독립 evidence verifier](../spec/internal/evidence/c11-4-gridset-observation-network-controls-2026-12-10/verify_evidence.py)에 기록한다.

이 변경은 다음 단계의 network 예외와 control 절차를 구체화한 계획 수정이다. HTTPS control은 Chromium fetch 성공을 뜻하지 않는다. 현재 source fetch, `gclient sync`, CIPD hooks, GN, Content Shell 빌드, 전체 RuntimeSession matrix는 미실행이다. C11.4/C11 미완료 · 공식 완료 `78/214` · 내부 계약 `0.1.0` 유지.

## 계획 검토 기록

- [초기 20관점 검토](c11-4-blink-gridset-runtime-observation-plan-review-20.md)
- [2026-12-01 host/storage 20관점 검토](c11-4-blink-gridset-runtime-observation-plan-review-pass02-20.md)
- [2026-12-02 target/resource 20관점 검토](c11-4-blink-gridset-runtime-observation-plan-review-pass03-20.md)
- [2026-12-09 main 근거·실행 입력 정합성 20관점 검토](c11-4-blink-gridset-runtime-observation-plan-review-pass04-20.md)
- [2026-12-09 pass01 결과·다음 gate 검토 20관점](c11-4-blink-gridset-runtime-observation-plan-review-pass05-20.md)
- [2026-12-09 고정 GN 프로필·resource gate 검토 20관점](c11-4-blink-gridset-runtime-observation-plan-review-pass06-20.md)
- [2026-12-09 최신 호스트 표본과 이전 기록 구분 검토 20관점](c11-4-blink-gridset-runtime-observation-plan-review-pass07-20.md)
- [2026-12-09 pinned fetch·자원 해석 검토 20관점](c11-4-blink-gridset-runtime-observation-plan-review-pass08-20.md)
- [2026-12-10 APFS 상한·호스트 reserve 경로 검토 20관점](c11-4-blink-gridset-runtime-observation-plan-review-pass09-20.md)
- [2026-12-10 outbound network·host data 경계·candidate replay 검토 20관점](c11-4-blink-gridset-runtime-observation-plan-review-pass10-20.md)
