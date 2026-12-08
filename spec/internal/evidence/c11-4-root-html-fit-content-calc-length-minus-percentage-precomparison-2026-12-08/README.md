# C11.4 `fit-content(calc(px - %))` 사전 비교

## 판정 범위

이 자료는 Google Chrome 158의 고정 Root HTML Grid 장면과 Stylo cascade의 typed AST를 관찰한다. `fit-content(calc(<length> - <percentage>))`가 CSS에서 유효한 입력인지, 계산된 track과 frame이 어떤 값인지 기록한다. Spinon 제품 지원·WPT 적합성·모바일 실행을 증명하지 않는다.

## 고정 입력과 환경

- HTML 입력: [`fixture.html`](./fixture.html), SHA-256은 [`SHA256SUMS.txt`](./SHA256SUMS.txt)에 기록한다.
- 브라우저 원본: Agent Browser로 연 Google Chrome `158.0.8127.108`, macOS `26.5.1` arm64, viewport `1280×633`, DPR `1`.
- Chrome 실행 파일: `/Applications/Google Chrome.app/Contents/MacOS/Google Chrome`, SHA-256 `ba5c0957218608175ae9a97f6641b9ba6228cda4c32145e79b07a4a511ba3065`.
- CDP `/json/version`: Chrome `158.0.8127.108`, V8 `15.8.62.84`, WebKit revision `5ff9b21a37fbc784561076fb23670ae4694bb605`.
- 브라우저 관측 원본: [`chrome-observation.json`](./chrome-observation.json), 화면: [`chrome.png`](./chrome.png), 환경 메타데이터: [`oracle-metadata.json`](./oracle-metadata.json).
- Stylo AST 관측은 [`stylo-typed-ast-observation.md`](./stylo-typed-ast-observation.md)와 원본 실행 로그에 기록한다.

## Chrome 관측값과 계산

표의 크기는 CSS px다. `root`는 scene 크기, `track`은 `getComputedStyle()`의 used track, `item`과 `content`는 root-relative frame이다. 기본 장면은 `min-width:0`/`min-height:0` item을 사용하므로 cap보다 큰 intrinsic content가 track을 늘리지 않는다.

| Scene | 입력의 length / percentage basis | Chrome used track | Root | Item | Content 또는 두 번째 item |
|---|---|---:|---:|---:|---:|
| `cyclic-column` | `20px - 20% × 50px` | column `10px` | `50×20` | `10×20` | content `50×20` |
| `cyclic-row` | `40px - 50% × 40px` | row `20px` | `20×40` | `20×20` | content `20×40` |
| `definite-column` | `50px - 25% × 40px` | column `40px` | `40×20` | `40×20` | content `50×20` |
| `definite-small` | `10px - 50% × 10px` | column `5px` | `10×20` | `5×20` | content `20×20` |
| `zero-cap` | `5px - 50% × 10px` | column `0px` | `10×20` | `0×20` | content `20×20` |
| `negative-cap` | `2px - 50% × 10px = -3px` | column `0px` | `10×20` | `0×20` | content `20×20` |
| `reversed-term-order` | `-25% × 40px + 50px` | column `40px` | `40×20` | `40×20` | content `50×20` |
| `fixed-min-floor` | cap `30px - 25% × 40px = 20px` | columns `50px 10px` | `40×20` | first `50×20` | second begins at `x=50`, size `10×20` |

독립 계산은 `fit-content(limit)`의 CSS Grid track sizing 식 `max(minimum, min(limit, max-content))`에 fixture의 track minimum/max-content contribution을 대입한다. 첫 일곱 scene의 minimum contribution은 0이고, 마지막 장면의 첫 item minimum contribution은 50px다. 따라서 20px cap이 그 minimum을 자르지 않는다. 0·음수 cap의 Chrome used track은 0px이며, 이 관찰만으로 다른 CSS 속성의 산술 clamp를 정당화하지 않는다.

CSSOM은 `calc(20px - 20%)`를 `calc(-20% + 20px)`처럼 표시한다. 따라서 authored term 순서를 문자열에서 복원하지 않는다.

## Stylo typed-AST 관측

기존 cascade fixture helper로 `fit-content(calc(20px - 20%))`와 동등한 `fit-content(calc(-20% + 20px))`를 검사했다. 두 입력 모두 다음 동일 AST를 냈다.

```text
FitContent(Calc(Sum([Percentage(-0.2), LengthPx(20.0)])))
```

관측에 따라 이 candidate의 양성 AST shape는 직접 두 항 `Sum([Percentage(p), LengthPx(l)])`이며 `p`는 유한한 0 이하, `l`은 유한한 0 이상이어야 한다. 이는 앞선 `% - px`의 canonical `Sum([Percentage(+p), Negate(LengthPx(l))])`와 구별한다. 다른 항 수·순서·연산·계수 형태는 구현 전 재검토 대상이며 임의 calc admission으로 확대하지 않는다.

AST 관찰은 내부 cascade 경계만 확인하며 layout·RuntimeSession·renderer는 확인하지 않는다. 원본 로그에는 처음 사용한 잘못된 test selector(0 test)와 수정된 selector의 성공(1 test)이 함께 남아 있다. 제품 source 변경은 실행 직후 원상 복구했으며 테스트 계측 코드는 커밋하지 않는다.

## 재현

```sh
agent-browser --session spinon-c114-calc-lm-20261208 open "file://$PWD/spec/internal/evidence/c11-4-root-html-fit-content-calc-length-minus-percentage-precomparison-2026-12-08/fixture.html"
agent-browser --session spinon-c114-calc-lm-20261208 eval 'JSON.stringify(window.__sceneObservation)'
```

Stylo 관측의 재현 명령은 기록된 일회성 probe를 사용했다. 현재 source에는 probe가 남아 있지 않다. 향후 제품 변경 전 회귀 테스트는 새 plan hash의 검토를 마친 뒤 계획된 테스트로 추가한다.

## 한계

- Chrome oracle은 이 고정 입력 8개만 다룬다.
- `getComputedStyle()`의 used track과 fixture frame 외에 computed style 일반 적합성, 다른 writing mode, track list, Grid placement, border/gap, item span은 관찰하지 않았다.
- Android/iOS, 기본 RuntimeSession, 앱 artifact, surface pixel, 실기기, hardware GPU, 전체 CSS Grid 및 WPT는 실행하지 않았다.
