# 0104 · 그래프 변경 영향 계산

**계약 버전** `0.1.0-draft` · D03 내부 계산

[로컬 검증](0103-local-graph.md)을 통과한 두 스냅샷에서 [R15의 영향 기능과 새 객체](0013-r15-ota-chunk-compatibility.md#기능별-변경과-부분-전송)를 계산한다.

```rust
let first = next.changes_since(None, Continuity::Unknown);
let changes = next.changes_since(previous.active(), Continuity::SameChannelAndLogicalIds);
```

- 호출자는 같은 배포 채널과 빌드 간 논리 ID 대응을 확인한 뒤에만 SameChannelAndLogicalIds를 사용한다. 기준이 없거나 대조 근거가 없으면 Unknown으로 호출한다. 앱 ID·플랫폼·ABI·런타임이 다르거나 같은 snapshotId에 다른 원본 본문을 썼을 때도 Scope::App, 빈 기능 목록, 모든 목표 객체로 확대한다. 이 값이 호환성·배포 승인을 뜻하지 않는다.
- 비교 가능하면 Scope::Features로 표시하고 이전·목표 각각에서 변경된 노드를 찾는다. 기능 ID·청크 ID·자원 ID는 종류별로 구분한다. 인벤토리 배열은 ID로 대응시킨다. 진단용 mediaType은 제외하고 각 청크의 의존성과 자원 참조는 순서·종류·지정자·대상을 비교한다. 각 그래프에서 역방향으로 모든 상위 노드를 한 번씩 방문해 순환과 공유를 처리하고 추가·삭제된 기능까지 합친다.
- 결과의 affected_feature_ids와 new_object_ids는 정렬된 중복 없는 집합이다. 새 객체는 기준에 없는 목표 해시만 포함한다. 서버가 이미 가진 파일의 재전송 여부, 대상 집단 결정과 실제 publish는 별개다. 두 로더가 검증을 마친 뒤의 계산이므로 별도 파일 읽기나 I/O 오류가 없다.

[대조 근거](evidence/d03-graph-diff-2026-12-28/README.md)는 로컬과 모바일 Rust 구현에 한정한다. D03의 실제 채널·발행 도구 연결은 남아 있다.
