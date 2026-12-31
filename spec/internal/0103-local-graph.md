# 0103 · 로컬 그래프 읽기

**계약 버전** `0.1.0-draft` · X01·D02 공통 본문 · 내부 Rust 인터페이스

[spinon-graph](../../crates/spinon-graph)는 [R15의 필드와 예제](0013-r15-ota-chunk-compatibility.md)를 사용한다. 로컬 매니페스트는 BOM 없는 UTF-8 JSON 객체다. 첫 `graphSchemaVersion`은 따옴표 없는 정수 `1`이다. `"1"`, `1.0`, `1e0`, true, 다른 정수, 중복 키와 모르는 필드를 거부한다. 앱 버전이나 배포 순번으로 호환성을 추측하지 않는다.

## 호출

```rust
let mut loader = Loader::new(host);
let snapshot = loader.load(&json_bytes, |hex| File::open(store.join(hex)))?;
let entry = snapshot.entry("feed").ok_or(Error::Reference)?;
let shared = snapshot.resolve(entry, "./shared.js", "static");
let program = snapshot.javascript(entry);
let stylesheet = snapshot.resource("resource:feed-css");
```

- 앱 바이너리에서 신뢰할 수 있는 `Host`를 제공한다. 앱 ID·플랫폼·아키텍처·런타임 문자열을 각각 정확히 대조한다. 저장소 콜백은 검증된 해시의 64자리 소문자 16진수만 받는다. 파일 경로, 외부 요청과 저장소의 소유권은 호스트 책임이다.
- 검증은 기능 진입점에서 시작해 모든 정적·동적 청크와 CSS import·자원 참조를 방문한다. 이 단계의 JS 지정자는 `./`나 `../`로 시작하는 공백 없는 상대 문자열이다. 경로를 합치지 않고 출발 청크, 지정자, static 또는 dynamic 종류로 조회한다. 같은 출발점과 지정자가 두 종류에 존재하면 동일한 대상으로만 간다. 순환·공유를 허용하고 도달하지 못하는 항목과 임의의 외부 경로는 거부한다.
- `load`는 각 객체의 크기와 SHA-256을 재검사한 뒤 메모리 안에서 활성 스냅샷을 교체한다. 같은 객체를 참조하는 자원은 한 사본을 공유한다. 조회는 검증한 바이트를 빌리며 미등록 ID는 None이다. 검증 도중 실패하면 `active()`는 직전 상태다. 한 Loader에서 이미 성공한 snapshotId는 같은 JSON 바이트로만 재사용한다. 공백·필드 순서를 바꾼 재직렬화도 다른 본문으로 본다.
- 최초 로컬 구현은 매니페스트 4 MiB, 식별자 4096바이트, 객체당 64 MiB, 한 스냅샷 원본 합계 256 MiB, Loader당 성공한 고유 스냅샷 4096개까지다. 교체 중에는 이전 객체와 후보 객체가 함께 존재할 수 있다. 원격 전송과 압축 해제 한도는 별도다.

## 객체를 읽기 전의 후보

서명된 업데이트처럼 요청한 기능과 스냅샷을 먼저 확인해야 할 때는 [Loader::prepare](../../crates/spinon-graph/src/lib.rs)를 쓴다. 입력 원문의 지문, 호스트와 그래프 구조, 성공했던 ID의 재사용 조건을 확인한다. 준비한 후보가 가진 매니페스트에서 `id()`와 `entry(feature)`를 조회할 수 있다. 객체와 자원 본문은 이때 공개하지 않는다.

```rust
let candidate = loader.prepare(&json_bytes)?;
if candidate.id() != expected_id || candidate.entry("feed").is_none() {
    return Err(Error::Incompatible);
}
let snapshot = candidate.load(|hex| File::open(store.join(hex)))?;
```

`Prepared`는 로더를 독점해서 빌린다. `load`나 `load_bytes`가 후보를 소비하고 모든 객체를 검증해야 ID와 활성 스냅샷을 갱신한다. 검증을 중단하거나 읽기가 실패해도 직전 상태를 유지한다. [후보를 버린 뒤 재시도한 기록](evidence/d04-release-entry-2027-01-01/README.md)을 참조한다.

## 오류와 남은 경계

JSON 구조·버전 오류는 Format·Version, 호스트 불일치는 Incompatible, ID·참조·해결·도달 오류는 Identifier·Duplicate·Reference·Module·Unreachable이다. 한도와 ID 재사용 오류는 Limit·ReusedSnapshot이다. 읽기 실패는 Read와 원래 I/O 오류 종류로, 길이·해시 불일치는 Integrity로 보고한다.

[테스트와 실행 기록](evidence/x01-local-graph-2026-12-28/README.md)은 두 모바일 환경에서 같은 Rust 로더를 호출한다. JS와 CSS 내용의 모든 의존성을 본문에 실었다는 증명, V8 ESM 평가·캐시, 자원 디코딩, 서명과 배포 순서 검증, 디스크 영속화·재시작 복구는 이 검사에 포함하지 않는다. 서명되지 않은 로컬 입력을 원격 배포에 허용하지 않는다.
