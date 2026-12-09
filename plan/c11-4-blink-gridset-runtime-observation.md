# C11.4 고정 Blink `GridSet` runtime 관측 계획

## 상태와 범위

**상태:** pass01에서 main-owned Chrome 기준선과 3,840 RuntimeSession 표본을 재생성했다. 20개 1 LayoutUnit 후보 차이는 기록했으나 원인 단계는 미확정이다. 동일 target의 Content Shell 자원 예산과 source instrumentation은 다음 gate로 남아 있다.

**공식 상태:** C11.4/C11 미완료 · 공식 완료 `78/214` · 내부 계약 `0.1.0` 유지. [공식 구현 상태](../spec/STATUS.md)

이 계획은 four-fit Grid row sizing에서 보고된 1 LayoutUnit 차이를 고정 Chromium revision의 실제 `GridSet` 생성·기여량 변경 단계와 대조하는 내부 원인 분석을 다룬다. 제품 API·지원 계약이나 Spinon 알고리즘을 바꾸지 않는다. 이전 초안은 여섯 four-fit 사례와 네 mismatch 사례를 혼용했고, 입력 scene map과 source inventory를 작업 폴더의 미병합 자료에 의존했다. 따라서 그 개수·scene ID·원인 주장을 재현된 기준값으로 취급하지 않는다. 첫 단계에서 main에 있는 입력으로 Chrome oracle를 다시 실행하고 새로운 manifest를 만들어야 한다.

기존 four-fit mixed row-span 제품 범위는 [C11.4 계획](c11-4-root-html-repeated-text-row-span-four-fit-mixed-auto-minimum.md)을 따른다. 이 계획은 그 실행 trace를 재구현하지 않으며 Blink 내부 관측 경계만 추가한다.

## 재현 가능한 기준선 gate

기준 fixture는 main에 병합된 `tests/fixtures/css/c11/root-html-grid-repeated-text-row-span-four-fit-mixed-auto-minimum-precomparison.html`이다. `origin/main`의 해당 파일 SHA-256은 `66593c91c6861a227afec578f4d9b3cde2d27d87e396462c6ca63a7b374f0e6b`이다. 실행 전 현재 `origin/main`의 fixture hash를 다시 확인하고, scene generator·CSS/HTML 입력·runner 설정의 bytes를 새 manifest에 기록한다.

이전에 언급한 `oracle-scene-map-pass14.json`, Chrome executable hash, scene ID 목록은 `origin/main`에 없다. 새 manifest를 만들 때 Chrome `157.0.8103.79` 실행 파일의 실제 SHA-256과 버전, 입력 hash, 각 scene의 ID·최종 row vector·LayoutUnit 차이를 다시 수집한다. four-fit 후보 전체와 five-fit positive control을 명시하고, 실제 mismatch subset을 결과로부터 결정한다. 이전 문서의 “6개 장면” 또는 “4개 mismatch” 수치를 미리 강제하지 않는다. mismatch가 재현되지 않거나 positive control이 기준과 다르면 Blink checkout이나 계측으로 진행하지 않고 계획을 다시 검토한다.

## 현재 실행 전제와 resource gate

2026-12-09 13:36 KST의 read-only host 표본은 arm64, Xcode 26.2 build 17C52, `/System/Volumes/Data` 가용 `76,337,696 KiB`(약 `72.80 GiB`), APFS container free `78,169,800,704 bytes`(약 `78.17 GB`)다. repo-local `build/depot_tools`는 revision `41c9bd890277c2f551499d171d215dfdf5dab97d`에서 clean이다. 상세 표본은 [host resource snapshot](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-plan-2026-12-09/host-resource-snapshot-pass03.md)에 둔다.

이 free-space 표본은 Chromium source fetch 또는 빌드 허가가 아니다. 고정 macOS·arm64·GN args·target에 대한 source/DEPS 크기, `content_shell` peak intermediate/output, 보존할 baseline·계측 binary와 trace 크기 및 별도 reserve가 측정되지 않았다. 이 값을 같은 target의 재현 가능한 근거로 계산하지 못하면 fetch·GN generation·build를 시작하지 않는다. 저장 공간 확보를 위해 Spinon source/evidence, V8, simulator 또는 다른 프로젝트 데이터를 지우지 않는다.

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

