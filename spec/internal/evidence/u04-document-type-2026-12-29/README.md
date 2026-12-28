# U04 · 한글 줄바꿈과 문단 방향, 이모지

2026-12-29 KST · 0.1.0-draft · [계획](../../../../plan/u04-document-type.md) · [문단 방향](../../../api/cli.md#문단의-방향) · [렌더링 계약](../../0081-c04-12-root-html-default-runtime.md#문단의-색-글자)

## 입력과 결과

Node 24.20.0, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7의 개발용 [문서 앱](../../../../packages/cli/examples/type/App.jsx)을 설치했다. [스타일](../../../../packages/cli/examples/type/App.css)은 같은 320px 폭에서 두 단어가 있는 문단만 152px와 300px 사이에서 바꾼다. 버튼을 세 번 눌렀다. [기본 결과](results.jsonl)는 24장면, 문단 192개와 버튼 24개다. 각 폴더의 build.json에 입력과 번들의 해시, stage-0부터 stage-3까지 JSON에 장면과 접근성 정보 또는 DOM과 Range, 같은 이름의 PNG에 화면을 보관했다.

| 환경 | 넓히고 방향을 바꾼 화면 | 문단 높이 순서 | 배치 최대 오차 | DOM 또는 접근성 최대 오차 | 이모지의 노란 픽셀 |
|---|---|---|---|---|---|
| Chrome 159, 360×640 | [Vite](vite/web/stage-1.png) · [Rspack](rspack/web/stage-1.png) | 64, 32, 64, 32 | 0 | 0 | 267 |
| Android 37.1 ARM64 AVD, 2.625배 | [Vite](vite/android/stage-1.png) · [Rspack](rspack/android/stage-1.png) | 64, 32, 64, 32 | 0 | 0.191 미만 | 3,697 |
| iPhone 17 Pro, iOS 26.2 Simulator, 3배 | [Vite](vite/ios/stage-1.png) · [Rspack](rspack/ios/stage-1.png) | 64, 32, 64, 32 | 0 | 0 | 2,398 |

크기와 오차 단위는 CSS px다. 글꼴 이름을 못 찾은 줄과 직접 지정한 줄의 픽셀이 같았다. 가·한·東·京은 네 그림이 서로 달랐다. 아랍어는 앞 단어가 오른쪽, 영어는 앞 단어가 왼쪽에 남았다. div에서 방향을 물려받은 영어 문단도 정렬되는 쪽만 바뀌었다. 한글과 영문 사이의 이모지는 노란 픽셀과 어두운 픽셀이 함께 있었다. 웹은 DOM 순서, 모바일은 OS 접근성 트리의 원문과 버튼 상태를 대조했다. 화면 낭독기의 음성, 실기기, 다른 글꼴과 모든 문자 조합은 시험하지 않았다.

## 발견한 문제와 재검사

모바일은 처음에 dir 키가 있는 문서를 거부했다. 공용 렌더러의 검사와 해제 처리를 고치고 React, Vue, Svelte의 속성 시험 및 [기존 비동기 앱](../u04-async-2026-12-29/README.md)을 다시 검사했다. 모바일에서 색 마스크를 거부하던 경로도 고쳤다. 처음에는 Android에서 이모지 자리가 비었고 iOS에서는 이모지만 0으로 바꾸면 첫 실행 오류가 사라졌다.

중간 구현에서 iOS가 글자와 접근성 이름을 유지하고도 [8장 중 6장](before/results.json)에 이모지 픽셀이 없었다. [비어 있는 줄](before/vite/ios/stage-0.png)과 [그려진 줄](before/rspack/ios/stage-1.png)을 보관했다. 이 시점에는 색 비트맵을 전달해도 Swash만으로는 iOS에서 안정적인 그림을 얻지 못했다. 빈 그림이 생기는 내부 원인은 특정하지 못했다. 최종 앱은 해당 글자만 Android Canvas와 iOS CoreText로 그린다. iOS를 두 번 더 새로 설치한 [두 번째](repeat2/results.jsonl)와 [세 번째](repeat3/results.jsonl)까지 24장 모두 통과했다. 발생 빈도나 모든 iOS 버전에 대한 결론은 내리지 않는다.

[GPU 픽셀 읽기](../../../../crates/spinon-render-wgpu/src/readback_tests/color_glyphs.rs), [잘림의 알파](../../../../crates/spinon-render/src/runtime/ink_tests.rs), [바이트 순서와 콜백 실패](../../../../crates/spinon-text-layout/src/engine/emoji.rs)를 확인했다. 임시 복사본에서 라벨 순서, 화면 위치, 노드 번호, 방향, 화면 파일을 하나씩 바꾸면 검사가 실패했다. 기존 터치 검사가 Activity 원본 변경을 잡아 이모지 처리를 전용 클래스로 분리하고 이전 원본과 검사기를 유지했다.

## 반복 방법

[수집 명령](../../../../packages/cli/scripts/check-css-counter.mjs)의 인자는 새 결과 디렉터리, 번들러, 플랫폼, 기기 번호, idb 소켓, type 순서다. Chrome에서는 기기와 소켓 대신 각각 `-`를 사용한다. 모바일은 실행 전용 AVD와 Simulator를 쓴다. 보관 자료는 아래 명령으로 읽는다. 마지막 명령은 수정 전 실패를 재현한다.

```sh
d=spec/internal/evidence/u04-document-type-2026-12-29
node packages/cli/scripts/type/verify.mjs "$d"
node packages/cli/scripts/type/verify.mjs "$d/repeat2" ios
node packages/cli/scripts/type/verify.mjs "$d/repeat3" ios
node packages/cli/scripts/type/verify.mjs "$d/before" ios
```
