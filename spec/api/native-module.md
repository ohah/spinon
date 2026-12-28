# 문서 앱의 모듈 등록과 C++ 확장

## 기본 모듈과 확장 등록

2026-12-29 추가 · `0.1.0-draft` · 첫 공식 지원 버전 미정 · [비교 계획](../../plan/x08-module-bindings.md) · [구현](../../packages/cli/src/module-contract.mjs) · [실행 기록](../internal/evidence/x08-module-bindings-2026-12-29/README.md)

문서 앱의 spinon.json에서 사용하도록 설정한 기능을 한 번에 확인한다. 등록 표를 읽어도 OS에 권한을 요청하거나 작업 스레드를 시작하지 않는다. 호출에는 각 모듈의 기존 API를 쓴다.

```sh
node packages/cli/src/main.mjs create ./notes --renderer document
node packages/cli/src/main.mjs bindings --modules --project ./notes --out ./notes/generated
node packages/cli/src/main.mjs build --project ./notes --bindings ./notes/generated --platform web --out ./notes-web
```

설정하지 않은 앱은 빈 등록 표를 만든다. [여러 기능이 있는 예제](../../packages/cli/scripts/modules/spinon.json)처럼 설정을 추가하면 새 폴더에 다시 생성한다. JavaScript에서 기존 설정을 읽는 예제다.

```js
import {apiVersion, getModule, modules} from './generated/modules.mjs';

export async function readTab(user) {
  if (!modules.storage) return null;
  const storage = getModule('storage', apiVersion);
  if (!storage.methods.includes('get')) return null;
  return await globalThis.spinonStorage.get(user, 'tab');
}
```

- modules.d.mts의 ModuleKind는 등록 키의 합집합 타입이다. modules.mjs와 대응하는 타입 선언은 읽기 전용 modules, apiVersion 문자열, registrationId 문자열, 동기 함수 getModule(kind, api)를 제공한다. 각 항목의 api는 `0.1.0`이다. 버전이 다르면 code가 VERSION인 Error, 키가 미등록이거나 문자열이 아니면 UNAVAILABLE인 Error를 던진다. 성공하면 해당 modules 항목과 같은 객체가 돌아온다.
- methods는 연결한 JS 함수 또는 속성 이름 목록이다. invocation은 호출 방식, permission은 권한이나 사용자 선택 요건, failure와 cancel은 실패와 취소 방법이다. thread는 주요 작업 위치이며 JS 결과 처리는 세션의 JS 스레드에서 일어난다. lifetime은 세션 또는 화면 기준이다. web·android·ios는 각각 사용할 구현 또는 대체 경로다. 같은 이름의 사용자 모듈은 항상 extension 항목에서 name과 id로 구별한다. 구현에 접근할 수 있는지, 권한을 받았는지와 등록 여부는 별개다.
- [생성기](../../packages/cli/src/native-module.mjs)는 확장 설정이 있으면 아래의 native.mjs와 native.d.mts도 함께 만든다. 기존 bindings 명령은 --modules 없이 두 파일만 만든다. 기존 프로젝트는 그대로 사용할 수 있다.

