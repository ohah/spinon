# X07 · 같은 파일명을 가진 하위 컴포넌트 진단

2026-12-28 · 0.1.0-draft · [계획](../../../../plan/x07-nested.md) · [명령](../../../api/cli.md#vue와-svelte-프로젝트) · [동작 검사](../../../../packages/cli/scripts/check-framework-dev.mjs) · [원본 위치 테스트](../../../../packages/cli/test/nested-diagnostics.test.mjs)

Node 24.20.0의 개발 서버에서 진입 파일이 other/Panel을, 이 파일이 card/Panel을 불러온다. 실제 입력 화면은 card/Panel이며 같은 폴더의 label.js를 가져온다. Vite 8.3.1과 Rspack 2.2.7에서 Chrome 159, Android 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 시뮬레이터를 사용했다. 전용 기기와 SPINON_SIM_DEVICE_SET, idb 소켓, 빌드용 V8을 준비하고 새 결과 경로로 실행한다.

```sh
node --test packages/cli/test/nested-diagnostics.test.mjs
node packages/cli/scripts/check-framework-dev.mjs "$OUT/vite" "$AVD" "$SIMULATOR" "$IDB_SOCKET" vite --nested
node packages/cli/scripts/check-framework-dev.mjs "$OUT/rspack" "$AVD" "$SIMULATOR" "$IDB_SOCKET" rspack --nested
```

| 구성 | 웹 | Android | iOS |
|---|---|---|---|
| Vue 3.5.48 · Vite | [이벤트](vite/vue-web.json) | [이벤트](vite/vue-android.json) · [빌드](vite/vue-android-build.png) | [이벤트](vite/vue-ios.json) · [실행](vite/vue-ios-runtime.png) |
| Svelte 5.63.0 · Vite | [이벤트](vite/svelte-web.json) | [이벤트](vite/svelte-android.json) · [실행](vite/svelte-android-runtime.png) | [이벤트](vite/svelte-ios.json) · [빌드](vite/svelte-ios-build.png) |
| Vue · Rspack | [이벤트](rspack/vue-web.json) | [이벤트](rspack/vue-android.json) · [실행](rspack/vue-android-runtime.png) | [이벤트](rspack/vue-ios.json) · [빌드](rspack/vue-ios-build.png) |
| Svelte · Rspack | [이벤트](rspack/svelte-web.json) | [이벤트](rspack/svelte-android.json) · [빌드](rspack/svelte-android-build.png) | [이벤트](rspack/svelte-ios.json) · [실행](rspack/svelte-ios-runtime.png) |

1. 입력 73과 버튼 상태를 확인한 뒤 App.css만 바꾼다. 색상이 바뀌어도 문서·프로세스, 입력 노드와 값은 유지된다.
2. label.js의 3행 22열을 틀리면 기존 화면을 계속 쓴다. CLI는 card/label.js, 브라우저와 OS의 경고는 label.js:3:22를 가리킨다. 저장한 뒤 새 문서의 수정한 제목과 초기화된 입력을 본다.
3. 안쪽 Panel의 스크립트 2행에서 예외를 일으킨다. CLI는 card/Panel의 해당 확장자와 원본 위치를, 오류 화면은 마지막 파일 이름과 행·열만 보인다. 의도적으로 보낸 예외 본문이 화면에 포함되지 않는다. 다시 저장한 뒤 정상 화면을 읽고 세션 종료를 확인한다.

이전 Vite는 하위 JS가 실패하면 진입 파일로 대체했다. Vue 스크립트 구문 위치의 열과 행도 사라졌다. 이제 번들러의 해당 파일과 원본 구문 분석 결과를 연결한다. Rspack은 Svelte 원본 맵의 파일명만 받아 같은 이름의 파일을 구분할 수 없었다. 컴포넌트 경로를 맵에 보존했다. 별도 구문 테스트에서 스크립트는 3행 14열, 템플릿 표현식은 Vue 6행 7열, Svelte 5행 13열이다. 두 템플릿 컴파일러의 위치 기준이 다르다. 임의 전처리기, 생성된 모든 표현식의 실행 위치와 실기기는 확인하지 않았다.
