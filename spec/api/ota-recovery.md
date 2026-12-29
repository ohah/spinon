# OTA 시작 복구

**제안** `0.1.0-draft` · 첫 공개 지원 버전 미정 · 모바일 전용

2026-12-28에 오프라인 복구 순서를 정했다. 업데이트를 설치하기 전에 직전 정상 버전으로 돌아갈 수 있는 일회용 승인을 함께 받는다. 앱 실행에 실패하면 인터넷 연결을 기다리지 않고 직전 버전을 실행한다. 승인이 만료됐거나 직전 버전도 실패하면 앱에 내장된 버전을 실행한다.

[변경 객체 전송 명령](cli.md#ota-변경-파일-전송)과 [호스트의 동기 읽기](../internal/0118-ota-stream.md#호스트-입력)를 사용해 전체 그래프를 복원할 수 있다.

[GPU 문서 앱의 개발 모드](cli.md#서명한-문서-앱-시작)는 첫 장면의 GPU 제출과 앱의 준비 문단을 확인한다. 운영 앱의 최종 표시 확인과 보고 업로드는 별도다. [오류별 시작과 복구](../internal/0133-ota-gpu.md)에 적용 조건을 기록했다.

## 앱이 확인할 사항

- 앱 호스트는 첫 프레임이 실제로 표시됐을 때와 필수 기능이 준비됐을 때 각각 신호를 보낸다. 양쪽을 모두 확인할 때까지 시험 상태다. 원격 서버에 연결해야만 성공하는 조건을 넣으면 오프라인 시작도 실패할 수 있다.
- 앱은 새 버전이 쓴 데이터를 직전 버전과 내장 버전에서도 읽을 수 있게 유지한다. 저장 형식이 서로 호환되지 않으면 데이터 호환 ID를 변경하고 별도의 앱 배포와 마이그레이션을 준비한다. 이 ID는 앱의 선언이며 DB를 검사하거나 데이터를 되돌리는 기능은 없다.
- 초기 JS 평가 오류, 시작 제한 시간 초과, 호스트가 통지한 필수 기능 오류, 정상 확인 전 프로세스 종료가 복구 사유다. 실행 중 종료된 경우에는 다음 시작에서 복구한다. 실패한 버전은 같은 저장소에서 다시 실행하지 않는다. 정상 확인 후의 일반 오류는 이 시작 판정에 포함하지 않는다.
- 연결이 돌아오면 앱이 [보고 전송 콜백](../internal/0107-offline-recovery.md)을 호출한다. 서버가 확인하기 전까지 앱의 영속 저장소에 남는다. 복구 동작 자체는 네트워크나 JS 앱의 보고 성공에 의존하지 않는다.

## 설치 용량과 파일 정리

설치할 공간이 부족하면 폴더와 전송 설치가 모두 -9를 반환한다. [호스트의 설치 한도와 정리 방법](../internal/0119-ota-storage.md)은 현재 핸들에 적용된다. 설치를 다시 시도하기 전에 여유 공간을 확인한다. 삭제는 호스트가 명시적으로 요청할 때만 실행한다.

## 개발용 서명 예제

저장소 루트에서 Node 24로 [graph 명령](cli.md#로컬-모듈-그래프)의 같은 대상 출력 두 개를 준비한다. 예제 디렉터리는 각각 내장 버전과 첫 업데이트다. 이 예제의 개인 키는 프로세스 안에서만 만들며, 공개 키는 별도의 테스트 호스트 설정에 저장한다. 신뢰 설정은 빌드 후보와 분리한다.

```sh
node --input-type=module <<'JS'
import { generateKeyPairSync } from 'node:crypto'
import { writeFileSync } from 'node:fs'
import { signLocalUpdate } from './packages/cli/src/ota-release.mjs'
const {privateKey, publicKey} = generateKeyPairSync('ed25519')
await signLocalUpdate({
  directory: './candidate', base: './builtin', privateKey,
  keyId: 'dev', channel: 'stable', dataVersion: 'db-1',
  sequence: 1, rollbackExpiresAt: Math.floor(Date.now()/1000) + 3600
})
// 아래 네 문자열은 graph 명령으로 만든 신뢰하는 대상과 맞춘다.
writeFileSync('./target.json', JSON.stringify({
  applicationId: 'net.example.app', platform: 'android', architecture: 'arm64-v8a', runtimeId: 'runtime:test',
  feature: 'main', keyId: 'dev', channel: 'stable', dataVersion: 'db-1',
  publicKey: [...Buffer.from(publicKey.export({format:'jwk'}).x, 'base64url')]
}), {flag:'wx'})
JS
```

[signLocalUpdate](../../packages/cli/src/ota-release.mjs)는 신뢰하는 두 로컬 빌드 디렉터리와 Ed25519 개인 KeyObject, 키 ID·채널·데이터 호환 ID 문자열, 양의 안전한 정수 순번과 만료 시각을 받는다. 모든 인자를 명시한다. 성공 시 본문 객체로 이행하는 Promise를 반환하고 후보에 release.json과 release.sig를 쓴다. 기존 파일은 덮어쓰지 않는다. 입력 오류는 TypeError로 거절한다. 파일 오류는 아래의 [저장 실패와 재시도](#저장-실패와-재시도)를 따른다. 개별 취소 API는 없다. 발행자는 매번 새로운 snapshotId를 쓰고 복구 순번까지 예약해야 한다.

[서명 전에 크기를 확인](../internal/0107-offline-recovery.md#서명-직전의-원문-검사)한다. 기준과 후보의 manifest.json은 각각 4 MiB 이하의 일반 파일이어야 한다. 마지막 경로가 링크인 파일, 손상된 UTF-8과 BOM이 붙은 JSON은 거부한다. release.json은 따옴표와 역슬래시를 이스케이프한 뒤 32 KiB까지 허용한다. 예를 들어 32,769바이트가 되면 TypeError로 거부하고 출력 두 개를 모두 건드리지 않는다. 키 ID·채널·데이터 호환 ID·스냅샷 ID 길이를 확인한다. 앱의 전송 한도는 별도로 [묶음 크기 검사](cli.md#ota-변경-파일-전송)에 지정한다.

| 서명 대상 | 의미 |
| --- | --- |
| releaseSchemaVersion | 개발 도구 정수 1. 그래프 버전과 독립적으로 관리한다. |
| keyId, channel, dataVersion | 바이너리가 제공한 값과 각각 정확히 일치해야 한다. |
| snapshotId, graphSha256 | 새 그래프 ID와 manifest.json 원본 바이트의 SHA-256 소문자 64자리. 앱·대상·runtimeId와 모든 객체 참조가 이 그래프에 있다. |
| baseSha256 | 직전 정상 그래프 원본의 같은 방식 해시. 최초에는 내장 버전의 해시를 쓴다. |
| sequence, rollbackSequence | 새 실행 순번과 그보다 1 큰 복구 전용 순번. 복구 후 다음 업데이트는 소비한 순번보다 커야 한다. |
| rollbackExpiresAt | Unix 초. 설치 시점과 직전 버전 복구 시점에 각각 만료 전이어야 한다. |

서명 입력은 ASCII `spinon-ota-release-v1`과 NUL 한 바이트, release.json의 UTF-8 원본을 붙인 바이트열이다. release.sig는 64바이트 Ed25519 서명이다. 신뢰하는 공개 키는 호스트가 직접 제공한다. 개발 서명 도구는 앱·대상·런타임 일치 여부를 확인하고, 설치기는 서명과 그래프 전체 및 각 파일을 다시 확인한다.

[로컬 발행과 수신](cli.md#로컬-ota-발행과-수신)은 이 예제의 서명과 target.json을 사용한다. 예제의 키는 일회용이다. 같은 채널에 계속 발행하려면 개발자가 관리하는 동일한 키가 필요하다.

## 저장 실패와 재시도

- 서명기는 두 이름을 모두 새로 만들 수 있을 때만 본문과 서명을 쓴다. 기존 파일·디렉터리·링크가 있으면 EEXIST로 거부하고 기존 항목을 보존한다. 쓰기 중에는 빈 파일이나 일부만 기록된 파일이 보일 수 있다. 위 예제처럼 await가 성공한 뒤에만 발행한다.
- 파일 쓰기·동기화·닫기에 실패하면 이번 호출이 만든 파일 중 같은 이름과 식별자가 유지되는 항목을 지운다. 출력 경로가 다른 파일을 가리키거나 길이가 달라진 경우에는 ESTALE로 거부한다. 사라진 경로 등 파일 작업 자체의 오류는 Node의 오류 코드를 유지한다. 실패한 서명 작업만으로 발행 순번이 소비되지는 않는다.
- 예를 들어 release.sig에 기존 파일이 있다면 그 파일의 출처를 확인하고 다른 빈 출력 경로를 사용하거나 충돌을 해결한 뒤 같은 후보와 순번으로 다시 서명한다. 공간 부족이면 여유 공간을 확보하고 재시도한다. 서명되지 않은 기존 파일을 임의로 지우지 않는다.
- 실패가 여러 개면 AggregateError의 cause가 최초 오류이고 errors에 후속 오류도 있다. 삭제나 파일 식별에 실패하거나 서명 프로세스가 강제 종료되면 파일이 남을 수 있다. 이 폴더를 그대로 발행하지 않는다. 같은 경로를 외부에서 바꾸지 않도록 관리해야 한다.

## 범위와 이력

Android ARM64 에뮬레이터와 iOS ARM64 시뮬레이터에서 React 19.2.8, Vite 8.3.1과 Rspack 2.2.7을 확인했다. [모바일 검증](../internal/evidence/d04-offline-recovery-2026-12-28/README.md)의 화면·핵심 준비 신호는 시험 호스트가 전달했다. OS 화면·접근성, 실기기, 웹, 자동 설치 서비스와 실제 배포 키는 검증 범위 밖이다. 이 개발 경로는 CLI의 기존 build·dev에 자동으로 적용되지 않는다. 이전 공개 버전과 마이그레이션 대상은 없다.

2026-12-28부터 별도 [서명 앱](cli.md#서명한-문서-앱-시작)에서 OS 입력·접근성 트리·화면 캡처를 함께 검사한다. 매 시작에 준비 신호를 확인할 수 있는 프로젝트만 이 옵션을 선택한다. 일반 앱의 시작 조건을 바꾸지 않는다. [파일 한도](../internal/0133-ota-gpu.md#앱별-파일-한도)를 넘긴 파일은 설치 전에 거부한다. 이 거부만으로 기존 실패 보고나 승인 순번이 바뀌지 않는다.

2026-12-30 · 개발용 서명기에서 [두 파일 저장과 실패 처리](../internal/0107-offline-recovery.md#복구-승인의-두-파일-저장)를 변경했다. macOS ARM64의 [서명과 로컬 발행 대조](../internal/evidence/d03-sign-output-2026-12-30/README.md)에서 복구 순번과 수신 파일을 확인했다. 기존 릴리스 본문과 서명 형식은 유지한다.
