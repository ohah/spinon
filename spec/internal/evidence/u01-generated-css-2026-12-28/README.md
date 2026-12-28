# U01 · Tailwind 생성 CSS와 문서 분석

2026-12-28 · 0.1.0-draft · [계획](../../../../plan/u01-css-analysis.md) · [분석 형식](../../../api/analysis.md#문서-css-규칙) · [기본 HTML](../../0081-c04-12-root-html-default-runtime.md#초기화-css와-규칙-묶기)

## 입력과 판정

Bun 1.4.2에서 [Tailwind 4.3.3과 CLI](../../../../spikes/tailwind-generated-css/package.json)를 동결 설치하고 생성했다. [R14 원문](../r14-tailwind-css-2026-10-16/tailwind-v4.3.3-generated.css)과 5,830바이트 모두 같았다. 그 뒤에 [고정 크기와 바깥 문서 스타일](../../../../packages/cli/scripts/utilities/App.css)을 붙였다. [예제](../../../../packages/cli/scripts/utilities/App.jsx)의 sample에는 크기만 직접 지정한다. 생성 CSS의 열 개 클래스를 붙였다 떼고 다시 붙인다.

- Node 24.20.0, Vite 8.3.1과 Rspack 2.2.7, React 19.2.8의 개발 모드 앱이다. 좁은 화면은 HeadlessChrome 159의 360×640, Android 17 ARM64 AVD(2.625배), iOS 26.2 Simulator(3배)다. 웹은 720×640과 그 상태의 hover도 비교했다.
- 각 폴더의 build.json은 dev 번들과 원본 해시, analysis.json은 별도 analyze의 출력이다. [Vite](vite/android/analysis.json)와 [Rspack](rspack/ios/analysis.json)을 포함해 여섯 분석의 CSS 결과가 같았고 HTML에 삽입된 범위와 원문이 일치했다. PostCSS 8.5.35와 Lightning CSS 1.33.0으로 스타일 규칙 56개, at-rule 12개, 선언 121개의 위치 관계와 속성·변수 이름을 비교했다. PostCSS가 선언으로도 세는 @property의 syntax와 inherits는 등록 정보로 따로 비교했다. 기준 CSS에만 있는 중첩 선언 한 묶음은 부모 @supports에 연결했다.
- typed 78개, custom 12개, unparsed 23개, unknown 8개다. 파서가 일반 선언으로 분류하지 않은 font-feature-settings 등이 있어 전체는 partial이다. 이 분류로 브라우저나 모바일의 표시 지원을 판정하지 않는다.

## 발견과 수정

처음에 [Android](before/android.txt)와 [iOS](before/ios.txt)는 빌드 뒤 첫 장면 없이 runtime-error를 냈다. 같은 CSS와 노드로 Rust의 기본 HTML 계산을 실행해 [스타일 오류 두 곳](before/diagnostics.txt)을 찾았다. 0부터 센 33행을 normal로 바꾸면 60행에서 멈췄다. 두 곳을 모두 바꿨을 때 스타일 단계를 지나고 호스트에서 한글 글리프가 없어 멈췄다. 이 호스트 실행은 최종 화면 판정에 쓰지 않았다.

[스타일 진단](../../../../crates/spinon-style/src/stylesheet_registry/font_defaults.rs)은 모든 시트와 인라인을 다시 검사해 미정의 변수의 기본 normal만 허용한다. 선언이 있는 경우와 등록, 추가 토큰, 잘못된 대체값, 중첩 한도는 [음성 대조](../../../../crates/spinon-style/src/stylo_dom/cascade/runtime_layout_tests/root_html_initial_only.rs)에서 거부했다. 원래 생성 CSS를 넣은 양쪽 모바일 앱에서 정상 표시, 탭에 의한 제거와 복원을 확인했다.

## 실제 유틸리티별 관찰

[전체 결과](results.json)는 여섯 앱의 22개 화면이다. 각 화면의 JSON에는 DOM 또는 모바일 접근성 기록과 inspect 트리가, PNG에는 캡처가 있다. 132개 상자의 좌표·크기와 22개 배경 중앙 표본은 오차가 0이었다. 키보드·스크린 리더, 실기기와 전체 화면의 픽셀 일치는 검사하지 않았다.

| 입력 | 웹 | 두 모바일 |
| --- | --- | --- |
| flex | flex와 block 전환 | 같은 전환과 복원 |
| items-center | 높이 32와 24의 두 자식 중심 y=148 | 같은 위치 |
| gap-2 | 두 자식 사이 8px | 같은 간격 |
| p-4 | 네 방향 16px | 같은 패딩 |
| rounded-md | 반지름 6px | 왼쪽 위 꼭짓점이 바깥 배경색인 것만 확인 |
| bg-brand-600 | 중앙 RGB 0·113·223 | 같은 중앙색 |
| text-white | 흰색을 자식 문단에 상속 | 계산값 일치 |
| font-semibold | 계산 굵기 600, 해제하면 400 | 실제 글꼴 굵기 미검증 |
| sm:p-6 | 720px에서 24px | 좁은 폭에서 비활성만 확인 |
| hover:bg-brand-700 | 마우스를 올리면 RGB 0·82·184 | 마우스 상태 미검증 |
| theme과 base | 변수, border-box, 여백이 반영된 배치 | 해당 예제의 배치와 색만 확인 |

[웹 넓은 폭](vite/web/wide.json)과 [hover](vite/web/hover.png), [Android 해제](rspack/android/plain.png)와 [복원](rspack/android/restored.png), [iOS 해제](vite/ios/plain.json)와 [복원](vite/ios/restored.json)을 비교할 수 있다. 모든 클래스가 함께 바뀌므로 각 선언을 단독으로 바꾼 실험은 아니다.

## 재현

저장소 루트에서 시작한다. 새 자료를 만들 때는 전용 기기와 빈 출력 폴더를 지정한다. 기존 자료만 재검사할 때는 OUT을 이 폴더로 두고 마지막 두 명령만 실행하며 analyze.mjs의 끝에 `--records-only`를 붙인다. 생성 CSS는 R14에 남긴 동일 원문으로 바꿔 쓸 수 있다.

```sh
(cd spikes/tailwind-generated-css && bun install --frozen-lockfile --ignore-scripts && bun run build:css)
CSS=spikes/tailwind-generated-css/.output/generated.css
for b in vite rspack
do
  mkdir -p "$OUT/$b"
  node packages/cli/scripts/check-css-counter.mjs "$OUT/$b/web" "$b" web web "" utilities "$CSS"
  node packages/cli/scripts/check-css-counter.mjs "$OUT/$b/android" "$b" android "$AVD" "" utilities "$CSS"
  node packages/cli/scripts/check-css-counter.mjs "$OUT/$b/ios" "$b" ios "$SIM" "$IDB_SOCKET" utilities "$CSS"
done
node packages/cli/scripts/utilities/analyze.mjs "$OUT" "$CSS"
node packages/cli/scripts/utilities/verify.mjs "$OUT" "$CSS"
```
