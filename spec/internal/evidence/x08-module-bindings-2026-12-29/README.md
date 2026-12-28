# X08 · 한 앱에서 기본 모듈과 확장 모듈을 함께 쓰기

2026-12-29 · 0.1.0-draft · [계획](../../../../plan/x08-module-bindings.md) · [호출 경계](../../../api/native-module.md#기본-모듈과-확장-등록) · [프로젝트 설정](../../../../packages/cli/scripts/modules/spinon.json) · [앱](../../../../packages/cli/scripts/modules/App.jsx)

## 등록과 빌드

[검사](../../../../packages/cli/test/module-contract.test.mjs) 세 건은 기존 CLI에서 새 옵션을 거부해 실패했다. 변경 뒤 기존 확장 검사 세 건과 함께 통과했다. 빈 프로젝트와 아홉 기능을 설정한 프로젝트, 잘못된 권한, 이름 중복과 등록 키 구분, 설정·구현이 달라진 뒤의 생성물, 빠진 선언·심볼릭 링크·다른 내용의 거부를 확인했다. TypeScript 5.9.3의 [별도 입력](../../../../packages/cli/scripts/modules/types.mts)은 선언한 키와 메서드만 허용하고 버전이 맞지 않는 호출, 읽기 전용 배열의 수정, 등록하지 않은 키와 메서드를 거부했다.

첫 Vite 웹 빌드에서는 입력이 registrationId를 읽지 않아 지문이 원본 소스맵에만 남고 app.js에서 빠졌다. 따라서 첫 결과를 제외했다. 최종 입력이 실행 중 해당 값의 형식을 확인하고 수집기가 빌드 파일에서 실제 값과 C++ 소스의 포함 여부를 검사했다.

## 통합 앱

macOS ARM64, Node 24.20.0, React 19.2.8의 Vite 8.3.1과 Rspack 2.2.7 프로덕션 앱이다. 브라우저는 HeadlessChrome 159, 모바일은 Android 17 API 37.1 ARM64 AVD와 iOS 26.2 Simulator를 사용했다. 각 빌드에서 바인딩을 생성해 TypeScript와 build --bindings를 통과하고 앱을 실행했다. 각 앱의 버튼을 두 번 누르고 초기 상태까지 18개 장면을 저장했다.

| 환경 | Vite | Rspack |
| --- | --- | --- |
| Chrome | [대체 73](vite/web/1.json) | [대체 74](rspack/web/2.png) |
| Android | [호출 73](vite/android/1.png) | [호출 74](rspack/android/2.json) |
| iOS | [호출 73](vite/ios/1.json) | [호출 74](rspack/ios/2.png) |

- 화면 활성과 플랫폼을 읽고 저장소의 쓰기·읽기·삭제·없음 반환을 순서대로 확인했다. 전송은 이미 취소된 신호로 AbortError를 받았다. 서버와 통신하는 경우는 [별도 기록](../../../api/network.md)에 있다.
- camera와 같은 이름의 C++ 확장에는 추가 권한이 없다. 카메라 버튼의 JS 호출은 unavailable 한 번을 전달했고 구독 해제 뒤에는 전달하지 않았다. 이 검사는 시스템 권한 창을 열지 않는다. [기존 OS 거부 관찰](../j14-actions-2026-12-28/README.md)과 구분한다.
- 확장 호출을 시작하기 전 취소는 CANCELLED다. 이후 실제 format 호출에서 두 모바일은 플랫폼 이름과 입력값을 반환했고 웹은 UNAVAILABLE을 받아 대체 문구를 표시했다. 모듈명과 API 버전이 다를 때의 조회 오류도 확인했다. 추가 권한 승인, 실제 하드웨어 동작, 다른 프레임워크와 배포 호환성은 시험하지 않았다.

[수집기](../../../../packages/cli/scripts/modules/collect.mjs)는 새 폴더, 번들러, 플랫폼, 전용 가상 기기 식별자와 Simulator의 idb 소켓을 받는다. 최초 실행과 같은 설정 파일을 저장하고 최종 수집기는 이를 복사한다. 아래 명령은 앱·설정·생성물의 지문과 화면 기록을 다시 검사한다.

```sh
node packages/cli/scripts/modules/verify.mjs spec/internal/evidence/x08-module-bindings-2026-12-29
node --test packages/cli/test/module-contract.test.mjs packages/cli/test/native-module.test.mjs
```
