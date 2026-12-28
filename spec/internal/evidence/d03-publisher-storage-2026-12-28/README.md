# D03 · 여러 채널이 공유하는 발행 파일 정리

2026-12-28 10:51 KST · [계획](../../../../plan/d03-publisher-storage.md) · [명령](../../../api/cli.md#로컬-발행-저장소-정리) · [계약](../../0110-local-publisher.md#미참조-파일-정리)

- [명령 출력](publisher.txt)은 Node 24.20.0에서 Vite 8.3.1과 Rspack 2.2.7 각각 Android·iOS용으로 만든 서명 그래프 네 가지다. 잘못된 대상 목록을 거부했다. 정상 조회와 명시적 삭제는 모두 발행 중단을 가정한 18바이트 객체 하나만 확인했다. 반복 조회는 0건이었다. 이력 파일과 수신 결과는 원문과 일치했다. [명령 검사](../../../../packages/cli/test/publisher.test.mjs)
- [Rust 결과 발췌](rust.txt)는 Rust 1.100.0에서 53건을 통과했다. [두 채널 시험](../../../../crates/spinon-ota/tests/recovery/publisher.rs)은 stable A→B→C와 beta A→D를 발행하고 원래 B·C·D 빌드를 지운 뒤에도 A에서 각 채널로 수신했다. 채널 누락·중복, 서명 키 변경, A·B·C·D 각각의 객체 손상, 초기화 표시 소실, 이력의 중복 키, 동시 잠금에서는 삭제가 거부됐다. 정상 회수는 그래프 하나와 객체 하나로 합계 28바이트였다.
- [모바일 회귀 발췌](mobile.txt)는 공통 저장소 변경 뒤 [기기 정리 절차](../d04-storage-2026-12-28/README.md)를 다시 실행한 결과다. Android 37.1 AVD와 iOS 26.2 Simulator의 폴더·전송 설치 여덟 조합에서 복구와 실패 보고를 확인했다. 발행 명령은 개발 호스트에서 실행했다. 실기기, 운영 서버의 업로드 보관과 다중 서버 경합은 미검증이다.

```sh
cargo test --locked -p spinon-ota -p spinon-graph -p spinon-ffi --features spinon-ota/local-publisher
node --test --test-reporter=spec packages/cli/test/publisher.test.mjs
```
