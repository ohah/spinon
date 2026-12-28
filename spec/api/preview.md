# 개발용 미리보기 앱

**0.1.0-draft** · X18 · 비공개 CLI · [개발 앱의 범위](../0005-developer-tools.md) · [검증 자료](../internal/evidence/x18-preview-2026-12-28/README.md)

같은 컴퓨터에서 신뢰하는 React 문서 앱을 바꿔 가며 확인할 때 사용한다. 개발 URL을 CLI에 전달한다. CLI가 로컬 서버에서 번들을 가져와 이미 빌드한 앱의 전용 디렉터리에 전달한다. 앱 자체에 네트워크 권한을 추가하지 않는다. 개발 앱은 실행한 세션마다 새로 설치한다. 종료하면 테스트 앱을 지운다. 설치 파일은 다시 쓸 수 있다.

## 사용 예

처음 한 번 프로젝트와 미리보기 호스트를 준비한다. 개발 도구가 갖춰진 저장소 루트에서 실행한다.

```sh
node packages/cli/src/main.mjs create notes --renderer document
node packages/cli/src/main.mjs preview-host --platform android --out host-android
node packages/cli/src/main.mjs preview-serve --platform android --project notes --bundler vite
```

서버가 출력한 URL을 복사한다. 별도 터미널에서 devices에 표시된 전용 에뮬레이터의 ID를 사용한다. 아래 주소와 ID는 예시다.

```sh
node packages/cli/src/main.mjs devices --platform android
node packages/cli/src/main.mjs preview --platform android --host host-android --device emulator-5554 --url http://127.0.0.1:34567/spinon/0123456789abcdef0123456789abcdef
```

- iOS는 세 명령의 platform을 ios로 맞추고 별도 호스트 디렉터리와 시뮬레이터 UDID를 사용한다. 다른 프로젝트나 Rspack으로 바꿀 때는 두 프로세스를 종료하고 preview-serve와 preview를 다시 실행한다. 호스트를 다시 빌드할 필요가 없다.
- App.jsx와 가져온 JS·TS·JSX·TSX, PNG, App.css 등을 저장하면 서버가 새 번들을 만든다. 앱은 새 문서와 JS를 함께 읽고 재시작한다. 저장하지 않은 입력과 컴포넌트 상태가 초기화된다. 문법 오류나 실행 오류는 앱의 안내로 확인한다. 파일을 수정해 저장하면 다시 시도한다. 오류 화면에 예외 본문이나 개발 URL을 복사하지 않는다.
- CLI에서 Ctrl+C를 누르면 해당 세션이 설치한 앱을 제거한다. 서버의 Ctrl+C는 해당 URL을 폐기한다. 같은 식별자의 앱이 이미 설치돼 있으면 DEVICE로 중단한다. 강제 종료, 기기 연결 해제 시 자동 정리를 보장하지 않는다.
- 개발 URL은 실행할 코드의 출처다. **직접 운영하고 신뢰하는 로컬 서버의 URL만** 연다. 주소와 호스트 폴더를 공유하지 않는다. 이 모드에는 서명과 배포 승인 절차가 없다. 배포에는 [OTA 시작 복구](ota-recovery.md)의 별도 조건을 적용한다.

## 버전·오류와 수명

- preview-host는 새 폴더에 설치 파일, preview.json, host.json을 쓴다. [대상 검사](../../packages/cli/src/preview-format.mjs)는 schemaVersion 1, 플랫폼과 CPU ABI, renderer, V8 고정 리비전, runtimeId, hostAbi 1과 nativeApi 1의 정확한 일치를 요구한다. runtimeId는 CLI 버전과 지정한 Rust·V8 연동·네이티브 앱 소스 및 빌드 입력의 해시를 포함한다. 설치 파일과 preview.json도 상대 경로와 바이트로 검사한다. 변경 시 서버를 다시 시작하고 다른 폴더에 호스트를 새로 빌드한다. 외부 도구의 실제 바이너리까지 비교하지 않는다. SDK나 외부 V8 자체를 바꾼 경우에도 다시 빌드한다.
- [개발 서버](../../packages/cli/src/preview-app.mjs)는 임의 포트의 127.0.0.1에 바인딩한다. URL 경로는 /spinon/ 뒤에 임의의 소문자 16진수 32자다. 일치하는 Host와 전용 헤더를 갖춘 GET만 허용한다. Origin이 있거나 경로가 다르면 403이다. HTTP를 직접 사용하며 다른 주소로 이동하지 않는다. 한 번에 최대 13 MiB, 5초 이내로 받는다. 요청 사이의 기본 대기는 300 ms다.
- 전송하는 JSON에는 대상, 서버 수명 안에서 증가하는 양의 정수 generation과 document 또는 issue 중 하나가 들어 있다. document는 SPN1의 Base64다. 셸은 1 MiB 이하, JS는 8 MiB 이하로 한정한다. ETag로 전송 바이트의 SHA-256을 확인하고 같은 응답은 304로 생략한다. 개발자 컴퓨터에서 모든 검사를 통과한 후에만 호스트가 읽을 파일을 교체한다. 해시는 신뢰한 양쪽 입력의 일관성을 검사한다.
- --json은 [CLI 공통 패킷](cli.md#기계-판독-계약)을 한 줄씩 출력한다. preview-serve는 url과 최초 generation, target을 반환한다. preview는 세대별로 loading, 첫 장면의 GPU 제출 시 submitted, 오류 표시 요청 시 error 이벤트를 보낸다. error의 code는 PROJECT, BUILD 또는 RUNTIME이다. 해당 오류 후에도 서버 연결은 유지한다. submitted는 운영체제의 최종 화면 표시를 보장하지 않는다.
- 잘못된 URL이나 필수 옵션 누락은 USAGE, 다른 대상이나 변조·역행·연결 종료는 STALE, 기기 오류는 DEVICE다. 처리할 오류나 첫 장면을 30초 안에 확인하지 못하면 RUNTIME으로 종료한다. 호스트 생성은 전체 네이티브 빌드 도구가 필요하다. 열 때에는 저장소 소스와 Node, 기기 도구를 사용한다.

## 호환 범위와 이력

2026-12-28에 Node 24.20.0, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7의 단일 번들로 Android ARM64 AVD와 iOS ARM64 시뮬레이터를 확인했다. 추가 네트워크·저장·링크 권한이 있는 앱, Vue·Svelte와 카운터는 지원하지 않는다. QR, 외부 기기 URL, 독립 기기 내 URL 입력, 청크, HMR, Inspector 세션은 제공하지 않는다. 일반 [dev](cli.md) 동작은 유지한다.
