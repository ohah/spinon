# C11.4 `minmax(calc(), max-content)` 뺄셈 사전 비교

## 입력과 환경

- 기준 구현: HeadlessChrome 159.0.8154.108, macOS 26.5.1
- 실행 도구: agent-browser 0.31.1
- viewport: 1280×633 CSS px, DPR 1
- 고정 입력: [`input.html`](./input.html)
- 입력 SHA-256: `bad5be07dd3764acdfb2c926308032cdf3aab82d10aeada4657752a58fbb6adf`
- CSSOM·DOMRect 관측: [`chrome-159-observation.json`](./chrome-159-observation.json)

관측은 두 식 `calc(200% - 4px)`/`calc(200% - 2px)` 및 `calc(20px - 20%)`를 열·행 축과 cyclic `max-content`·definite 10px 크기에 각각 적용한 8개 scene이다. 각 Grid에는 ID가 있는 직접 item 하나와 ID가 있는 10×10px payload 하나가 있다. font·외부 resource·다른 track·gap은 사용하지 않는다.

## 기준 결과

- `calc(200% - 4px)` 열 track은 16px, `calc(200% - 2px)` 행 track은 18px이다.
- `calc(20px - 20%)` 열·행 track은 각각 18px이다.
- 모든 root는 10×10px이며 해당 item은 계산된 track 크기까지 늘어난다.
- definite와 cyclic scene의 측정값은 이 고정 입력에서 일치한다.

## 한계

이 자료는 Chrome CSSOM·DOMRect oracle만 고정한다. Spinon parser의 typed AST, cascade admission, Taffy/layout, RuntimeSession, Android/iOS 앱, GPU surface pixel, WPT 및 일반 CSS Grid 적합성을 검증하지 않았다. 계산식이 다른 basis·track topology에서 맞다는 증거로 확대하지 않는다. `minmax(calc(200% - 4px), max-content)` 등의 허용 여부는 CSS Grid의 track-size grammar와 minmax floor 규칙을 참고하되, 이 고정 scene 결과만으로 보편 지원을 주장하지 않는다. [CSS Grid Layout Module Level 1 §7.2.1](https://www.w3.org/TR/css-grid-1/#track-sizes)
