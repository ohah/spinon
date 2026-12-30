# React 문서의 번들러 플러그인과 청크 개발

**0.1.0-draft** · 비공개 @spinon/cli · X02·X03 · 첫 공개 버전 미정

[직접 호출](../../packages/cli/plugins.mjs) · [CLI](cli.md#문서-앱의-청크-빌드) · [사전 기준](../../plan/x02-x03-plugin-builds.md) · [검증 기록](../internal/evidence/x02-x03-plugins-2026-12-28/README.md)

## 번들러 직접 실행

Node 24.20.0에서 packages/cli 디렉터리를 기준으로 실행한다. React 19.2.8 문서 앱을 입력으로 사용한다. 아래 예제는 Vite 8.3.1과 Rspack 2.2.7을 각각 직접 호출해 새 웹 출력 경로에 쓴다.

```sh
cd packages/cli
node --input-type=module <<'JS'
import { build } from 'vite'
import { rspack } from '@rspack/core'
import { spinonVite, spinonRspack } from './plugins.mjs'
const input = {project:'examples/chunks'}
const vite = await spinonVite(input)
console.log(await vite.write(await build(vite.config),'web-vite'))
const pack = await spinonRspack(input)
const compiler = rspack(pack.config)
try {
  const stats = await new Promise((ok,fail)=>compiler.run((e,r)=>e?fail(e):ok(r)))
  console.log(await pack.write(stats,'web-rspack'))
} finally {
  await new Promise((ok,fail)=>compiler.close(e=>e?fail(e):ok()))
}
JS
```

- spinonVite(options)와 spinonRspack(options)는 각각 Promise로 config와 write(result, directory)를 반환한다. project는 현재 디렉터리, platform은 web, native는 false가 기본이다. 모바일 예시는 `{project:'examples/chunks',platform:'android',applicationId:'dev.spinon.notes',runtimeId:'runtime:0.1.0',native:true}`다. ios에도 같은 규칙을 사용한다. 두 식별자는 공백으로 시작하거나 끝나지 않고 제어 문자가 없는 UTF-8 1~4096바이트 문자열이다.
- config는 번들러의 플러그인, 엔트리, 변환과 출력을 함께 구성한다. [Vite 설정](../../packages/cli/src/bundle.mjs)은 자동 저장을 끄고 generateBundle의 파일별 해시를 확인한다. [Rspack 플러그인](../../packages/cli/src/rspack.mjs)은 processAssets의 파일과 컴파일 객체를 보관하고 shouldEmit에서 일반 출력을 막는다. 번들러당 한 번의 성공한 실행 결과로 write를 한 번만 호출한다. 설정 변경과 다른 플러그인 조합, watch의 결과 재사용은 계약 밖이다.
- write는 [CLI와 같은 검사와 저장](../../packages/cli/src/graph.mjs)을 거쳐 보고서를 Promise로 반환한다. 웹은 HTML·모듈과 맵, 모바일은 매니페스트·객체와 맵을 쓴다. 모바일에서 native를 켜면 기존 그래프를 포함한 가상 기기 앱도 빌드한다. [분석](analysis.md#웹-청크와-별도-글꼴)은 두 대상에 모두 포함한다. 이때 bundleMs에는 설정을 얻은 뒤 write 호출까지 호스트가 기다린 시간도 들어간다.
- 2026-12-30 추가. write 결과의 [projectGraph](cli.md#원본에서-출력-파일-찾기)에서 앱 원본의 요청 위치, 해석된 파일, 실제 출력된 청크와 스타일 내부의 참조를 읽을 수 있다. 빌드가 끝난 후 write 전에 원본이나 CSS가 변경돼도 해당 빌드에서 수집한 위치와 참조를 사용한다.
- [동적으로 여는 기능](cli.md#동적으로-여는-기능)을 등록하면 write 결과의 featureEntries와 featureDependencies에서 원본과 출력 청크, 진입점부터 도달하는 파일을 대조할 수 있다. 빌드가 끝난 뒤 설정 파일을 변경해도 이전 청크에 새 기능 이름을 붙이지 않는다.
- [JS에서 가져온 전역 CSS](../internal/0134-style-import.md#js에서-가져오는-전역-스타일)가 있으면 결과의 styleImports에서 적용 순서와 처음 가져온 모듈의 위치를 확인한다. [CSS Modules](../internal/0134-style-import.md#css-modules의-로컬-클래스)의 각 항목은 classes에 내보낸 키와 실제 클래스 이름을 기록한다. 개발 청크도 같은 규칙을 적용한다. 빌드가 끝난 뒤 write 호출 전에 수정한 CSS는 다음 빌드부터 반영된다.
- 지원하지 않는 대상과 설정 재사용은 USAGE, 출력 충돌은 PROJECT, 청크·맵 오류와 서로 다른 내용의 결과 혼입은 BUILD로 거부한다. 번들러의 실행 오류는 호출자에게 직접 전달된다. 설치·실행과 취소는 자동으로 수행하지 않는다. 도중에 실패하면 이미 쓴 파일은 남을 수 있다. 원본 맵은 프로젝트 코드를 포함하므로 공개할 때 주의한다.

## 개발 서버

```sh
node packages/cli/src/main.mjs dev --chunks --project packages/cli/examples/chunks --platform web --bundler vite
```

로컬 프로젝트에 예제를 복사해 실행하고 추가를 누르면 A가 표시된다. label.js의 A를 B로 바꿔 저장하면 대기로 돌아간다. 다시 추가를 누르면 B가 표시된다. 모바일은 [기기 선택](cli.md)과 같은 규칙으로 --platform android 또는 ios와 --device를 쓴다. [개발 연결](../../packages/cli/src/dev.mjs)을 Ctrl+C로 닫으면 임시 앱과 작업 경로를 정리한다.

- 실제 프로덕션 ESM을 사용한다. JS·TS·JSX·TSX, PNG, 루트 App.css와 [하위 스타일](../internal/0134-style-import.md), TTF를 다시 빌드하고 검증한다. spinon.json의 기능 목록이 바뀌면 JS 내용이 같아도 다시 로드한다. 파일과 기능이 모두 같으면 무시한다. 구문 오류가 있으면 마지막 정상 화면을 유지한다. 성공 후에는 페이지 또는 앱 프로세스를 재시작하며 입력·React 상태를 초기화한다. 개발 세션에서 --pick이나 모듈별 HMR을 제공하지 않는다.
- [웹 서버](../../packages/cli/src/dev-chunks.mjs)는 127.0.0.1에서 현재 세대의 목록에 있는 /chunks/세대/파일 경로만 제공한다. 이전 세대나 임의 파일명은 404다. JS마다 맵 경로를 붙인다. 모바일에서는 개발 호스트가 그래프 전체를 앱 전용 저장소에 전달한다. 지연 import는 로드한 스냅샷 안에서만 실행된다. 웹과 모바일 모두 기본 문서 트리와 접근성 역할을 유지한다.
- [모바일 개발 문서](../../packages/cli/native/document_preview.h)의 SPG1 파일은 4바이트 표식 뒤 셸, 그래프 컨테이너와 검증 대상의 UTF-8 길이를 순서대로 쓴다. 길이는 빅 엔디언 32비트 부호 없는 정수다. 본문은 같은 순서로 이어진다. 한도는 각각 1 MiB, 8 MiB, 32 KiB다. 빈 값, NUL, 잘림, 추가 바이트와 단일 스크립트용 SPN1은 거부한다. 앱을 다시 시작할 때만 읽는다. 이 파일을 OTA에 쓰지 않는다.
- [모듈 진단](../../packages/cli/src/runtime.mjs)은 웹에서는 현재 세대의 청크 URL, 모바일에서는 [V8이 부여한 번호](../../native/v8/src/spinon_modules.inc)로 해당 빌드의 청크 순번을 구한다. 단일 번들의 첫 줄 보정을 적용하지 않는다. 콘솔의 인수 본문은 기록하지 않는다. 출처를 확인할 수 없는 예외는 위치가 누락될 수 있다. 웹에서 페이지가 직접 전송한 진단은 인증된 로그가 아니다. 앱 자체가 신뢰되는 로컬 개발만 대상으로 한다.
