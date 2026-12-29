# U06 · Enter 키 힌트를 허용한 뒤의 개발 앱 입력 순서

2026-12-29 · 0.1.0-draft · [검증 계획](../../../../plan/u06-enter-key.md) · [SC-ASYNC-001](../../../0009-conformance-scenarios.md)

모바일의 공통 렌더러가 새 속성을 처리하면서 [이름 검색 뒤 기록](../j10-names-async-2026-12-29/README.md)과 개발 번들 크기·내용이 달라졌다. 이전 자료에서 새 소스를 재생성해 일치시킬 수 없어 여섯 앱을 새로 빌드했다. 개발용 app.js의 크기는 아래와 같다. 단위는 바이트다. 압축과 재사용을 적용한 OTA 본문 크기는 이 비교로 알 수 없다.

| 번들러 | 대상 | 변경 전 | 변경 후 |
| --- | --- | ---: | ---: |
| Vite | 웹 | 902,155 | 902,155 |
| Vite | Android와 iOS 각각 | 663,027 | 663,424 |
| Rspack | 웹 | 1,164,788 | 1,164,788 |
| Rspack | Android와 iOS 각각 | 849,490 | 849,961 |

Chrome 159, Android 17 API 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator에서 SPINON_ASYNC_MCP=1을 지정하고 [개발 앱](../../../../packages/cli/scripts/check-css-counter.mjs)을 실행했다. 두 차례 탭의 SRXEMF 순서와 취소, CSS 교체, 이전 리비전 조회 거부, CLI·MCP 결과와 종료를 각 앱의 다섯 단계에서 대조했다. 30단계와 빌드·종료 기록을 합쳐 파일 114개를 보관했다.

```sh
node packages/cli/scripts/async/verify.mjs spec/internal/evidence/u06-enter-async-2026-12-29
```

브라우저의 rAF와 모바일의 GPU 제출은 시점이 다르다. 이 자료로 OS의 표시 완료나 공개 비동기 순서 규약을 판정하지 않는다.