대상은 `//content/shell:content_shell`이다. GN 출력 경로는 `out/C11BlinkObserve`로 고정한다. `symbol_level = 1`은 최소 backtrace 심볼을 남기며, trace에는 진단할 상태값을 별도로 기록한다. 공식 macOS 안내가 명시한 기본 Debug/component 구성을 기준으로 하고, host의 기본값에 기대던 OS·CPU도 명시한다. 이 GN 프로필은 공간 예산이나 빌드 허가가 아니다. 각 인자는 pinned [macOS 빌드 안내](https://chromium.googlesource.com/chromium/src/+/6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f/docs/mac_build_instructions.md), [macOS 디버깅 안내](https://chromium.googlesource.com/chromium/src/+/6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f/docs/mac/debugging.md), [GN 기본 설정](https://chromium.googlesource.com/chromium/src/+/6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f/build/config/BUILDCONFIG.gn), [Content Shell target](https://chromium.googlesource.com/chromium/src/+/6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f/content/shell/BUILD.gn)에 고정한다.

현재 공개된 pinned 안내에서 이 프로필의 source/DEPS checkout bytes나 clean `content_shell` build peak은 찾지 못했다. 특히 다른 OS·다른 GN args·다른 revision의 Chromium 수치를 이 Mac target 예산으로 대입하지 않는다. 동일 프로필의 재현 가능한 byte 측정과 보존 binary·trace 크기 및 별도 reserve가 확보될 때까지 fetch·GN generation·build는 닫혀 있다.

같은 revision의 macOS 빌드 안내는 선택형 `fetch --git-cache`가 가져오는 모든 저장소를 공유 Git object mirror에 두며 Chromium의 경우 약 30 GB라고 설명한다. 이 값은 Git cache의 대략치이지 작업 트리·DEPS checkout·CIPD/hook 도구·`out/C11BlinkObserve` clean build peak·보존 artifact·reserve를 합한 크기가 아니다. 이 진단은 전체 Git 이력이 필요하지 않으므로 resource gate가 열린 뒤 `fetch --no-history --nohooks chromium`으로 checkout을 만들고, `gclient sync --revision src@6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f --no-history --nohooks`로 source와 DEPS를 고정한다. `gclient runhooks`의 도구 용량도 별도로 예산화한 뒤 실행한다. shared `--git-cache`는 선택하지 않는다. 이 fetch 경로도 정확한 source/DEPS bytes나 build peak을 보증하지 않으므로 현재 host free-space 표본만으로 gate를 열지 않는다. [고정 revision의 macOS 빌드 안내](https://chromium.googlesource.com/chromium/src/+/6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f/docs/mac_build_instructions.md)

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
2. 고정한 `out/C11BlinkObserve` GN args와 `//content/shell:content_shell` target을 기준으로 source/DEPS checkout bytes, `gclient runhooks`의 CIPD/toolchain bytes, target peak, 보존 artifacts와 local reserve를 각각 바이트 단위 근거로 예산화한다. 근거가 없거나 현재 가용 공간이 peak와 reserve보다 작으면 source fetch를 시작하지 않는다.
3. gate 통과 뒤 Spinon checkout 바깥의 고유 경로에서 `fetch --no-history --nohooks chromium`으로 checkout을 만들고, `gclient sync --revision src@6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f --no-history --nohooks`로 pinned Chromium source와 DEPS를 맞춘다. toolchain hooks는 별도 footprint gate 뒤에 실행한다. shared `--git-cache` mirror는 사용하지 않는다. source·DEPS·toolchain manifest 및 clean state를 기록한다.
4. pinned source에서 정적 source-site inventory를 만들고 scene fixture와 연결한다. 계측하지 않은 Content Shell baseline을 빌드해 Chrome oracle의 모든 manifest scene과 geometry parity를 확인한다. 하나라도 다르면 관측을 멈춘다.
5. inventory와 runtime event schema를 고정한 다음 필요한 지점만 임시 계측한다. patch hash를 기록하고 동일 revision의 계측 binary를 만든다. Inventory 밖 sizing mutation을 발견하면 build 전에 계획과 20관점 검토를 갱신한다.
6. 각 manifest scene을 baseline binary, 계측 binary/category-off, 동일 binary/category-on에서 fresh process로 실행한다. geometry는 세 조건 모두 비교한다.
7. parser가 inventory의 모든 필수 event와 buffer 상태를 검증한 뒤 동일 scene을 새 process에서 반복한다. event/value 순서가 불안정하면 root cause를 보류한다.
8. pinned Blink의 최종 set placement와 main-owned Spinon comparison evidence를 단계별로 대조한다. 비교 입력이나 Spinon trace가 main에서 확인되지 않으면 그 경계를 추가 evidence로 먼저 고정하고 원인을 단정하지 않는다.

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

## 2026-12-09 pass01 기준선·RuntimeSession 결과

병합된 fixture SHA-256을 확인하고 pinned Chrome 157.0.8103.79에서 138,240 scene을 새로 수집했다. verifier는 138,240/138,240 scene을 통과했으며 main-owned 이전 scene stream과도 138,240/138,240 byte-identical하다. 새 RuntimeSession 표본은 3,840 scenes이며 current source 비교에서 20개 item-frame component가 ±1 LayoutUnit 차이를 보였다. Uniform endpoint positive control 11,520 scenes는 통과했다. 상세 hash·실행 범위·후보 목록·한계는 [pass01 evidence](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-2026-12-09/README.md)와 [mismatch candidates](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-2026-12-09/runtime-candidate-diff-pass01.json)에 기록한다. 이 차이는 Blink 또는 Spinon의 원인을 확정하지 않는다. Chromium source/DEPS 및 같은 Content Shell target의 peak/reserve byte 예산은 아직 산출하지 않았으므로 fetch·GN·build gate는 닫혀 있다. C11.4/C11 미완료, 공식 78/214, 계약 0.1.0 유지.

## 계획 검토 기록

- [초기 20관점 검토](c11-4-blink-gridset-runtime-observation-plan-review-20.md)
- [2026-12-01 host/storage 20관점 검토](c11-4-blink-gridset-runtime-observation-plan-review-pass02-20.md)
- [2026-12-02 target/resource 20관점 검토](c11-4-blink-gridset-runtime-observation-plan-review-pass03-20.md)
- [2026-12-09 main 근거·실행 입력 정합성 20관점 검토](c11-4-blink-gridset-runtime-observation-plan-review-pass04-20.md)
- [2026-12-09 pass01 결과·다음 gate 검토 20관점](c11-4-blink-gridset-runtime-observation-plan-review-pass05-20.md)
- [2026-12-09 고정 GN 프로필·resource gate 검토 20관점](c11-4-blink-gridset-runtime-observation-plan-review-pass06-20.md)
- [2026-12-09 최신 호스트 표본과 이전 기록 구분 검토 20관점](c11-4-blink-gridset-runtime-observation-plan-review-pass07-20.md)
