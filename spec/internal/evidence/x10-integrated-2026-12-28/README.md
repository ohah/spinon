# X10 · 문서 앱의 JS 호스트 통합

2026-12-28 · 0.1.0-draft · [계획](../../../../plan/x10-integrated-host.md) · [계약](../../../api/js-session.md#프레임워크-통합) · [공통 작업](../../../../packages/cli/scripts/integrated-input.js) · [프로젝트](../../../../packages/cli/scripts/integrated-project.mjs) · [수집](../../../../packages/cli/scripts/check-integrated.mjs) · [재검사](../../../../packages/cli/scripts/verify-integrated.mjs)

Node 24.20.0과 프로덕션 빌드를 사용했다. Chrome 159, Android 17 API 37 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator별로 실행했다. 아래 명령에서 OUT은 새 출력 경로다. UIKit의 Home 입력에 전용 idb 소켓을 사용한다.

```sh
for bundler in vite rspack
do
  mkdir -p "$OUT/$bundler"
  for framework in react vue svelte
  do
    node packages/cli/scripts/check-integrated.mjs "$OUT/$bundler/$framework" "$AVD" "$UDID" "$IDB_SOCKET" "$bundler" "$framework"
  done
done
node packages/cli/scripts/verify-integrated.mjs "$OUT"
node packages/cli/scripts/verify-integrated.mjs spec/internal/evidence/x10-integrated-2026-12-28
```

|번들러|프레임워크|Chrome|Android|iOS|
|---|---|---|---|---|
|Vite 8.3.1|React 19.2.8|[23](vite/react/web-cleared.json)|[23](vite/react/android-cleared.json)|[23](vite/react/ios-cleared.json)|
|Vite 8.3.1|Vue 3.5.48|[23](vite/vue/web-cleared.json)|[23](vite/vue/android-cleared.json)|[23](vite/vue/ios-cleared.json)|
|Vite 8.3.1|Svelte 5.63.0|[23](vite/svelte/web-cleared.json)|[23](vite/svelte/android-cleared.json)|[23](vite/svelte/ios-cleared.json)|
|Rspack 2.2.7|React 19.2.8|[23](rspack/react/web-cleared.json)|[23](rspack/react/android-cleared.json)|[23](rspack/react/ios-cleared.json)|
|Rspack 2.2.7|Vue 3.5.48|[23](rspack/vue/web-cleared.json)|[23](rspack/vue/android-cleared.json)|[23](rspack/vue/ios-cleared.json)|
|Rspack 2.2.7|Svelte 5.63.0|[23](rspack/svelte/web-cleared.json)|[23](rspack/svelte/android-cleared.json)|[23](rspack/svelte/ios-cleared.json)|

- 각 조합은 initial 대기, saved 저장 완료 17, resumed 복원 완료 20, cleared 삭제 완료 23을 순서대로 관찰했다. 각 단계에 화면 PNG와 버튼 역할·활성 상태, 문구, 서버 관찰 JSON을 남겼다. 모바일의 Home 복귀와 Chrome의 두 번째 탭 전환 뒤 같은 화면으로 돌아왔다.
- 서버는 hold를 받은 후에만 seen에 204로 응답한다. 앱은 그 뒤 취소해 AbortError를 받고 서버는 연결 종료를 관찰했다. 503 응답을 읽은 뒤 POST는 UTF-8 쿼리와 본문 0001497fff로 한 번만 도착했다. 복귀와 사용자별 설정 삭제 후에도 추가 요청은 없다.
- 각 build.json의 프로젝트 설정, 빌드 파일과 SHA-256, OS·배율·언어를 보존했다. 재검사는 18개 독립 프로세스에서 JS·소스맵·HTML을 다시 만들고 54개 파일의 해시, 해석한 패키지 버전과 소스맵 원문을 비교한다. 보존된 화면 72단계의 상태·요청·PNG 형식도 검사한다. 재검사 과정에서 앱을 다시 설치하지 않는다.
- [초기 Vite 9건](initial.json)에서 플랫폼 모듈의 원본 경로에 작업 디렉터리 이름이 들어갔다. 기록에는 임시 폴더 한 부분만 가렸다. 이때의 소스맵은 수정 후 해시와 달라 최종 기록에서 제외했다. [내장 모듈 검사](../../../../packages/cli/test/host-map.test.mjs)에서 라우터 하위 모듈도 양쪽 번들러의 고정 이름으로 대조한다. 최초 React 보고서 검사에서 기본 프레임워크 필드가 생략되는 CLI 규칙을 반영했다.
- 원본 경로 수정 뒤 Vite·Svelte 첫 실행 중 iOS에서 약 10초 동안 [검은 화면](initial-ios/ios-initial.png)과 [빈 관찰 결과](initial-ios/ios-initial.json)가 나왔다. [빌드와 환경](initial-ios/ios-build.json)을 분리했다. 로그에 Metal 셰이더 컴파일 시작은 있었으나 종료 전 SpinonDocument 제출 기록은 없었다. 같은 바이너리를 다시 설치하고 한 번 실행한 후 [추가 15회 재실행](initial-ios/relaunch.json)에서 2.3초 대기 후 첫 조회에 버튼과 대기 문구가 나타났다. 이 반복은 초기 화면만 검사했다. 위 표의 Vite·Svelte는 세 환경을 새로 빌드하고 처음부터 다시 수행한 결과다. 최초 실패의 원인과 발생률은 미확인이다.
- 세션의 전체 브라우저 API나 실기기 지원을 판정하지 않는다. 실제 원격 TLS와 권한, 네트워크 기본 차단은 [통신](../../../api/network.md)과 [플랫폼](../../../api/platform.md)의 별도 근거를 따른다.
