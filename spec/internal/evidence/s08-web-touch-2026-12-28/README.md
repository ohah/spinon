# SC-INPUT-001 · 웹 터치 보호의 등록과 해제

2026-12-28 · 0.1.0-draft · [계획](../../../../plan/s08-web-touch.md) · [동작](../../../api/platform.md#웹-터치-중-버튼-교체) · [기본 터치와 모바일 수정 전 기록](../s08-touch-2026-12-28/README.md)

React 19.2.8의 [버튼 교체 앱](../../../../packages/cli/scripts/gesture/App.jsx)과 Chrome 159.0.8154.113의 별도 headless 프로필을 사용했다. CDP로 터치를 보내고 window에서 먼저 받은 click의 버튼이 pointerdown 버튼과 같은지, 다음 태스크에서 click이 취소된 상태인지 기록했다. document에는 실제로 도달한 터치와 클릭만 남겼다.

| Vite 8.3.1과 Rspack 2.2.7 각각 | 첫 탭 | 교체 중 180ms 접촉 | 마지막 탭 | 핸들러 제거 뒤 |
| --- | --- | --- | --- | --- |
| 두 번 등록하고 첫 해제 함수를 두 번 호출 | 1 0 0 | 1 0 0 | 1 0 1 | 1 0 1 |
| 두 번째 등록까지 해제 | 1 0 0 | 1 1 0 | 1 1 1 | 1 1 1 |

- 숫자는 처음·교체 중·최종 버튼별 누적 호출 수다. [Vite 등록](vite-on/web.json)과 [Rspack 등록](rspack-on/web.json)에서 교체 중 click은 다른 버튼을 가리켰다. 취소됐고 document에 도달하지 않았다. [Vite 해제](vite-off/web.json)와 [Rspack 해제](rspack-off/web.json)에서는 다른 버튼의 핸들러가 한 번 실행됐다. 이동 취소와 두 손가락 입력은 모두 0회다.
- [Android 17 ARM64 AVD](android/steps.json)와 [iOS 26.2 Simulator](ios/steps.json)는 Vite 빌드에 같은 모듈을 포함해 시각 입력을 확인했다. 5단계의 결과가 각 OS의 기존 [터치 처리](../../0144-button-click.md#터치-중-교체)와 같다. 모바일에는 진단용 window 리스너를 넣지 않았다.
- [등록 수명과 입력 구별](../../../../packages/platform/test/touch.test.mjs)은 Node 24.20.0의 대역으로 확인했다. 키보드·마우스·펜·스크립트 및 다른 포인터 번호를 제외하는 분기, 앱 바깥·자손·포커스 이동·취소와 중복 해제를 검사한다. [프레임워크 검사](../../../../packages/cli/test/touch.test.mjs)는 React·Vue·Svelte, 두 번들러, 웹·Android·iOS 조합의 프로덕션 JS와 원본 지도를 확인한다. Vue·Svelte의 동작, 실기기와 다른 브라우저는 이 기록에 포함하지 않는다.

## 재현과 재검사

웹 실행에는 새 출력 폴더와 Chrome 실행 파일의 절대 경로를 사용한다. 각 조합은 별도 프로필로 열린다. 모바일에서는 project.mjs의 mobile 모드로 프로젝트를 만든 뒤 [모바일 실행 방법](../s08-touch-2026-12-28/README.md#재현)에 따라 Vite로 빌드하고 실행한다.

```sh
g=packages/cli/scripts/guard
for b in vite rspack; do
  for mode in on off; do
    sh "$g/web.sh" "$work/guard-$b-$mode" "$b" "$mode" "$chrome"
  done
done
node "$g/check.mjs" "$work/evidence" --record "$work"
node "$g/mobile.mjs" "$work/evidence" --record "$work/mobile-guard"
```

저장한 결과는 다음 명령으로 확인한다. 웹 앱은 새로 빌드해 JS·지도·HTML 바이트와 지도 안의 모듈 원본까지 대조한다. 모바일은 수집 시 바이너리·빌드 파일의 해시를 비교하고 재검사에서는 저장값을 확인한다. 캡처 파일은 PNG 서명만 확인한다.

```sh
d=spec/internal/evidence/s08-web-touch-2026-12-28
node packages/cli/scripts/guard/check.mjs "$d" --verify
node packages/cli/scripts/guard/mobile.mjs "$d" --verify
node --test packages/platform/test/touch.test.mjs packages/cli/test/touch.test.mjs
```
