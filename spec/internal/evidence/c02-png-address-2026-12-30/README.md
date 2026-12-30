# C02 · 모듈 기준 PNG 주소

2026-12-30 · macOS arm64 · Chrome 159.0.8154.113 · Node 24.20.0 · Vite 8.3.1 · Rspack 2.2.7 · [계획](../../../../plan/c02-png-address.md) · [동작 범위](../../0125-graph-png.md#모듈-기준-png-주소)

[독립 HTML과 React 앱](../../../../packages/cli/scripts/png-address/fixture.mjs)이 버튼을 누르면 하위 모듈에서 상위 폴더의 tile.png 주소를 읽는다. 2041a5dcb에 수집기만 넣은 before.json과 변경 후 after.json에서 각각 같은 Chrome으로 기준과 웹 빌드 네 개를 열고, 기본 가져오기와 주소 표기를 두 도구의 세 대상에서 빌드했다.

| 관찰 | 변경 전 주소 표기 | 변경 후 주소 표기 |
| --- | --- | --- |
| 원본 요청 | 여섯 빌드에서 누락 | ui/asset.ts 1행 37열, 종류 url |
| 웹 | 클릭 뒤에 지연 JS가 PNG 데이터를 포함 | 기본 가져오기와 같은 지연 JS 파일명, 네 칸의 색과 투명도 일치 |
| Vite Android·iOS | JS에 데이터 포함, 이미지 객체 없음 | 지연 청크 하나가 원본 PNG를 소유 |
| Rspack Android·iOS | PNG가 연결되지만 URL 생성자 호출이 남음 | 지연 소속 유지, 생성자 호출 없음 |

기준 페이지는 클릭 후 ui/asset.js와 PNG를 요청했다. 두 웹 빌드의 각 표기는 클릭 후 JS 한 파일을 요청했다. 캔버스에서 읽은 2×2 RGBA는 왼쪽 위부터 빨강·초록·파랑·알파 128의 노랑이다. 두 모바일 대상은 PNG 원본의 SHA-256과 자원 소속을 확인했다. [별도 회귀 검사](../../../../packages/cli/test/graph-png-address.test.mjs)에서는 PNG만 바꿔 모바일의 파일별 해시 중 이미지 하나만 바뀌고 소스맵에 원문이 남는지 대조한다.

## 재현

첫 명령은 저장된 관찰을 검증한다. 다음 두 명령은 실제 빌드와 새 Chrome 세션을 사용한다. 마지막 명령에는 아직 없는 결과 파일을 지정한다.

```sh
node packages/cli/scripts/png-address/verify.mjs spec/internal/evidence/c02-png-address-2026-12-30
node --test packages/cli/test/graph-png-address.test.mjs
node packages/cli/scripts/png-address/capture.mjs /tmp/spinon-png-address.json
```

모바일 실기기나 OTA 설치를 실행한 기록은 포함하지 않았다. 계산형 URL과 외부 네트워크의 동작도 이 결과에서 판정하지 않는다.
