# Chrome 기준 관찰

## 입력과 실행 환경

- 실행 파일: `/Applications/Google Chrome.app/Contents/MacOS/Google Chrome`
- 버전: `Google Chrome 158.0.8127.89`
- 실행 파일 SHA-256: `730b301760e6edd2455ed8adaf020114b33f144ae7eb3a347c7de7716070eab5`
- 브라우저 자동화: Agent Browser `0.31.1`; 위 Chrome 실행 파일을 `--headless=new`로 시작
- 전체 UA Client Hints: Chromium `158.0.8127.89`, Google Chrome `158.0.8127.89`, macOS
- viewport: `1280×633` CSS px, DPR `1`
- fixture SHA-256: `27af65b3d25c2366d6c19f8c6135aa377abb850e41ebad7db21542f95d94a9b3`
- 자동화 원시 출력: [chrome-capture.json](./chrome-capture.json)

fixture의 색상은 제한 Root HTML 경로에서 거부되는 `background` shorthand 대신 같은 8-bit sRGB 값의 `background-color`로 지정했다. scene 간격은 profile이 거부하는 nonzero margin 대신 기본 block 흐름으로 구성했다. cyclic column 장면은 `grid-template-rows:auto`를 유지하고 `height:20px`를 지정했다. 높이는 고정해 반대 축 basis admission을 충족하면서 auto row의 실제 track sizing을 검사한다.

## 관찰 geometry

| 장면 | Root | Grid item | 고정 content | computed columns | computed rows |
| --- | --- | --- | --- | --- | --- |
| cyclic column | `[0,0,50,20]` | `[0,0,29,20]` | `[0,0,50,20]` | `29px` | `20px` |
| cyclic row | `[0,20,20,40]` | `[0,20,20,22]` | `[0,20,20,40]` | `20px` | `22px` |
| definite column | `[0,60,40,20]` | `[0,60,24,20]` | `[0,60,50,20]` | `24px` | `20px` |
| definite small | `[0,80,10,20]` | `[0,80,9,20]` | `[0,80,20,20]` | `9px` | `20px` |

좌표 배열 순서는 `[x,y,width,height]`다. 이는 Chrome DOM geometry 기준이며 Spinon runtime 결과, Android/iOS surface pixel 또는 WPT 적합성 결과가 아니다.
