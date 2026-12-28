# S11 · 접근성 명령이 늦게 도착하는 경우

2026-12-29 · `0.1.0-draft` · [계획](../../../../plan/s11-accessibility-lifetime.md) · [계약](../../0109-document-controls.md#ios의-접근성-활성화) · [검사기](../../../../packages/cli/scripts/activation/check.mjs)

터치와 접근성 처리를 구별한 뒤 지연 요청을 넣는 [시험 코드](../../../../packages/cli/scripts/activation/activate.mm)가 이전 메서드 이름을 호출했다. fd5fb8fb8에서 [컴파일 실패](before.txt)를 재현했다. 대리자가 제품의 접근성 활성화와 같은 경로로 touch에 NO를 전달하도록 수정했다. 제품 동작과 기대값은 유지했다.

iPhone 17 Pro iOS 26.2 Simulator에서 Apple clang의 arm64 시뮬레이터 빌드, React 19.2.8의 프로덕션 번들, V8 7b50b62cb18f28617959e8452e2cd18195b38bcf를 썼다. 저장한 콜백·교체된 객체·비활성 버튼과 재요청은 거절됐다. UI가 이미 바뀐 뒤 렌더 큐로 보낸 최대 순번은 새 버튼에 전달되지 않았다. 새 버튼과 링크는 각각 한 번씩 실행됐고 문서의 버튼 클릭 캡처도 한 번이었다. 실제 VoiceOver 탐색이나 실기기 입력은 확인하지 않았다.

| 번들러 | 먼저 호출한 이전 객체 | 실행 기록 | 화면 |
| --- | --- | --- | --- |
| vite | 버튼 | [결과](vite-button/result.json) | [캡처](vite-button/result.png) |
| vite | 링크 | [결과](vite-link/result.json) | [캡처](vite-link/result.png) |
| rspack | 버튼 | [결과](rspack-button/result.json) | [캡처](rspack-button/result.png) |
| rspack | 링크 | [결과](rspack-link/result.json) | [캡처](rspack-link/result.png) |

전용 Simulator와 SPINON_SIM_DEVICE_SET을 지정하고 새 출력 폴더를 사용한다.

```sh
for b in vite rspack
do
  for first in button link
  do
    node packages/cli/scripts/activation/check.mjs "$out/$b-$first" "$sim" "$b" "$first" --queue --dom
  done
done
```
