# X03 · 의존성 설치 경로와 Vue 번들 순서

2026-12-30 KST · 0.1.0-draft · [사전 비교](../../../../plan/x03-vue-module-order.md) · [CLI 계약](../../../api/cli.md#번들러-선택) · [앱 입력](../../../../packages/cli/scripts/vue-order/input.mjs)

## 설치 위치에 따른 차이

98557d2a3에서 Vue 3.5.48 런타임을 복사하고 Rspack 2.2.7과 같은 앱으로 비교했다. [설치 구성](../../../../packages/cli/scripts/vue-order/layout.mjs)에서 a는 패키지 경로가 로더보다 사전순으로 앞서고 z는 뒤에 온다. Node 24.20.0과 고정된 Bun 의존성을 사용했다.

Rspack이 모듈 선언을 정렬할 때 Vue 컴포넌트의 식별자 앞에 로더의 절대 경로가 붙었다. 설치 위치에 따라 컴포넌트와 런타임이 자리를 바꿨다. 모듈 번호가 같아도 JS와 소스맵이 달라졌다. ESM 형식을 강제한 첫 실험에서는 사용하지 않는 함수 인수의 이름도 바뀌었다. 최종 구현은 기존 파싱 방식을 유지하고 해석한 로더가 해당 컴포넌트 로더 하나인 경우에만 식별자의 앞부분을 고정한다.

[비교 빌드 24개](builds.json)의 웹·Android·iOS와 개발·프로덕션 여섯 조합 모두 a와 z의 JS, 소스맵이 달랐다. 수정 뒤에는 여섯 조합 모두 기존 a의 파일과 바이트 단위로 일치한다. 아래 값은 프로덕션 SHA-256의 앞 8자리다.

| 대상 | a의 JS | 변경 전 z의 JS | 변경 후 z의 JS | 변경 후 두 소스맵 |
| --- | --- | --- | --- | --- |
| 웹 | 34186e77 | 709935da | 34186e77 | 7d428818 |
| Android·iOS | 770f4c5f | 0a303062 | 770f4c5f | 3859adba |

[경계 검사](../../../../packages/cli/test/rspack-vue-order.test.mjs)는 같은 이름의 하위 컴포넌트 두 개, 한글 경로, 확장자 없는 가져오기, 값 변경, 구문 오류의 위치를 확인한다. Rspack 보고서에서는 절대 경로를 표시 이름으로 바꾼 뒤 정렬한다.

## 앱 실행

CLI로 빌드한 앱의 JS, 소스맵과 HTML을 읽어 두 위치의 프로덕션 파일과 대조한 뒤 화면의 버튼을 두 번 눌렀다. [Chrome 159](web-2.png), [Android 17 ARM64 AVD](android-2.png), [iOS 26.2 ARM64 Simulator](ios-2.png)에서 버튼 이름이 모두 선택 원본 0, 1, 2 순서로 바뀌었다. 변경 전 앱의 화면, 실기기와 성능은 이 비교에 포함하지 않았다.

## React 그래프 대조

[Android용 앱 6개](graphs.json)는 [동적 가져오기 예제](../../../../packages/cli/examples/chunks/App.jsx)로 만들었다. before는 98557d2a3의 일반 설치, local과 linked는 수정 후의 일반 설치와 같은 내용의 외부 node_modules에 연결한 설치다. 비교용 사본에 Cargo.toml이 빠졌던 초기 시도는 제외하고 Android 패키징을 마친 결과만 썼다.

- Rspack은 JS 세 개와 CSS 하나로 458,283바이트, Vite는 JS 두 개와 CSS 하나로 375,422바이트다. 각 번들러 안에서 변경 전후의 객체와 소스맵이 모두 같았다. 매번 발급하는 snapshotId를 제외한 매니페스트도 같았다.
- 이 크기는 그래프의 원본 객체 합계다. 압축이나 이전 버전 재사용을 적용한 OTA 전송량은 측정하지 않았다. Vue 단일 번들은 React의 그래프 비교와 별개다.

## 재현

[수집 도구](../../../../packages/cli/scripts/vue-order/collect.mjs)는 변경 전 소스와 변경 후 CLI로 만든 web, android, ios 출력, 빈 작업 폴더와 새 기록 경로를 받는다. 앱은 input.mjs의 writeApp으로 만들고 세 대상에 build --bundler rspack을 실행한다. 모바일은 전용 AVD와 Simulator, idb를 사용한다. [그래프 기록](../../../../packages/cli/scripts/vue-order/graphs.mjs)은 각 설치에서 graph --embed --platform android로 생성한다. 앱 ID는 net.example.test, 런타임은 runtime:order를 사용했다.

```sh
scripts=packages/cli/scripts/vue-order
node "$scripts/collect.mjs" "$before" "$apps" "$scratch" "$out" "$android" "$ios" "$socket"
node "$scripts/graphs.mjs" "$out/graphs.json" \
  "$beforeRspack" "$localRspack" "$linkedRspack" "$beforeVite" "$localVite" "$linkedVite"
node "$scripts/verify.mjs" "$out"
node --test packages/cli/test/rspack.test.mjs packages/cli/test/rspack-vue-order.test.mjs
```
