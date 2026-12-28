# X03 · Rspack에서 실행한 Vue와 Svelte 문서 앱

2026-12-28 KST · 0.1.0-draft · [판정](../../../../plan/x03-frameworks.md) · [CLI](../../../api/cli.md#vue와-svelte-프로젝트)

Rspack 2.2.7의 [내부 플러그인](../../../../packages/cli/src/rspack.mjs)과 [로더](../../../../packages/cli/src/rspack-component.cjs)가 Vue 3.5.48과 Svelte 5.63.0 컴파일러의 JS와 원본 맵을 받는다. 초기 구현에서 CLI의 모듈 폴더 전체를 우선하면 외부 프로젝트와 이름이 겹치는 의존성이 바뀔 수 있었다. 프레임워크와 어댑터에만 해석 위치를 지정하고 [동명 패키지, 구문 오류, 동적 import, 내장 모듈과 분석 결과](../../../../packages/cli/test/cli.test.mjs)를 검사했다. 감시는 Vite를 쓴다.

| 플랫폼 | Vue 비개발 · 개발 | Svelte 비개발 · 개발 |
| --- | --- | --- |
| Headless Chrome 159 | [출석](vue/web-rspack/result.json) · [복구](dev/vue-web.json) | [출석](svelte/web-rspack/result.json) · [복구](dev/svelte-web.json) |
| Android 37.1 ARM64 AVD | [출석](vue/android-rspack/result.json) · [복구](dev/vue-android.json) | [출석](svelte/android-rspack/result.json) · [복구](dev/svelte-android.json) |
| iPhone 17 Pro iOS 26.2 Simulator | [출석](vue/ios-rspack/result.json) · [복구](dev/vue-ios.json) | [출석](svelte/ios-rspack/result.json) · [복구](dev/svelte-ios.json) |

- [비개발 30단계](builds.txt)의 [원본과 결과 해시](matrix.json)를 확인했다. [Vite의 같은 예제](../x16-frameworks-2026-12-28/README.md)와 DOM·OS 트리 JSON을 구조로 비교한 30쌍이 일치했다. 같은 Rspack에서 Vue와 Svelte의 [화면 비교](pixels.txt)는 웹에서 일치했다. Android의 차이는 y=21~52, iOS는 초기 상태 표시줄과 입력 커서 영역에 국한됐다.
- [개발 42단계](dev.txt)에서 CSS 배경 변경 후 번호 73과 노드가 유지됐다. 구문 오류는 마지막 정상 화면을 유지했고 스크립트에서 발생시킨 예외는 원본 2행으로 돌아왔다. 컴포넌트 코드를 바꾸면 새 문서 또는 프로세스가 열린다. [JS 검사](tests.txt)는 135개, 별도 프로덕션 실행은 34개였다. 앱 상태를 유지하는 JS 교체, 모든 SFC 문법, 실기기와 일반 사용자 설정은 검증 범위 밖이다.

## 재현

전용 가상 기기와 해당 Simulator 전용 idb 소켓으로 실행한다. 빌드와 개발 검사 경로는 각각 새 디렉터리다.

```sh
node packages/cli/scripts/check-frameworks.mjs "$OUT" "$SERIAL" "$UDID" "$SOCKET" rspack
node packages/cli/scripts/check-framework-dev.mjs "$DEV" "$SERIAL" "$UDID" "$SOCKET" rspack
d=spec/internal/evidence/x03-frameworks-2026-12-28
node packages/cli/scripts/check-frameworks.mjs "$d" --verify rspack
xcrun swift "$d/compare.swift" "$d"
```
