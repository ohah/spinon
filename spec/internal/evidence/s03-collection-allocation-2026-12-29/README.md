# S03.3 · 두 회수 버퍼의 할당 거부와 재시도

2026-12-29 · [계획](../../../../plan/s03-collection-allocation.md) · [내부 계약](../../0021-s03-dom-node-lifecycle.md#회수-버퍼-확장-실패) · [시험용 할당기](../../../../native/v8/src/fixtures/collection_allocator.h) · [실제 입력](../../../../spikes/js-compat/collection-checks.inc)

Android 17 API 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator에서 Rust 1.100.0의 릴리스 spinon-ffi, V8 7b50b62cb18f28617959e8452e2cd18195b38bcf를 연결했다. 시험용 C++ 빌드에서만 지정한 벡터의 다음 실제 할당 요청에 std::bad_alloc을 발생시켰다. 다른 메모리 할당에 압력을 가하지 않았다.

## 단계와 결과

[Android 22단계](android-alloc.log)와 [iOS 22단계](ios-alloc.log) 모두 아래 순서를 확인했다. 한 플랫폼에서 첫 세션의 세 묶음은 N=1, 17, 65다. 매번 첫 번째 노드는 이전 것과 동일해야 하며 WeakRef로도 확인한다. 모든 Text는 3단위다.

| 단계 | 노드 | 살아 있는 핸들 | 빈 핸들 | 그 단계의 보류 증가 |
| --- | ---: | ---: | ---: | ---: |
| root, 루트 목록 확장 거절 | N+1 | N+1 | 0 | 1 |
| retryRoot, 루트 복구 후 결과 목록 확장 거절 | N+1 | N+1 | 0 | 1 |
| drop, 참조 해제 뒤 결과 목록 확장 거절 | N+1 | 1 | N | 1 |
| retryDrop, 다음 검사에서 회수 성공 | 1 | 1 | N | 0 |
| retained, 실제 삭제 후 다시 검사 | 1 | 1 | 0 | 0 |

핸들 수는 검사 시작 시점이고 문서 계수는 회수 처리 뒤의 값이다. 두 플랫폼의 보류 합계는 루트 6회, 결과 12회다. 각 묶음의 문서 번호는 각각 2·19·84로 유지됐고 분리 노드의 변경이라 표시 트리 번호는 0이었다. JS 결과는 모두 성공이고 손상 표시는 없었다. 마지막 참조를 놓자 노드·문자열·살아 있는 핸들·빈 핸들이 0으로 돌아왔다. 두 번째 세션은 처음부터 오류·보류·용량이 없었으며, 할당이 없는 단계에 지정한 거부 요청은 그 다음 생성에 영향을 주지 않았다.

[Android 리스너 검사](android-gc.log)와 [iOS 리스너 검사](ios-gc.log)도 각각 24회와 렌더러 소유권 변경을 통과했다. [바이너리 8개](binary-checks.json)에서 전용 후크·입력 문자열과 심볼은 두 시험 프로그램에서만 검출됐다. Android 앱은 일반 심볼을 제거한 파일이어서 동적 심볼 표와 바이너리 전체 문자열을 검사했다. iOS 앱과 일반·시험 세션은 일반 심볼 표와 문자열을 확인했다. 두 번들러의 [38개 편집 입력](../j10-dom-editing-2026-12-29/README.md)으로 앱을 다시 빌드해 검사했다. 앱의 모든 내부 함수가 제거됐음을 동적 심볼 표만으로 판정하지 않는다.

## 실패 검토

- [첫 iOS 실행](initial/ios-reserved.log)에서는 결과 목록의 공간이 미리 확보돼 거부 요청이 실제 할당에 닿지 않았다. [Rust가 요구하는 크기](../../../../crates/spinon-runtime/src/host/document/collection.rs)를 확인하고 전체 노드 수가 이전 용량을 처음 넘는 지점에서 거절했다. [검사기](../../../../spikes/js-compat/verify-collection.mjs)는 이 예비 기록과 [계수를 바꾼 사본 30건](../../../../spikes/js-compat/collection.test.mjs)을 거부했다.
- [최초 바이너리 검사](initial/generic-marker.json)의 일반 문구 invalid target은 변경 전 V8의 FinalizationRegistry 오류에도 있었다. 전용 실패 문구로 바꿔 다시 빌드하고 비교했다. 원래 검사에서 심볼 표가 비어도 통과할 수 있던 부분은 할당 검사에서 표 크기를 확인하도록 바꿨다.
- 회수 오류 문자열을 동적 할당으로 만들던 경로를 고정 길이로 바꿨다. 일반 빌드에서는 세션마다 오류 기록용 1,024바이트를 둔다. 이 실험은 기기 전체 메모리 고갈, JS 힙 자체의 실패, 강제 회수 없이 도달하는 수집 주기나 실기기 성능을 검증하지 않았다.

## 재현

[세션 빌드 환경](../../../../spikes/js-compat/README.md)에서 두 모바일 대상의 기본 spinon-ffi를 빌드한다. vite와 rspack은 [편집 검사](../../../../packages/cli/scripts/check-dom.mjs)의 실제 앱 출력 디렉터리다. LLVM_NM에는 NDK의 llvm-nm을 지정한다. 마지막 두 명령은 저장한 결과만 사용한다.

```sh
bash spikes/js-compat/build-engine.sh "$base" "$CARGO_TARGET_DIR"
bash spikes/js-compat/build-engine.sh "$probe" "$CARGO_TARGET_DIR" --listener-gc
mkdir "$out"
node spikes/js-compat/check-listeners.mjs "$out" "$base" "$probe" "$vite" "$rspack" "$avd" "$sim" --allocation
node spikes/js-compat/check-listeners.mjs spec/internal/evidence/s03-collection-allocation-2026-12-29 --allocation
node --test spikes/js-compat/collection.test.mjs
```
