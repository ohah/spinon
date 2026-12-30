# 0105 · 번들러 로컬 그래프 산출과 읽기

**계약 버전** `0.1.0-draft` · X01·C02 내부 도구

[기존 C02 결합기](../../spikes/css-bundler/README.md)의 Vite·Rspack 캡처에서 localTarget을 지정하면 [로컬 그래프](0103-local-graph.md)와 객체 바이트를 함께 반환한다. 두 어댑터의 고정된 production fixture를 사용한다.

```js
const localTarget = {
  applicationId: 'net.example.app', platform: 'android',
  architecture: 'arm64-v8a', runtimeId: 'runtime:fixture',
};
const { localGraph } = await captureViteResourceGraphJoin({ localTarget });
await writeLocalGraph(directory, localGraph);
```

`captureRspackResourceGraphJoin`도 같은 인자를 받는다. 생략하면 기존 결합 결과만 반환한다. 원래 JS 지정자·대상과 정적·동적 참조 종류를 유지하고, 기능 진입점인 청크는 entry로 분류한다. JS에서 참조한 스타일·에셋은 그 순서로 모으고 CSS의 자원 관계는 결합기가 정규화한 순서를 사용한다. 실행 중 적용할 스타일 순서와 URL 매핑은 이후 단계다. 조건부 CSS 참조, 심볼릭 링크, 출력 경로 이탈, 실제 바이트·길이·해시 불일치는 거부한다.

출력은 새 디렉터리의 `objects/<64자리 해시>`와 마지막에 기록하는 `manifest.json`이다. 실패하면 새 경로에 일부 파일이 남을 수 있다. 기존 디렉터리는 덮어쓰지 않는다. 고정된 입력 디렉터리를 전제로 하며 동시 쓰기와 경로 교체를 차단하는 설치기는 아니다. 이 캡처의 청크·자원 ID는 빌드 사이의 대응을 보장하지 않아서 [영향 비교](0104-graph-changes.md)의 일치 근거로 쓸 수 없다.

```sh
spinon-graph ./snapshot net.example.app android arm64-v8a runtime:fixture
```

[읽기 명령](../../crates/spinon-graph/src/bin/spinon-graph.rs)은 호스트에서 별도로 받은 대상 정보를 대조한다. 성공하면 종료 코드 0과 JSON의 ok, graphSchemaVersion, snapshotId, features, chunks, imports, objects를 낸다. features는 기능과 진입점 쌍, imports는 출발 청크·종류·지정자·대상 순서의 배열, objects는 검증한 고유 객체 수다. 인자 오류는 2, 로컬 검증 오류는 1과 표준 오류 JSON을 반환한다. [모바일 결과](evidence/x01-bundler-graph-2026-12-28/README.md)는 검증 도구의 실행이다. 카운터 CLI, V8 모듈 실행이나 OTA 공개 지원 범위를 변경하지 않는다.

## 두 그래프 비교

D05 내부 도구 `0.1.0-draft`에서 같은 앱·플랫폼·ABI·런타임으로 생성한 기준과 후보를 [검토](../0004-runtime-build.md#출시-전-변경-검토)한다.

```sh
spinon-graph --review ./base ./next net.example.app android arm64-v8a runtime:test
spinon-graph --review ./old-ios ./new-ios net.example.app ios arm64 runtime:test
```

신뢰하는 호스트의 고정 디렉터리 두 개를 [로컬 로더](0103-local-graph.md)로 전부 검증한다. 객체를 양쪽 모두 메모리에 보유한다. 동일 ID에 다른 매니페스트 원본을 쓰면 공백만 달라도 ReusedSnapshot이다. 호스트 불일치는 Incompatible, 바이트 손상은 Integrity다. 오류는 표준 오류의 JSON에 ok=false와 error를 싣고 1로 끝낸다. 사용법 오류는 2다. 실패하면 표준 출력에 부분 비교를 남기지 않는다.

성공하면 종료 코드 0이며 JSON에 ok=true, graphSchemaVersion=1, applicationId·platform·architecture·runtimeId, base·candidate의 snapshotId와 원본의 소문자 64자리 manifestSha256을 쓴다. policy는 항상 `not-assessed`다.

- features·chunks·resources는 각각 바뀐 논리 ID로 찾는 객체다. 각 값의 before와 after는 [형식 1](0013-r15-ota-chunk-compatibility.md)의 선언이며 추가 시 before, 삭제 시 after가 null이다. 빈 references는 생략한다.
- 인벤토리의 나열 순서는 무시한다. 진입점·모듈·의존성 순서·직접 자원 순서·참조 순서·MIME·객체 ID의 차이는 유지한다. 자원의 변경으로 간접 영향을 받는 기능은 해당 기능의 선언이 같으면 features에 나타나지 않는다.
- 같은 채널·기능의 연속성, 실제 행위의 동일성, 다운로드할 객체나 발행 허가는 추론하지 않는다. ID가 바뀌면 추가와 삭제를 따로 기록한다. 단일 입력 명령은 기존 형식을 유지한다.

[두 번들러의 네 쌍과 실패 사례](evidence/d05-ota-review-2026-12-29/README.md)

## 문서 앱의 기능별 의존성

0.1.0-draft · [입력 예제와 오류](../api/cli.md#동적으로-여는-기능) · [빌드·앱 대조](evidence/c02-feature-entries-2026-12-30/README.md)

[설정](../../packages/cli/src/common.mjs)의 featureEntries는 [실험 계약](0014-c02-bundler-module-graph.md)의 명시한 기능 ID와 원본 키를 사용한다. 이 목록은 React 문서 앱에서 추가로 등록할 기능만 담는다. main은 App.jsx에서 시작한다. 단일 파일 빌드는 기능 그래프를 생성하지 않는다.

1. [수집기](../../packages/cli/src/script-styles.mjs)가 Vite의 동적 모듈과 출력 청크의 facadeModuleId, Rspack의 import()와 실제 청크 소속을 대조한다. 스타일이 없는 모듈도 추적한다. [결합기](../../packages/cli/src/feature-entries.mjs)는 각 원본이 동적으로만 요청되고 서로 다른 출력 청크 한 개씩에 대응하는지 확인한다. 경로나 해시에서 기능 이름을 추정하지 않는다.
2. 최종 ESM에서 app.js부터 도달할 수 있어야 한다. 해당 청크로 들어오는 정적 요청은 허용하지 않는다. 모바일 매니페스트는 형식 1을 유지하고 기능의 청크를 entry로 분류한다. 원래 요청의 지정자와 dynamic 종류는 유지한다. 원본 경로는 보고서에만 둔다. 웹은 파일을 바꾸지 않고 보고서에 대응 관계를 쓴다.
3. 기능마다 자신의 진입점부터 정적·동적 참조를 모두 따라간다. 각 청크의 JS와 직접 자원, 자원의 자식 참조까지 따라간다. 중복과 순환은 ID별로 한 번만 센다. 다른 기능을 통과하는 경로도 포함한다. 두 ID 목록은 각각 JS 문자열 기본 정렬 순서로 기록한다. 웹의 HTML에 포함된 인라인 스타일과 진단용 소스맵은 별도 자원에 넣지 않는다.
4. [개발 서버](../../packages/cli/src/dev.mjs)는 청크에서 기능 이름만 바뀌어도 결과를 갱신한다. [전송 호환성](0013-r15-ota-chunk-compatibility.md)은 별도로 검사한다. 보고서가 두 빌드 사이의 기능 동일성, 소스 전체의 누락 없는 추출, 영향 범위 축소나 독립 배포를 보장하지 않는다.
