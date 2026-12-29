# J12 · 링크와 버튼의 처리기 연결 후 개발 앱

2026-12-29 · 0.1.0-draft · [계획](../../../../plan/j12-routed-click.md) · [프로덕션 앱](../j12-routed-click-2026-12-29/README.md) · [SC-ASYNC-001](../../../0009-conformance-scenarios.md)

[이전 기록](../u06-enter-async-2026-12-29/README.md)의 모바일 개발 번들은 클릭 이벤트를 어댑터로 전달하기 전의 코드다. 웹은 [CLI](../../../../packages/cli/src/main.mjs)가 기본으로 적용하는 same-button 설정을 별도 비교 빌드에서 생략하고 있었다. Vite로 처음 새로 수집할 때 준비 신호와 미리 만든 번들의 지문이 달라 [수집기](../../../../packages/cli/scripts/check-css-counter.mjs)가 중단했다. 이 설정을 생략하거나 browser로 지정하면 이전 웹 번들과 같은 902,155바이트였다. 기본 설정을 적용하고 두 번들러의 세 플랫폼 앱을 다시 실행했다.

| 개발용 app.js | 이전 바이트 | 현재 바이트 |
| --- | ---: | ---: |
| [Vite 웹](vite/web/build.json) | 902,155 | 904,159 |
| [Vite Android](vite/android/build.json) 및 [iOS](vite/ios/build.json) | 663,424 | 663,465 |
| [Rspack 웹](rspack/web/build.json) | 1,164,788 | 1,167,968 |
| [Rspack Android](rspack/android/build.json) 및 [iOS](rspack/ios/build.json) | 849,961 | 850,029 |

Chrome 159, Android 17 API 37 AVD와 iOS 26.2 Simulator에서 첫 문서와 두 번의 탭, CSS 교체, 다음 장면까지 앱별 다섯 단계를 확인했다. 여섯 앱의 SRXEMF 순서, 취소, 문서 번호, CLI와 MCP 조회, 종료 후 접근 거부를 대조했다. 웹의 프레임 콜백과 모바일 GPU 제출은 실제 표시 완료 시각과 구분한다. 공개 비동기 완료 계약은 미정이다.

```sh
SPINON_ASYNC_MCP=1 node packages/cli/scripts/check-css-counter.mjs "$OUT" "$BUNDLER" "$PLATFORM" "$DEVICE" "$SOCKET" async
node packages/cli/scripts/async/verify.mjs spec/internal/evidence/j12-routed-async-2026-12-29
```

새 실행은 번들러와 플랫폼별로 다른 OUT을 쓴다. 결과와 화면만 보관하고 app 폴더는 제외한다.
