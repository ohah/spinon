# SC-ASYNC-001 · 동기 조회와 비동기 콜백

2026-12-28 · S08, X13 · `0.1.0-draft` · [시나리오](../../../0009-conformance-scenarios.md) · [사전 기준과 정정](../../../../plan/s08-async.md) · [개발 조회 형식](../../0113-document-inspect.md)

## 실행과 결과

Node 24.20.0과 Bun 1.4.2, React 19.2.8 개발 모드다. Vite 8.3.1과 Rspack 2.2.7에서 같은 [앱](../../../../packages/cli/scripts/async/App.jsx)을 실행했다. 플랫폼별 build.json은 코드·CSS·빌드 파일의 해시와 모듈을 담는다. stage 파일은 입력 후 관찰한 요소와 트리, 같은 단계의 PNG다. report는 그 조회에 대응한 로그다. 세션 식별자는 보관하지 않았다.

| 실행 환경 | CSS 픽셀 뷰포트 | Vite | Rspack |
|---|---|---|---|
| HeadlessChrome 159 | 360 × 640 | [마지막 상태](vite/web/stage-4.json) | [마지막 상태](rspack/web/stage-4.json) |
| Android 17 API 37 ARM64 AVD, 2.625배 | 약 411.43 × 841.52 | [마지막 상태](vite/android/stage-4.json) | [마지막 상태](rspack/android/stage-4.json) |
| iPhone 17 Pro iOS 26.2 Simulator, 3배 | 402 × 778 | [마지막 상태](vite/ios/stage-4.json) | [마지막 상태](rspack/ios/stage-4.json) |

6개 실행에서 초기 화면, 두 번의 입력, App.css 교체, 인라인 높이 변경을 각각 확인했다. 두 입력 모두 시작(S), 분리된 Text 변경과 부모 조회(R), 잘못된 자식 삽입 거부(X), 종료(E), 마이크로태스크(M), 다음 프레임 콜백(F) 순서였다. 같은 Text의 값과 부모·자식 관계를 보존했다. 웹의 누적 변경 기록은 두 번 모두 0 → 1 → 1이었다. 모바일의 문서/렌더 번호는 첫 회 5/2 → 6/2 → 6/2, 두 번째 10/3 → 11/3 → 11/3이었다. 취소한 타이머와 프레임 콜백이 실행됐다는 표시는 마지막 500ms 추가 관찰까지 없었다.

모바일에서 화면의 다섯 문서/렌더 번호는 2/2, 7/3, 12/4, 13/5, 14/6이었다. 문서 세대는 1로 유지됐고 빌드 세대는 CSS 교체 때 2가 됐다. [첫 Android 오류](before/android-error.txt)와 [첫 iOS 오류](before/ios-error.txt)는 CSS 파일 교체 때 스타일 번호의 증가를 요구했다. 실제로는 style 요소의 내용이 바뀌면서 문서와 렌더 번호가 증가했다. 직전과 직후 기록 및 당시 검사 코드를 before에 남겼다. 기존 무효화 기준을 확인하고 인라인 속성만 바꾸는 대조군을 추가했다. 버튼은 CSS 교체 후 가로·세로 20 CSS px, 인라인 변경 후 세로 16 CSS px 이동했고 후자에서만 스타일 번호가 0에서 1이 됐다. 나머지 환경·내재 크기·스크롤 번호는 0이었다.

같은 보고에서 트리와 로그의 장면 번호가 일치했다. 직전 조회 번호, 개발 세션 종료 후 조회는 STALE이었다. 마지막 조회에서 CLI와 MCP의 트리·버튼·로그를 비교했다. 이전 전송 배열, 잘못된 정수·개수·선택 번호는 [파서 테스트](../../../../packages/cli/test/tree.test.mjs)에서 검사한다.

## 재현과 종료 검사

전용 AVD 또는 별도 기기 집합의 Simulator와 idb를 준비한다. 웹은 기기 자리에 web을 쓴다. 아래 명령의 OUT은 매번 새 경로를 쓴다. 여섯 조합의 JSON과 PNG를 각 번들러/플랫폼 아래 둔다.

```sh
SPINON_ASYNC_MCP=1 node packages/cli/scripts/check-css-counter.mjs "$OUT" "$BUNDLER" "$PLATFORM" "$DEVICE" "$IDB_SOCKET" async
node packages/cli/scripts/async/verify.mjs spec/internal/evidence/s08-async-2026-12-28
```

재검사는 빌드 산출물, 관찰값과 PNG 헤더를 확인한다. 기기 입력 재실행, PNG 픽셀 비교는 포함하지 않는다. 사용할 V8 소스는 7b50b62cb18f28617959e8452e2cd18195b38bcf다. 별도로 두 모바일 대상 기본 release 정적 라이브러리와 [세션 실행기](../../../../spikes/js-compat/run-session.mjs)를 빌드해 [타이머](../../../../spikes/js-compat/timer-lifecycle-checks.inc)와 [프레임](../../../../spikes/js-compat/frame-checks.inc)을 검사했다. [Android](v8-android.txt)와 [iOS](v8-ios.txt)는 관련 출력 행과 끝에 실행 파일 SHA-256을 담는다. 두 환경 모두 오래된 프레임 거부, 중단된 타이머 재개와 세션 폐기·다시 열기를 확인했다. CLI 종료 뒤의 조회 거부와 별도로 실행한 검사다.

렌더러 상태 갱신은 프레임 콜백에서 시작한다. 이 기록으로 매 중간 프레임의 순서나 GPU 완료, OS 합성 시점, 실기기, 모든 세션의 종료 동작을 보장할 수 없다. 색상과 로케일은 판정 대상에서 제외했다. 공개 이벤트 루프 계약은 미정이다.