| 등록 키와 설정 | 실행과 오류 | 수명과 플랫폼 차이 |
| --- | --- | --- |
| [storage](settings.md) · storageId | 세션별 비동기 읽기·쓰기, 예외, 개별 취소 없음 | 모바일 저장 작업 스레드, 웹 IndexedDB. 값은 세션 뒤에도 남을 수 있다. |
| [network](network.md) · networkOrigin | fetch와 AbortSignal, 실패 시 예외 | 모바일 전송 작업과 웹 브라우저 fetch. 모바일은 지정한 출처 하나를 허용한다. |
| [state](platform.md) · platformEvents | 동기 읽기와 구독, 호스트 오류 | JS에서 구독을 해제한다. 웹은 문서 표시 여부를 읽는다. |
| [selection·camera](platform.md#선택-촉각과-카메라-권한) · platformActions | 사용자 버튼과 상태 콜백, 웹은 unavailable | 모바일 화면의 UI 스레드에서 요청한다. 구독 해제 후에도 OS 요청이 진행될 수 있다. |
| [file](platform.md#사용자가-선택한-파일) · platformActions.file | 파일 선택 결과와 취소 상태 | 웹 파일 입력과 모바일 선택창. 구독은 화면에서 해제한다. |
| [incoming](router.md#앱-링크-받기) · linkScheme | 라우터 수신과 소유권 오류 | 웹 주소와 OS 수신을 라우터가 처리한다. close로 해제한다. |
| [external](router.md#외부-링크) · externalLinks | 링크 선택과 확인 취소, 실패 시 이동하지 않음 | 브라우저 링크 또는 모바일 OS에 넘긴다. |
| [extension](#등록과-사용) · nativeModule | 생성한 call과 AbortSignal, 오류 코드 | 세션의 C++ 작업 스레드, 웹은 UNAVAILABLE. 추가 권한은 받을 수 없다. |

### 빌드와 변경

- build의 선택 인자 --bindings는 [현재 설정](../../packages/cli/src/common.mjs)으로 계산한 파일 이름, 개수와 전체 바이트를 지정한 폴더와 비교한다. 기존 출력 폴더에 생성하려는 경우와 잘못된 설정은 PROJECT로 거부한다. 검사할 폴더나 파일이 없거나 심볼릭 링크인 경우, 추가 파일이 있거나 바이트가 다른 경우에도 같은 오류를 반환한다. 바인딩에 포함한 기능의 API·메서드·권한 설명·출처·저장소 구분·구현이 바뀌면 다시 생성한다. CLI 출력에는 api, registrationId, modules 키 목록과 생성한 files를 담는다.
- registrationId는 버전과 등록 설정의 SHA-256 지문이다. 메서드 이름이나 C++ 파일을 변경하면 확장 id도 바뀐다. 헤더, 도구, 실제 앱에서 어떤 폴더를 가져왔는지까지 검사하지 않는다. --bindings는 직접 지정한 폴더만 읽는다. 설치한 바이너리, 신뢰할 수 있는 출처나 OTA의 호환성을 보장하지 않는다.
- [호출 예제](../../packages/cli/scripts/modules/App.jsx)는 React의 Vite와 Rspack 프로덕션 앱에서 비교한다. Vue와 Svelte의 조합, 실기기, 공개 배포 계약과 Swift·Kotlin 등록은 판정하지 않았다.

## C++ 확장 모듈

2026-12-28 · 0.1.0-draft · [설계와 판정 기준](../../plan/j15-native-module.md) · [예제 프로젝트](../../packages/cli/examples/native/App.jsx) · [세 플랫폼 결과](../internal/evidence/j15-native-2026-12-28/README.md)

비공개 CLI 문서 앱에서 신뢰하는 C++ 구현 한 개를 빌드에 연결한다. 네이티브 코드는 앱과 같은 프로세스와 권한으로 실행된다. 선언은 격리 수단이 아니다. 다른 사람이 제공한 프로젝트를 빌드하기 전에 두 구현과 포함 파일을 확인한다. 앱의 JS는 생성한 바인딩만 사용하며 V8 객체나 네이티브 포인터를 직접 전달하지 않는다.

## 등록과 사용

[spinon.json](../../packages/cli/examples/native/spinon.json)에 다음 항목을 넣는다.

```json
{
  "schemaVersion": 1,
  "renderer": "document",
  "entry": "App.jsx",
  "nativeModule": {
    "name": "notes",
    "api": "0.1.0",
    "methods": ["format"],
    "android": "notes.cpp",
    "ios": "notes.cpp",
    "permissions": []
  }
}
```

둘 중 한 플랫폼만 빌드해도 두 소스 파일이 모두 필요하다. 같은 구현을 가리켜도 된다. 프로젝트 루트 바로 아래의 일반 파일로 한정한다. 파일명은 영문자로 시작하고 다음에 영문자·숫자·밑줄·하이픈을 쓸 수 있다. 확장자 .cpp 앞까지 최대 64자다. 파일당 UTF-8 1~262144바이트이며 NUL을 허용하지 않는다. 모듈과 메서드 이름은 영문 소문자로 시작하는 영숫자 1~48자다. 메서드는 중복 없이 1~32개다. 추가 권한은 요청할 수 없다.

```cpp
#include "spinon_module.h"
spinon_module::Result spinon_module::run(std::string_view method, std::string_view input,
                                         const std::atomic_bool &cancelled) {
  if (method != "format" || cancelled.load()) return {false, {}};
  return {true, "메모 " + std::string(input)};
}
```

```sh
node packages/cli/src/main.mjs bindings --project ./notes --out ./notes/generated
node packages/cli/src/main.mjs build --project ./notes --platform android --out ./out-android
```

생성한 native.mjs와 native.d.mts를 프로젝트 소스에서 함께 사용한다. [생성기](../../packages/cli/src/native-module.mjs)가 작성한 Method 타입은 등록한 메서드 이름의 합집합이다. [예제의 실제 구현](../../packages/cli/examples/native/notes.cpp)은 플랫폼 이름을 붙이고 추가 오류 시험 메서드를 포함한다.

```js
import {call} from './generated/native.mjs';

export async function format(value, signal) {
  try {
    return await call('format', value, {signal});
  } catch (error) {
    if (error.code === 'UNAVAILABLE') return '메모 ' + value;
    throw error;
  }
}
```

## 호출과 종료

- [call](../../packages/platform/src/native.mjs)은 Promise로 문자열을 돌려준다. 인수와 결과는 각각 UTF-8 기준 65536바이트 이하다. 문자열 안에 NUL을 포함할 수 있다. UI 스레드 동기 호출, 객체와 파일 핸들 전달은 지원하지 않는다.
- [등록한 구현](../../packages/platform/include/spinon_module.h)은 한 세션의 첫 호출에서 시작한 [작업 스레드](../../native/v8/src/spinon_module_worker.h)에서 순서대로 실행된다. 완료 후 아직 가져가지 않은 결과까지 최대 16건이다. 호출 중에만 인수와 취소 플래그를 빌린다. UI 객체와 JS 엔진에 접근하지 않는다.
- JS는 해당 세션의 타이머로 2밀리초부터 최대 64밀리초 간격으로 결과를 확인한다. 비활성 상태에서 네이티브 코드는 계속 진행할 수 있다. JS는 복귀 후 결과를 받는다. 취소하면 대기열에서 제거하고 진행 중인 요청은 결과를 버린다. 이미 발생한 외부 효과는 되돌리지 않는다. 세션 종료 시 대기 건을 폐기하고 실행 중인 작업에 취소를 알린 뒤 종료를 기다린다. 구현이 취소를 무시하거나 영구 대기하면 종료도 지연된다.
- [V8 경계](../../native/v8/src/spinon_module_binding.inc)는 메서드와 모듈 식별자를 다시 검사한다. moduleId는 이름, API 버전, 메서드 목록과 두 C++ 소스의 텍스트에 묶인다. 별도로 포함한 헤더나 도구 버전까지 검증하는 앱 서명이 아니다. 구현을 변경할 때 바인딩과 네이티브 앱을 모두 다시 만든다. 기존 출력 폴더를 덮어쓰지 않는다.
- 선언이 잘못되면 PROJECT, C++ 컴파일 실패는 BUILD다. 기본 사전 빌드 미리보기는 PROJECT, --ota-preview 결합은 USAGE로 거절한다. 모듈 추가·변경은 새 바이너리가 필요하다. 기존 배포 그래프의 호환성을 이 식별자만으로 판정하지 않는다.

|오류 코드|조건|
|---|---|
|UNAVAILABLE|웹 또는 등록한 호스트가 없는 앱|
|VERSION|생성한 바인딩과 모바일 바이너리의 식별자가 다름|
|METHOD|등록하지 않은 메서드|
|INPUT|문자열이 아니거나 짝이 맞지 않는 서로게이트, 부적합한 signal|
|LIMIT|입력 또는 결과의 크기 초과|
|BUSY|대기 한도, 작업 스레드 시작 또는 최초 결과 타이머 등록 실패|
|CANCELLED|시작 전이나 대기 중 AbortSignal 취소|
|NATIVE|구현이 실패를 반환하거나 예외를 던짐, UTF-8 오류, 알 수 없는 결과|

공개 배포 계약, Swift·Kotlin 모듈, 별도 권한 부여, 실기기 품질과 대용량 바이너리 전달은 확인 범위 밖이다.
