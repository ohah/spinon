# 스피논 문서 버전

현재 문서 버전은 **0.1.0-draft**입니다. 이 버전은 첫 공식 릴리스를 준비하는 설계 초안입니다. [지원 완료 API 목록](api/index.md)에 등록된 항목은 아직 없습니다. 구현 상태의 체크 표시는 각 항목에 연결된 조건에서의 검증 결과입니다.

보관한 검증 기록 중 현재 트리에서 사라진 파일과 예전 줄 번호를 인용한 링크는 [원본 대조 목록](../packages/docs/archive-links.json)에 한해 기록을 담은 커밋으로 연결합니다. 당시 소스와 지금의 지원 범위는 달라질 수 있습니다. 확인할 수 없는 경로는 설명으로 남깁니다.

## 버전별 지원표

| 확인할 범위 | 0.1.0-draft에서 볼 문서 |
| --- | --- |
| 첫 릴리스에 포함할 HTML 요소와 속성 | [웹 표면](0003-web-surface.md#첫-공식-릴리스의-html-범위) · [아홉 요소의 동작](api/html-observations.md) |
| 브라우저와 모바일의 관찰 차이 | [플랫폼별 적합성 시나리오](0009-conformance-scenarios.md) · [초기 기록](internal/evidence/s08-catalog-2026-12-28/README.md) · [DOM 추가 검사](internal/evidence/x16-dom-matrix-2026-12-29/README.md) |
| 앱 만들기와 화면 조사 | [CLI](api/cli.md) · [MCP](api/mcp.md) · [구현 상태](STATUS.md) |
| 네트워크·저장소·업데이트 | [요청 범위](api/network.md) · [앱 설정](api/settings.md) · [오프라인 복구](api/ota-recovery.md) |

## 예제

저장소에서 의존성을 설치한 뒤 빈 경로에 웹 카운터를 만들고 빌드합니다. Node 24와 저장소에 고정된 번들러를 사용합니다.

```sh
node packages/cli/src/main.mjs create ./my-counter
node packages/cli/src/main.mjs build --project ./my-counter --platform web --out ./counter-web
```

[문서 앱 예제](../packages/cli/examples/document/App.jsx)와 [Vue](api/vue.md)·[Svelte](api/svelte.md) 연결 방법도 있습니다. 이 문서는 저장한 시점의 자료입니다. GitHub의 main을 가리키는 코드 링크는 이후에 바뀔 수 있습니다.

## 마이그레이션

이전 공식 릴리스는 없습니다. 초안 앱에서 개발 도구를 교체할 때는 다음 차이를 확인합니다.

1. 이전 모바일 개발 앱의 트리에 [장면 변경 번호](internal/0113-document-inspect.md#제출-장면의-변경-번호)가 없을 수 있습니다. 새 앱을 빌드하기 전까지 CLI의 revision을 조회 조건으로 사용하고, 없는 변경 번호를 0으로 채우지 않습니다.
2. [접근성 정보](internal/0113-document-inspect.md#모바일-접근성-정보)가 없는 보고와 필드 값이 null인 노드를 구분합니다. 전자는 해당 정보가 없는 보고이고 후자는 별도 컨트롤이 없는 노드입니다.
3. 네이티브 호스트 변경을 포함하는 업데이트는 [런타임과 빌드 계약](0004-runtime-build.md)에 따라 앱을 다시 빌드합니다. 문서 버전으로 OTA 호환성을 결정하지 않습니다.

## 라이선스

[모바일 Rust 패키지 표](internal/0160-mobile-rust.md)에서 Android와 iOS Simulator의 문서 앱에 선택된 일반 의존성 202종과 각 선언을 비교할 수 있습니다. 최종 실행 파일의 구성과 별도로 연결한 V8, JS와 글꼴 고지는 추가 확인이 필요합니다.

스피논 자체의 배포 라이선스는 이 초안에서 확정되지 않았습니다. 저장소에 포함한 Taffy의 [MIT 원문](../vendor/taffy/LICENSE)과 parley_engine의 [Apache 2.0](../vendor/parley_engine/LICENSE-APACHE) 및 [MIT](../vendor/parley_engine/LICENSE-MIT) 원문을 확인할 수 있습니다. 도구에 포함된 [MarkupSafe](../vendor/stylo/properties/vendored_python/markupsafe/LICENSE.txt)와 [CSS 초기화 비교 자료](../tests/fixtures/css/resets/LICENSES.txt)의 고지도 함께 제공합니다. 버전별 빌드는 이 다섯 파일을 그대로 보관하며 버전 선택 화면에서 출처와 SHA-256 목록을 열 수 있습니다. 이 목록은 배포 앱 전체의 의존성 고지를 대신하지 않습니다.
