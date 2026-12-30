# C02 · 로컬 클래스 조합 비교

2026-12-30 · [사전 기준](../../../../plan/c02-style-composes.md) · [클래스 조합](../../0134-style-import.md#같은-파일의-클래스-조합)

macOS ARM64에서 Node 24.20.0과 저장소가 지정한 Vite 8.3.1, Rspack 2.2.7을 사용했다. [입력과 전후 결과](comparison.json)의 before는 729e66f4d의 모듈 변환이다. Vite의 preprocessCSS는 generateScopedName을 spm_4_card_[local]로 설정했다.

- 지원하는 다섯 경우는 순서와 반복 횟수까지 Vite와 일치한다. 앞에 선언이 없거나 상태 선택자가 붙은 두 경우는 양쪽에서 거절한다. Vite가 키를 한 번 더 붙이는 자기 참조와 앞의 클래스를 다시 조합하는 순환 두 경우는 Spinon에서 BUILD다.
- [Chrome 159와 Android·iOS의 그래프](observation.json)에서 featured 하나로 card, box와 ink를 적용했다. Chrome의 독립 화면과 두 번들러의 웹 화면에서 색은 초록이고 높이는 32px이다. 여백을 9px에서 27px로 바꾸면 왼쪽은 17px에서 35px로 이동하고 다른 파일의 card는 바뀌지 않는다. 두 위치 모두 CSS의 원래 선언 순서를 따른다.
- 네 모바일 조합에서 변경된 객체는 spm-card.css 하나다. 원본 122바이트에서 gzip으로 19바이트가 줄었다. 서명 전송 파일의 본문은 103바이트이고 전체는 Android 2,080바이트와 iOS 2,072바이트다. 파일 크기와 같은 상한에서는 저장했고 1바이트 낮으면 Size로 중단했다. 초기 측정 도구는 압축 전후 길이를 같은 것으로 가정해 103과 122의 비교에서 실패했다. 본문에 절감량을 더해 원본과 비교하도록 고치고 기존 PNG와 조합 없는 스타일도 다시 실행했다.
- [자동 검사](../../../../packages/cli/test/css-classes.test.mjs)에서 조합 대상만 바꾸면 JS가 바뀌고 CSS 및 배경 PNG 참조는 유지된다. 멤버를 두 번씩 이어 가는 경우와 파일 간 합계 한도를 확인했다. 단말에서의 설치와 화면은 확인하지 않았다.

## 재현

```sh
node --test packages/cli/test/css-classes.test.mjs
CARGO_INCREMENTAL=0 node tools/css-reference/script-styles.mjs --classes --compose --packet
```
