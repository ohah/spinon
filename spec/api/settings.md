# 비동기 앱 설정

**0.1.0-draft** · J09 · 내부 문서 앱 · 첫 공개 지원 버전 미정 · [구현과 수명](../internal/0127-settings.md) · [실행 근거](../internal/evidence/j09-settings-2026-12-28/README.md)

언어나 마지막으로 열었던 탭처럼 재구성할 수 있는 **일반 설정**에 사용한다. 앱 자체 암호화나 자격 증명 보관 기능은 없다. 비밀번호·토큰·개인 문서에는 사용하지 않는다. 사용자 구분은 앱이 관리하는 논리 구획이다. 같은 앱의 스크립트는 다른 구획의 값도 읽을 수 있다.

## 사용 예

기존 문서 앱의 spinon.json에 storageId를 추가한다. 1~64자의 영문 소문자, 숫자, 밑줄과 하이픈을 허용하며 첫 글자는 영문 소문자다. CLI는 조건이 맞지 않으면 PROJECT(3)로 거절한다. 생략하면 spinonStorage 전역을 설치하지 않는다. 네트워크 설정과 독립적이다.

```json
{"schemaVersion":1,"entry":"App.jsx","renderer":"document","storageId":"notes_1"}
```

```js
async function chooseTab(user, name) {
  const settings = globalThis.spinonStorage
  await settings.set(user, "tab", name)
  return await settings.get(user, "tab")
}

async function signOut(user) {
  await globalThis.spinonStorage.clear(user)
}
```

앱이 로그인과 로그아웃 수명을 정한다. 자동 삭제는 하지 않는다. 전체 사용자의 설정을 지우는 전역 명령은 제공하지 않는다. 동기 localStorage와 sessionStorage 전역도 모바일에 설치하지 않는다.

## 호출과 한도

| 호출 | 이행 값 |
| --- | --- |
| get(user, key) | 문자열. 저장된 값이 없으면 null |
| set(user, key, value) | 덮어쓰기까지 끝나면 null |
| remove(user, key) | 해당 키를 지우면 null. 없어도 성공 |
| clear(user) | 지정한 사용자의 모든 키를 지우면 null |

- 모두 Promise를 돌려준다. 하나의 세션에서 수락한 작업은 제출한 순서대로 처리한다. 실패한 호출은 뒤의 작업을 막지 않는다. 앱을 끝내기 전에 보존해야 할 쓰기의 이행을 기다린다. 완료되기 전에 강제 종료하면 직전 값 또는 새 값이 남을 수 있다.
- user와 key는 각각 1~256 UTF-8 바이트, value는 빈 문자열을 포함한 최대 65,536 UTF-8 바이트다. 올바른 유니코드 문자열만 받는다. 숫자나 잘못된 문자열, 빈 사용자·키에는 TypeError로 거절한다. 키를 경로로 해석하지 않는다.
- storageId마다 서로 다른 사용자·키 쌍 256개, 모든 행의 사용자·키·값 UTF-8 합계 1,048,576바이트를 허용한다. 덮어쓰기 전 원래 값은 합계에서 뺀다. 초과하면 QuotaExceededError다. 세션당 대기 32건과 32비트 작업 번호 범위를 초과하거나 모바일 파일 잠금이 충돌하면 InvalidStateError다.
- 손상한 내용은 DataError로 거절한다. 모바일 파일 입출력 실패는 UnknownError, 웹은 IndexedDB가 반환한 오류 이름을 전달한다. 앱은 복구나 초기화 여부를 명시적으로 처리한다. 저장소를 읽을 수 없을 때 빈 값으로 단정하지 않는다.

## 플랫폼과 변경 이력

| 환경 | 설정 수명과 제한 |
| --- | --- |
| 웹 | 같은 브라우저 프로필, HTTP 출처와 storageId에서 유지한다. 사이트 데이터 삭제나 브라우저 정리로 사라질 수 있다. 개발 서버 포트도 출처에 속한다. |
| Android ARM64 AVD | 앱 전용 files 디렉터리와 storageId로 구분한다. 같은 설치본에서 강제 종료 후 다시 읽었다. |
| iOS ARM64 시뮬레이터 | 앱 전용 Application Support와 storageId로 구분한다. 같은 설치본에서 프로세스 재시작 후 다시 읽었다. |

0.1.0-draft에 선택 기능을 추가했다. CLI가 새 패키지 ID로 빌드한 앱은 다른 설치본이다. 재설치, OS 백업 및 복원, 기기 이전과 실기기 절전에서 데이터 유지를 보장하지 않는다. OTA 스냅샷을 되돌려도 설정 데이터는 되돌리지 않는다. 기존 설정을 읽는 코드와 복구 버전의 호환성은 앱의 책임이다. [실제 대조](../internal/evidence/j09-settings-2026-12-28/README.md)는 Vue 3.5.48의 프로덕션 문서 앱, Vite 8.3.1과 Rspack 2.2.7에 한정한다.
