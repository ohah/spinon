# R03·C15 · 문서 변경과 복구

2026-12-28 · [계획](../../../../plan/document-change-journal.md) · [작업과 복구](../../../../crates/spinon-core/src/document/candidate.rs) · [비교 검사](../../../../crates/spinon-core/src/document/candidate_tests.rs)

[코어 46개](core.txt)와 [호스트 문서 52개](host.txt)를 통과했다. 1148208f2의 전체 복사·연결 트리 순회와 작업 검증은 공유하고, 변경 및 표시 판정은 양쪽에서 따로 계산했다. 고정된 2,000묶음의 결과·오류·루트·노드·예약과 번호가 같았다. 소유자 위반, 자식 이동 뒤의 실패, 순환, 두 번호의 소진과 재시도, 1,024개 분리 노드의 상태 변경과 재연결, 패닉 시 스택 해제를 별도 검사했다. 프로세스가 강제 종료되면 메모리 상태를 복원하지 않는다.

## 긴 문단

Apple M4 Max, macOS 26.5.1, rustc 1.100.0, test 프로필, cli-document-inspect와 cli-document-style. [이전 비교](../c16-initial-index-2026-12-28/README.md) 때 시작한 8036a8820 내용의 런타임 전체 실행에서 [20.521초](before.txt)가 걸려 20초 제한을 넘겼다. 아래 표는 그 뒤 초기 색인 복사를 줄인 버전을 출발점으로 삼았다. 이전 실행과 다른 시간대이고 부하가 다르다.

```sh
cargo test --locked -p spinon-core
cargo test --locked -p spinon-runtime --lib --features cli-document-inspect,cli-document-style host::document
cargo test --locked -p spinon-runtime --lib --features cli-document-inspect,cli-document-style line_clamp:: -- --test-threads=1
```

같은 테스트 실행 파일에서 many_clamped_paragraphs_are_painted_in_time만 단독으로 지정하고 두 빌드를 번갈아 실행했다. 입력과 20초 제한은 유지했다. 각 열은 세 번의 중앙값이다.

| 실행 파일 | 프로세스 경과 초 | 자식 CPU 초 | 개별 결과 |
| --- | --- | --- | --- |
| checked · 초기 색인 개선 후 | 5.454 | 5.441 | [1](revised-perf0-checked.txt) [4](revised-perf3-checked.txt) [5](revised-perf4-checked.txt) |
| revised · 변경한 노드만 보관 | 4.057 | 4.040 | [2](revised-perf1-revised.txt) [3](revised-perf2-revised.txt) [6](revised-perf5-revised.txt) |

[원본 측정값](revised-perf.jsonl)의 wall은 시작부터 종료까지 monotonic 시계로 잰 값이다. cpu는 getrusage의 자식 사용자·시스템 시간 합계 차이다. 다른 로컬 작업이 병행됐다. 모바일 실기기 성능과 동시 부하에서의 20초 보장은 남아 있다.

수정본의 [줄 수 제한 검사 7개](clamp.txt)는 직렬 실행에서 모두 통과했다.
