# J16 · 추가 브라우저 API 분류

2026-12-28 KST · 0.1.0-draft · [사전 판정](../../../../plan/j16-browser-apis.md) · [진단 API](../../../api/host-diagnostics.md) · [관찰 원본](observations.json)

이 판정은 현재 모바일 문서 호스트를 대상으로 한다. Chrome 159의 보안 루프백 문서에는 표의 8개 이름이 모두 있었다. Android 37.1 ARM64 AVD와 iOS 26.2 ARM64 Simulator의 V8 지속 세션에서는 모두 undefined였다. JS 객체의 형식만 조회했다. 실제 권한·기기 목록·위치·클립보드에 접근하지 않았다.

| 전역 또는 속성 | 현재 판정 | 후속 검토 조건 |
| --- | --- | --- |
| [XMLHttpRequest](https://xhr.spec.whatwg.org/) | 현재 문서 호스트의 요청 경로에서 제외 | 18개 출력에서 직접 이름을 찾지 못했다. 업로드 진행 이벤트·취소·응답 형식·출처 동작을 요구하는 앱 사례가 나오면 [Fetch 세션](../../../api/js-session.md)과 별도로 검토한다. |
| [requestIdleCallback, cancelIdleCallback](https://www.w3.org/TR/requestidlecallback/) | 보류 | Vue에 타이머 대체 경로가 있다. 입력·그리기와 연동한 유휴 기한과 취소, 복귀 동작을 결정한 뒤 재검토한다. |
| [navigator.geolocation](https://www.w3.org/TR/geolocation/) | 플랫폼 모듈 검토 | 사용자 동의와 철회, 위치 정밀도와 구독 해제가 필요하다. |
| [navigator.mediaDevices](https://www.w3.org/TR/mediacapture-streams/) | 플랫폼 모듈 검토 | 카메라·마이크를 구분하고 동의·거절·중단과 앱 전환 중 자원 해제를 정의해야 한다. |
| [navigator.clipboard](https://www.w3.org/TR/clipboard-apis/) | 플랫폼 모듈 검토 | 읽기와 쓰기의 사용자 동작·보안 조건·거절 분리와 포커스 경계를 확인해야 한다. |
| [navigator.share, navigator.canShare](https://www.w3.org/TR/web-share/) | 플랫폼 모듈 검토 | 공유할 값의 지원 여부와 실제 사용자 동작, 공유 대상 부재·취소를 분리해야 한다. |

- [검사기](../../../../packages/cli/scripts/check-browser-apis.mjs)는 [J18](../j18-frameworks-2026-12-28/README.md)의 원 실행 18개와 JS 바이트를 연결했다. Android APK 여섯 개는 aapt dump permissions에서 패키지 행만 반환했고 iOS 앱 여섯 개는 Info.plist에 UsageDescription으로 끝나는 키가 없었다. 바이너리와 실행 보고서의 해시를 대조했다. OS의 최종 허용 여부는 별도다.
- Vue 3.5.48의 여섯 출력에서만 유휴 예약과 취소 이름이 나타났다. 각 이름이 Vite에서 한 번, Rspack에서 세 번 나타났다. 설치한 runtime-core의 dist/runtime-core.esm-bundler.js 2749~2753행에서 전역의 함수를 먼저 보고 없으면 타이머와 취소 함수로 대체한다. 이 예제는 hydration을 호출하지 않는다. 위 집계는 원문에서 고정된 이름을 센 결과다. 대괄호 계산, 별칭과 실제 호출 횟수를 판정하지 않는다.
- [고정 입력 검사](../../../../packages/cli/test/boundary.test.mjs)는 별도 앱 코드의 직접 참조를 대상으로 한다. 앱의 경고와 라이브러리의 이름 집계를 구분한다. 플랫폼 모듈과 권한 요청을 자동으로 추가하지 않는다.

## 재현

J18 재현 명령으로 세 결과 디렉터리와 builds를 함께 만든다. 두 모바일 대상의 release 정적 라이브러리, SPINON_V8_DIR과 SPINON_SIM_DEVICE_SET을 사용한다. 새 앱으로 반복할 때 original은 이전 실행 기록과 바이트 단위로 같을 때만 true다.

```sh
bash spikes/js-compat/build-engine.sh "$BIN" "$CARGO_TARGET_DIR"
node packages/cli/scripts/check-browser-apis.mjs "$BIN" "$SERIAL" "$UDID" "$OUT/react" "$OUT/vite" "$OUT/rspack"
node --test packages/cli/test/boundary.test.mjs
```
