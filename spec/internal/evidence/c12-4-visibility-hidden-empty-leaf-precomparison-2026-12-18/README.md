# C12.4 빈 leaf `visibility:hidden` · Chrome 사전 비교

고정 fixture를 Chrome for Testing `154.0.8037.98` mac-arm64에서 viewport `120×80` CSS px, DPR 1로 열었다. Agent Browser를 localhost CDP로 이 Chrome에 연결해 DOM 관측과 화면 캡처를 수집했다.

| 항목 | 관측 |
|---|---|
| hidden box | computed `visibility:hidden`, frame `(8,8,40,40)` |
| hidden center | root 배경과 동일한 RGB `(17,17,17)` |
| visible box | computed `visibility:visible`, frame `(64,8,40,40)` |
| visible center | 초록 RGB `(0,255,0)` |
| 보조 hit 관측 | hidden center `root`, visible center `visible` |

- [고정 JSON](observation.json)
- [Chrome screenshot](chrome-154-viewport.png)
- [고정 입력](../../../../tests/fixtures/css/c12/visibility-hidden-empty-leaf.html)
- [계획](../../../../plan/c12-4-visibility-hidden-empty-leaf.md)

실행 파일은 기존 C12.4 기준과 버전 문자열은 같지만 배포 형태가 다른 Chrome for Testing이다. archive/executable hash는 JSON에 고정했다. 이 비교는 독립 브라우저 관측일 뿐 Spinon 구현·WPT 결과가 아니며, `elementFromPoint()`는 보조 관측으로만 쓴다.
