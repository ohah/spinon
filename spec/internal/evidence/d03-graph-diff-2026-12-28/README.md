# D03 · 순방향과 역방향 변경 대조

2026-12-28 KST에 [사전 기준](../../../../plan/d03-graph-diff.md)에 따라 Node 24.20.0의 [순방향 계산](../../../../crates/spinon-graph/tests/fixtures/changes.mjs)과 Rust 1.100.0의 [역방향 구현](../../../../crates/spinon-graph/src/changes.rs)을 대조했다. [입력과 예상값](../../../../crates/spinon-graph/tests/fixtures/changes.json)은 피드와 계정 기능의 JS·CSS·폰트·이미지 바이트 및 참조를 하나씩 바꾼다. 실제 배포 빌드의 논리 ID 안정성을 입증한 결과는 아니다.

```sh
node crates/spinon-graph/tests/fixtures/build.mjs
node crates/spinon-graph/tests/fixtures/changes.mjs
git diff --exit-code -- crates/spinon-graph/tests/fixtures
cargo test --locked -p spinon-graph
```

[이전 실행](../x01-local-graph-2026-12-28/README.md)의 두 모바일 타깃과 16KB Android 링크 설정으로 `--test local --test changes`를 빌드했다. [Android API 37 에뮬레이터](android.txt)와 [iOS 26.2 시뮬레이터](ios.txt)에서 각각 기존 5건과 변경 계산 2건이 통과했다. 전체 서식과 workspace Clippy도 통과했다.

20가지 변경에서 기능 집합과 목표에만 있는 객체 ID가 일치했다. 기준과 목표를 뒤집어 삭제 방향도 확인했다. 공유 JS 변경은 두 기능, 피드 CSS·폰트·이미지 변경은 피드에만 영향을 줬다. 전송 후보가 없는 참조 순서 변경도 영향에 포함했다. 비교 불가·첫 발행·호스트 불일치·ID 충돌은 앱 전체와 모든 목표 객체로 확대했다. 서명·채널·배포 서버나 기기 다운로드는 실행하지 않았다.
