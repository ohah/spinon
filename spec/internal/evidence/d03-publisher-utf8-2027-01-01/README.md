# D03 · 발행기와 수신 검증기의 UTF-8 응답

2027-01-01 KST · 0.1.0-draft · [판정 기준](../../../../plan/d03-publisher-utf8.md) · [계약](../../0110-local-publisher.md#응답의-utf-8-원문) · [입력](../../../../packages/cli/test/ota-download-utf8.test.mjs)

## 변경 전후

[실행 기록](comparison.txt)은 명령, 사례, 종료 코드, 사유, 지정한 폴더의 존재 여부 순서다. Node 24.20.0으로 개발 CLI를 실행했다. Cargo와 발행기만 임시 대역을 썼다. pull-url은 실제 로컬 HTTP 서버에서 한 바이트를 받고 검증기가 수신 임시 폴더에 graph를 만들었다. pack-local 대역은 응답만 돌려주므로 출력 파일을 만들지 않는다.

- 변경 전 ff와 cargo가 두 명령 모두 성공했다. ff는 스냅샷 이름 속 0xff가 정상 문자 U+FFFD로 바뀌는 경우다. cargo는 잘못된 경로가 마침 존재하는 다른 실행 파일 이름으로 바뀌는 경우다. 수신 결과 폴더도 공개됐다.
- 변경 뒤 ff, incomplete, surrogate는 잘못된 바이트, bom과 nbsp는 JSON 바깥에 허용하지 않는 문자를 넣어 InvalidJson을 확인했다. blank는 스페이스와 개행, 탭만으로 EmptyReport가 나왔다. cargo는 BuildReport이며 이때 발행기와 HTTP 요청 모두 시작하지 않았다. 정상적인 이름에 대체 문자가 들어 있는 valid와 retry는 그대로 성공했다.
- 빌드와 실행 횟수, 수신 요청 수, 결과 폴더, 임시 사본과 진단에 원문이 노출되는지 검사했다. 실패한 수신은 폴더를 공개하지 않았다. 대역이 정상 멀티바이트 문자를 나누어 기록해도 응답 전체를 올바르게 복원했다. OS가 나누어 읽은 횟수는 판정하지 않았다.
- [회귀 결과](checks.txt)에는 실제 Rust 도구를 쓰는 그래프 발행·거부·묶음 생성·수신과 복구 검사도 포함했다. [출력 크기 검사](../../../../packages/cli/test/ota-download-report.test.mjs)에서는 동기 실행의 문자·바이트 출력과 수신 검증기 모두 8 MiB 경계를 확인했다. 이 수치는 도구 응답에 적용된다. OTA 묶음 상한과 앱의 설치 한도는 그대로다.
- 실제 서비스 데이터, 배포, 앱 및 기기 설치는 포함하지 않는다. 응답이 손상된 로컬 명령은 저장소 상태를 다시 확인해야 한다.

green의 12건 중 원문 비교 네 건은 수신 시험에도 포함된다. ci에서는 JavaScript 83건, 브라우저 종료 143건, OTA 수신 26건이 통과했다. 나머지 457건 중 HFS+에 만든 한글 경로의 철자 차이로 Vite 지연 스타일 시험 한 건이 입력 모듈을 찾지 못했다. [파일시스템별 경로 처리](../x07-volume-paths-2026-12-29/README.md)를 참고해 경로를 대조한 뒤 임시 폴더를 APFS에 두고 같은 묶음을 다시 실행해 rest 457건이 통과했다. 이 재실행으로 HFS+에서의 차이가 해소된 것은 아니다. 동기 바이트 출력 상한 확인을 추가한 뒤 limits 26건을 다시 실행했다.

## 재현

Node 24.20.0, Bun 1.4.2, Rust 1.100.0과 고정 의존성으로 저장소 루트에서 실행한다. [CI](../../../../tools/ci/regression.sh)에서 시간 제한이 있는 수신 검사는 다른 빌드와 구분해 실행한다.

```sh
cargo test --locked -p spinon-graph -p spinon-ota --features spinon-ota/local-publisher
cargo build --locked -p spinon-ota --features local-publisher --bin spinon-publish
node --test --test-concurrency=1 packages/cli/test/ota-download-*.test.mjs
node --test packages/cli/test/ota-publisher-report.test.mjs packages/cli/test/ota-json.test.mjs
node --test packages/cli/test/publisher.test.mjs
```
