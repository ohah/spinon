# C16.7·C15 · 긴 문서의 초기 색인 비용

2026-12-28 KST. [비교 계획](../../../../plan/initial-document-index.md) · [초기 문서 작성](../../../../crates/spinon-runtime/src/host/document/root_html.rs) · [기존 시간 검사](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/line_clamp.rs)

조사 기능을 켠 런타임 전체 실행에서 many_clamped_paragraphs_are_painted_in_time이 한 차례 실패했다. [표본 수집을 동반한 재현](clamp-prof-test)도 23.57초가 걸렸다. 이때 16초 동안 약 12ms 간격으로 얻은 호출 [표본 발췌](samples.txt)에서 1,130개 중 530개가 HTML 문서 준비 안에 있었다. 모든 지연을 이 경로에 귀속할 수 없다.

루트 HTML에서 256개 작업마다 새로 복사하던 세 개의 색인을 초기화하는 동안만 넘겨 쓴다. 오류가 발생하면 생성 중인 문서 전체가 폐기된다. 게시 뒤의 변경은 복사본과 취소 경로를 유지한다. 코어 문서 자체의 커밋은 같은 경계를 사용한다. [호스트 검사](host-index-check) 52개에서 양쪽 소유자의 300문단과 오류를 확인했다.

## 개별 실행

Apple M4 Max, macOS 26.5.1, rustc 1.100.0, 잠근 의존성, test 프로필, cli-document-inspect와 cli-document-style. 다른 검증이 함께 실행됐다. cd7b803bc 기준으로 위 테스트 한 개만 실행한 뒤 같은 입력과 같은 20초 판정으로 변경본과 교대로 비교했다. 명령은 저장소 루트 기준이다.

```sh
cargo test --locked -p spinon-runtime --lib --features cli-document-inspect,cli-document-style many_clamped_paragraphs_are_painted_in_time -- --test-threads=1
```

| 대상 | 테스트가 보고한 초 | 자식 프로세스 CPU 초 |
|---|---|---|
| 변경 전 | [15.86](comparison0-previous.txt), [16.70](comparison3-previous.txt), [14.50](comparison4-previous.txt) | 6.345, 6.267, 6.202 |
| 변경 후 | [15.24](comparison1-changed.txt), [14.12](comparison2-changed.txt), [11.65](comparison5-changed.txt) | 5.804, 5.654, 5.653 |

[실행 순서와 시간](comparison.jsonl)의 wall은 실행 파일 시작부터 종료까지이며 cpu는 getrusage 자식 프로세스의 사용자·시스템 시간 합계 차이다. 각 세 번의 표본에서 CPU 시간 중앙값은 6.267초에서 5.654초로 줄었다. 단독 실행의 통과로 전체 실행의 시간 실패나 부하에 따른 변동이 해소됐다고 보지 않는다. 모바일 기기 성능을 측정하지 않았다.
