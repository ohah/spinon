# S03.3 · 같은 문서의 반복 검사와 마지막 참조 해제

2026-12-29 · [비교 계획](../../../../plan/s03-repeat-scan.md) · [계약 0021](../../0021-s03-dom-node-lifecycle.md#같은-문서와-같은-참조-목록) · [고정 JS 입력](../../../../spikes/js-compat/scan-checks.inc) · [계측 위치](../../../../native/v8/src/fixtures/collection_timing.h) · [회차별 분포](summary.json)

Android 17 API 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator에 Rust 1.100.0 기본 spinon-ffi release, C++20 -O2 전용 GC 시험 프로그램, V8 7b50b62cb18f28617959e8452e2cd18195b38bcf를 연결했다. 두 환경 모두 JIT 허용 빌드다. 같은 C++ 코드에서 [기존 Rust](base.sha256) 7308fc57c와 [재사용을 넣은 Rust](candidate.sha256)를 바꿨다. 각 OS의 V8 GN 설정 해시는 두 방식에서 같다. [시작 순서](starts.txt)는 기준·변경, 변경·기준, 기준·변경이다. 매번 새 프로세스에서 iOS 다음 Android로 실행했다.

## 관측

표의 값은 JS 소유 스레드 CPU 시간의 중앙값과 p95다. 단위는 ms다. 반복 구간은 각 방식에서 3회 × 12개 표본을 합치고 오름차순 N×백분율의 올림 순번을 사용했다. 마지막 해제는 각 3개 표본이므로 p95는 최댓값이다. 같은 프로세스의 반복치는 서로 독립적인 표본으로 가정하지 않는다.

| 환경 | 단계 | 전체 계산 | 변경 후 |
| --- | --- | ---: | ---: |
| Android | 16,385개 참조 유지 | 10.242 / 19.298 | 0.275 / 0.740 |
| Android | 자식 하나 유지 | 7.349 / 27.202 | 0.363 / 3.267 |
| Android | 마지막 해제 | 17.653 / 20.614 | 19.692 / 26.845 |
| iOS | 16,385개 참조 유지 | 11.202 / 12.722 | 0.132 / 0.162 |
| iOS | 자식 하나 유지 | 9.661 / 11.072 | 0.122 / 0.138 |
| iOS | 마지막 해제 | 15.705 / 20.430 | 14.397 / 14.958 |

네 반복 구간 모두 사전에 정한 CPU 중앙값 기준을 만족했다. Android에서 마지막 해제의 중앙값은 2.039ms 더 길었다. 세 번의 실행에서 관찰한 차이의 원인은 판정하지 않는다. 마지막 해제는 두 방식 모두 전체 도달성 검사와 실제 삭제를 수행한다. 첫 생성이나 참조 수 변경, 실제 삭제의 개선을 주장하지 않는다.

단조 시계로 잰 전체 참조 유지 구간의 경과 시간 중앙값은 Android 10.895→0.275ms, iOS 12.431→0.132ms다. Android 실행 대기 증가량은 같은 구간에서 p95 3.798→0ms였다. Android 게스트의 /proc/thread-self/schedstat를 두 시계 바로 바깥에서 읽었다. 호스트의 가상 CPU 대기와 모든 중단 원인을 분리하지 못한다. iOS 실행 대기는 미측정이며 -1로 기록하고 통계에서 제외한다. 시계의 해상도와 읽는 순서가 달라 아주 짧은 입력에서는 CPU 측정치가 경과 시간을 조금 넘을 수 있다. 강제 GC는 타이머 시작 전에 수행한다. JS 실행 전체나 화면 표시까지 걸린 시간, 실기기 지연을 나타내지 않는다.

## 동작과 검토

- 12개 프로세스에서 각각 28회, 총 336회의 검사 결과를 대조했다. 모든 단계의 문서·표시 번호는 130이었다. 16,385개 노드와 16,415 문자열 단위를 한 자식만 남아도 유지했다. 마지막 참조를 놓은 뒤 두 수치가 0이고, 다음 검사에서는 빈 핸들도 0이었다. C++ 루트와 결과 버퍼는 각각 131,072B와 65,540B로 유지됐다. Rust에서 따로 보관한 ID 데이터는 전체 65,540B, 한 자식 4B다. 할당기 관리 비용과 RSS는 미측정이다.
- [Android 반복](android-repeat.log)과 [iOS 반복](ios-repeat.log)은 리스너가 자신을 캡처한 버튼과 형제를 1,024회 만들었다. 형제를 통해 원래 버튼을 호출하고 참조를 놓은 뒤 JS WeakRef와 노드·문자열·핸들 계수를 매회 검사했다. 각 기록에는 1회와 64회 간격의 17개 점검 행과 최종 호출 수가 있다. 강제 GC 없이 회수되는 시점과 외부 참조의 수명은 미검증이다.
- [Rust 대조](../../../../crates/spinon-runtime/src/host/document/collection/repeat_tests.rs)에서는 순서, 같은 길이의 다른 목록, 소유자·문서 변경, 실패한 변경, 작은 출력, 중복·누락 ID를 검사했다. 1,024묶음에서 두 번씩 항상 전체 계산하는 문서와 실제 회수 ID, 자원 계수, 변경 번호와 텍스트를 대조했다. [원본 재검사](../../../../spikes/js-compat/verify-scan.test.mjs)는 순서·빌드·회차 중복·시간·오류·참조 수를 바꾼 사본을 거부한다.
- [일반 세션·전용 세션·두 번들러의 앱 8개](separation/binary-checks.json)에서 측정용 문자열과 심볼은 전용 세션에만 있었다. Android 앱은 동적 심볼과 전체 문자열을 사용했다. [리스너 48회](separation/android-gc.log)와 [할당 보류·복구](separation/ios-alloc.log)를 두 플랫폼에서 재실행했다. [38개 편집 검사](../j10-dom-editing-2026-12-29/README.md)를 웹과 두 모바일에서 두 번들러로 재실행했다.

## 재현

[세션 환경](../../../../spikes/js-compat/README.md)에서 각각의 Rust 트리를 별도 출력 경로에 --locked --release -p spinon-ffi와 panic=abort로 두 모바일 대상에 빌드한다. C++ 빌드와 계측에는 이 변경의 스크립트를 공통으로 쓴다. 전용 Simulator 세트는 SPINON_SIM_DEVICE_SET, NDK llvm-nm은 LLVM_NM에 지정한다. vite와 rspack은 편집 검사의 출력 폴더다. 마지막 세 줄은 보관한 자료만 읽는다.

```sh
bash spikes/js-compat/build-engine.sh "$base" "$oldTarget" --listener-gc
bash spikes/js-compat/build-engine.sh "$candidate" "$newTarget" --listener-gc
bash spikes/js-compat/build-engine.sh "$ordinary" "$newTarget"
bash spikes/js-compat/run-scan-cost.sh "$base" "$candidate" "$out" "$avd" "$sim"
mkdir "$out/separation"
node spikes/js-compat/check-listeners.mjs "$out/separation" "$ordinary" "$candidate" "$vite" "$rspack" "$avd" "$sim" --scan
p=spec/internal/evidence/s03-repeat-scan-2026-12-29
node spikes/js-compat/verify-scan.mjs "$p" | cmp - "$p/summary.json"
node spikes/js-compat/check-listeners.mjs "$p/separation" --scan
node --test spikes/js-compat/verify-scan.test.mjs
```
