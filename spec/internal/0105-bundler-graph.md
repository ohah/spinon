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
