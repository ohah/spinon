# U08 · 다른 요소를 가리키는 접근성 이름

2026-12-30 KST · 0.1.0-draft · [판정 기준](../../../../plan/u08-labelled-by.md) · [문서 컨트롤](../../0109-document-controls.md#다른-요소를-가리키는-이름) · [실행 입력](../../../../packages/cli/scripts/labelled-by/App.jsx) · [재검사 결과](replay.log)

## 변경 전후

ec41fba63에서 [React·Vue·Svelte 검사 네 건](anjs-red.log)이 실패했다. 문자열 속성을 허용한 뒤 [네 건](anjs-green.log)이 통과했다. 속성 전달만 바꾸고 모바일 이름을 계산하는 Rust를 그대로 둔 Vite 비교에서는 [브라우저](before/web/0.png.txt)와 [Android](before/android/run.json) 및 [iOS](before/ios/run.json)의 이름이 각 7단계 중 5단계에서 달랐다. [Rust 검사 발췌](anrust-final.log)에는 중복 ID 순서, 이전 제출, 편집 값과 스크립트 배제, 잘못된 UTF-16, 숨긴 설명과 확장 한도를 포함했다.

| 번들러 | Chrome 159 | Android 17 ARM64 AVD | iOS 26.2 ARM64 Simulator |
| --- | --- | --- | --- |
| Vite | [일곱 단계](vite/web/run.json) | [일곱 단계](vite/android/run.json) | [일곱 단계](vite/ios/run.json) |
| Rspack | [일곱 단계](rspack/web/run.json) | [일곱 단계](rspack/android/run.json) | [일곱 단계](rspack/ios/run.json) |

각 조합에서 다음을 네 번, 진행과 자세히를 한 번씩 눌렀다. [첫 화면](vite/android/0.png)에서 ‘진행’의 이름은 ‘확인 예약’이다. [설명 변경](vite/web/1.png.txt) 뒤 ‘신청 확인’으로 바뀐다. [두 대상 제거](vite/web/2.png.txt)와 [속성 제거](vite/web/3.png.txt) 뒤에는 ‘확인’으로 돌아간다. [참조 복구](vite/web/4.png.txt) 뒤 이름을 유지하며 [마지막 화면](rspack/ios/6.png)에 버튼 1, 링크 1이 남았다. 새 조합의 42단계에서 상태, 역할, 이름과 위치 유지 검사가 통과했다. 웹 DOM의 기존 이름 속성과 별도로 접근성 트리의 문자열을 비교했다. iOS 목록은 그룹 및 중앙 좌표에서 조회한 한 행을 사용했다. 입력기의 접근성 이름이 달라져도 값으로 노출된 자리표시자는 ‘검색’이었다.

첫 iOS Vite 시도에서 [화면](launch/0.png)은 그려졌으나 1.8초 뒤 첫 [조회](launch/run.json)에서 앱과 상태 문단을 함께 확인할 수 없었다. 원인은 미확정이다. 이 시도는 42단계에서 제외했다. 수집기는 첫 iOS 조회가 비어 있을 때만 400ms 간격으로 최대 다섯 번 더 조회한다. 이후 전체 재수집에서 iOS Vite는 첫 조회에 성공했고 Rspack은 한 번 더 조회했다. 이름 불일치와 호출 실패는 재시도하지 않는다.

## 범위와 재검사

[W3C 작성 지침](https://www.w3.org/WAI/ARIA/apg/practices/names-and-descriptions/#naming_with_aria-labelledby)의 반복 참조 설명과 Chrome 159의 결과가 달랐다. [실제 트리](rspack/web/0.png.txt)의 ‘내역 내역’을 비교 기준으로 유지했다. 다른 입력기의 값을 가져오는 동작, 전체 가시성 규칙, 전체 보조 기술 탐색과 발화, 물리 기기는 검증 범위에서 제외했다. 모바일 화면은 React 문서 앱에서 수집했다. Vue·Svelte의 변경과 제거는 문서 어댑터 단위 검사다.

[수집기](../../../../packages/cli/scripts/labelled-by/run.mjs)는 비어 있는 새 경로, 번들러, 플랫폼 순서로 인자를 받는다. Android에는 전용 AVD 식별자를, iOS에는 전용 Simulator 식별자와 idb 소켓을 추가한다. 웹은 로컬 서버와 독립 브라우저 세션을 쓴다. 재검사는 저장된 화면 및 트리와 소스 지문을 대조한다.

```sh
node --test --test-name-pattern='접근성 이름의 참조|참조는 문자열만' packages/react/test/document.test.mjs packages/vue/test/document.test.mjs packages/svelte/test/document.test.mjs
cargo test --locked -p spinon-ffi --features cli-document-preview --lib
node packages/cli/scripts/labelled-by/verify.mjs spec/internal/evidence/u08-labelled-by-2026-12-30
```

E05는 플랫폼과 경로가 지정된 기록에서 당시 컨트롤 지문을 사용한다. J12 링크의 모바일 빌드 15개가 모두 동일할 때만 수집 당시 렌더러 지문을 적용한다. [비동기 재빌드](../../../../packages/cli/scripts/async/verify.mjs)는 J12 기록에 한해 [이전 렌더러](renderer.mjs.txt)를 임시 경로에 복사한다. 여섯 조합에서 산출물과 모듈, 프레임 순서를 다시 확인했다. X03·X16·J18의 종합 기록도 당시 어댑터와 수집기의 지문을 a35b1a6c8 소스로 대조했다. 이 검사는 저장한 실행의 재검사다. 현재 코드로 과거 배포 파일을 동일하게 재빌드했다는 판정은 포함하지 않는다.
