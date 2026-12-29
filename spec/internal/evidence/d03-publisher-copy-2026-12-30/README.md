# D03 · 실행 전 발행기 복사

2026-12-30 KST · 내부 0.1.0-draft · [사전 기준](../../../../plan/d03-publisher-copy.md) · [시험](../../../../packages/cli/test/ota-publisher-copy.test.mjs) · [동작](../../0110-local-publisher.md#실행-전-복사)

## 관찰한 오류와 재현 범위

macOS 26.5.1 ARM64, Node 24.20.0, Cargo 1.100.0에서 개발용 OTA 발행 CLI를 확인했다. 기존 [결과 판정](../d03-publisher-reports-2026-12-30/README.md)은 실행 중인 명령의 사본을 보호한다. 사본을 만드는 순간은 별도로 관찰했다.

1. 병렬 회귀 검사의 두 실행에서 [서로 다른 세 입력](observations.json)이 같은 Prepare로 실패했다. 해당 분류는 임시 폴더 생성과 파일 복사를 함께 포함했다. 실제 OS 오류는 이 실행에서 수집되지 않았다.
2. 같은 구현으로 ota-metadata와 publisher 두 파일의 시험 60개를 실행했다. 별도 프로세스에서 임시 경로 생성과 복사의 성공 여부를 기록했으며 각각 245번 모두 성공했다.
3. 같은 구현의 CLI를 포함한 241개 시험을 병렬로 실행하는 동안 별도 프로세스로 49초간 Cargo 출력 경로를 확인했다. [변경 시점 기록](watch.log)은 시각(ns), 파일 번호, 길이와 상태 변경 시각(ns)이다. 조회 후 0.45ms 대기를 요청했고, 같은 값이 이어지면 첫 줄만 기록했다. 67,001회 중 76회에 파일이 없었다. 이 실행은 241개 시험을 통과했다. 경로 부재가 첫 단계의 실패를 일으켰는지와 일반적인 실패율은 판정할 수 없다.

## 시점을 고정한 검사

[변경 전과 후](observations.json)는 실제 CLI를 별도 프로세스에서 실행해 임시 Cargo와 실행 가능한 시험 프로그램으로 확인한 출력이다. 입력 파일 이름 교체는 복사 호출에서만 적용했다. b는 빌드, d는 폴더 생성 요청, c는 복사 요청, m은 원본 이동 후 OS가 반환한 ENOENT, x는 도구 실행이다. 예를 들어 첫 복사 때만 원본을 옮기면 이전에는 bdcm으로 종료 코드 4였다. 변경 후에는 bdcmcx로 0이다. 권한과 공간 부족 오류는 주입했고 목적지 충돌은 실제 파일을 만들었다.

- 첫 네 번에 파일이 없다가 나타나면 복사 다섯 번 뒤 한 번 실행한다. 계속 없으면 실행하지 않는다.
- 폴더 생성 실패, 목적지 충돌, 권한과 공간 오류 뒤에는 새 복사나 실행이 없다.
- 복구한 실행 파일이 빈 응답을 남겨도 한 번만 실행하고 EmptyReport로 끝낸다. 아홉 경우 모두 임시 폴더의 정리와 비공개 경로 노출 여부를 확인한다.

저장소에서 `node --test packages/cli/test/ota-publisher-copy.test.mjs packages/cli/test/ota-publisher-report.test.mjs packages/cli/test/ota-download-report.test.mjs`로 18개를 재검사한다. 실제 저장소를 사용하는 두 파일은 `node --test packages/cli/test/ota-metadata.test.mjs packages/cli/test/publisher.test.mjs`로 실행한다. 운영 서버나 모바일 설치는 이 시험 범위에 포함하지 않는다.
