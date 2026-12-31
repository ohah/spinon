# OTA 다운로드에서 검증을 먼저 마쳤을 때의 종료와 안내

2027-01-01 · D03 · `0.1.0-draft` · [사전 기준](../../../../plan/d03-download-entry.md) · [CLI](../../../api/cli.md#ota-변경-파일-전송) · [수신 순서](../../0118-ota-stream.md)

## 관찰

macOS 26.5.1 arm64, Rust 1.100.0, Node 24.20.0, 기준 커밋 `8095e8289e5d16a9ed7a3d4e1a6e8e545a9dd53c`에서 확인했다. 기존 CLI도 Rspack iOS 대상 네 건의 검증 실패를 구분해 연결을 닫았다. 하지만 사람이 보는 문구는 모두 “저장 경로, 대상 설정, 서명과 그래프 파일을 확인하세요.”였다. [안내 회귀 검사](../../../../packages/cli/test/ota-publisher-report.test.mjs)는 변경 전 한 건 실패했고 변경 후 여섯 건 모두 통과했다. [발행과 수신에 공통으로 쓰는 판정](../../../../packages/cli/src/publisher.mjs)에서 기계 판독용 사유와 종료 코드를 그대로 두고 확인할 대상을 구분했다.

| 사유 | 확인할 항목 |
| --- | --- |
| Incompatible | 릴리스 형식, 채널, 키 ID와 데이터 버전, 스냅샷, 앱 진입점 |
| Graph(Incompatible) | 앱 ID, 플랫폼, 아키텍처와 런타임 ID |
| Signature | 서명된 릴리스 원본과 설정한 공개 키 |
| Integrity | 기준 또는 후보 매니페스트의 지문 |
| Graph(Integrity) | 객체의 길이와 지문 |

[루프백 서버와 명령](../../../../packages/cli/test/publisher.test.mjs)은 실제 `spinon-publish`를 실행한다. Vite·Rspack과 Android·iOS 대상 네 조합마다 아래 네 응답을 열어 둔다. 응답에 들어갈 객체는 전송하지 않는다. 수신 기한은 5초로 설정한다.

| 경로 | 서버가 보낸 범위 | HTTP 방식 | 사유 |
| --- | --- | --- | --- |
| /id | 서명과 다른 스냅샷을 가진 매니페스트까지 | 전체 길이 선언 | Incompatible |
| /feature | 요청한 기능이 없는 매니페스트까지 | 분할 전송 | Incompatible |
| /signature | 서명 마지막 바이트를 바꾼 서명까지 | 전체 길이 선언 | Signature |
| /hash | 서명한 지문과 다른 매니페스트까지 | 분할 전송 | Integrity |

[검사 출력](http.txt)의 각 행은 번들러, 대상과 `transfer.rejected`의 항목이다. `bytes`는 서버에 쓰기를 요청한 본문 크기다. `closed`는 응답을 끝내기 전에 서버가 연결 종료를 관찰했는지 나타낸다. 16건 모두 연결이 닫혔으며 하나의 요청마다 PROJECT(3)과 예상 사유를 확인했다. 앞의 두 입력에서 [C 호스트 시험](../d04-release-entry-2027-01-01/README.md)의 읽기 위치도 대조했다. 로컬 경로나 요청 주소가 오류에 포함되지 않았고 출력 폴더와 임시 다운로드 폴더가 남지 않았다. 같은 경로로 정상 요청을 다시 실행한 뒤 매니페스트, 서명, 객체를 비교했다.

## 재현

```sh
node --test --test-reporter=spec packages/cli/test/ota-publisher-report.test.mjs
node --test --test-reporter=spec packages/cli/test/publisher.test.mjs
node --test --test-reporter=spec --test-concurrency=1 packages/cli/test/ota-*.test.mjs
```

발행 시험 10건은 [C 호스트 빌드](../d04-release-entry-2027-01-01/README.md#재현)에서 만든 실행 파일을 `SPINON_OTA_WIRE_TEST_BINARY`로 지정해 통과했다. 지정하지 않아도 HTTP와 오류 판정은 실행한다. OTA 시험 125건은 위의 안내 회귀 검사 여섯 건을 포함한다. 실제 기기의 네트워크, TLS와 프록시 선행 수신량, 외부 배포 서버는 이 대조에 포함하지 않는다.
