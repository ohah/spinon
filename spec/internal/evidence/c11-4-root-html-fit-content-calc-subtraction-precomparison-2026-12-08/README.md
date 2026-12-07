# Root HTML `fit-content(calc(% - px))` 사전 비교

## 비교 조건

- 기준 브라우저: Google Chrome `158.0.8127.108`, HeadlessChrome user agent
- 실행 파일: `/Applications/Google Chrome.app/Contents/MacOS/Google Chrome`
- 실행 파일 SHA-256: `ba5c0957218608175ae9a97f6641b9ba6228cda4c32145e79b07a4a511ba3065`
- 환경: macOS `26.5.1`, `arm64`, viewport `1280×633` CSS px, DPR `1`
- fixture: [`fixture.html`](./fixture.html), SHA-256 `c786d7e342a0c226a1360e933902d7fb1696fca122240649d7efacbcd6231d7c`
- 관측 원본: [`chrome-observation.json`](./chrome-observation.json), SHA-256 `0d4533d29df15ee8a7c6835d7773692648b91169daffb20c104f9769a27d5fe1`
- 화면: [`chrome.png`](./chrome.png), SHA-256 `248d4d9861decfa5b6a77d66515c3c8fae6589f54e803f2c274c7187349cc374`

## 관측 결과

| 장면 | 계산 cap | Chrome used track | Grid item | 직접 자식 |
|---|---:|---:|---:|---:|
| cyclic column | `50% - 4px` | `21px` | `21×20px` | `50×20px` |
| cyclic row | `50% - 2px` | `18px` | `20×18px` | `20×40px` |
| definite column | `50% - 4px` | `16px` | `16×20px` | `50×20px` |
| definite small | `50% - 4px` | `1px` | `1×20px` | `20×20px` |
| zero cap | `40% - 4px` | `0px` | `0×20px` | `20×20px` |
| negative resolved cap | `20% - 4px` | `0px` | `0×20px` | `20×20px` |
| equivalent reversed-order alias | `-4px + 50%` | `16px` | `16×20px` | `50×20px` |
| fixed minimum floor | `50% - 4px` | first track `50px`, second starts at `x=50px` | first item `50×20px` | second item `10×20px` |

이 fixture에는 총 여덟 oracle case가 있다: 기본 geometry 여섯, equivalent reversed-order alias 하나, fixed-minimum floor 하나. 장면 frame의 원시 viewport 좌표·computed track은 `chrome-observation.json`에 보존했다. 관측한 음수 cap은 used track에서 0px로 제한되고, 별도 fixed-minimum 장면에서는 `16px` cap보다 큰 `50px` minimum contribution이 track을 50px로 유지한다. `calc(-4px + 50%)`도 같은 결과 16px를 내는 유효한 CSS 입력이다. [Stylo typed-AST 관측](./stylo-typed-ast-observation.md)은 두 author 표기가 같은 canonical AST로 정규화되는 것을 보였으므로, 계획은 두 표기를 모두 지원 입력으로 다룬다. 이 비교는 Chrome DOM geometry와 cascade typed-AST 관측만 다룬다. Spinon layout 결과, Android/iOS 표면, WPT 적합성 또는 전체 CSS Grid 동작을 증명하지 않는다.
