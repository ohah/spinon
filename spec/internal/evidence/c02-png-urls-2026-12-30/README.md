# 로컬 PNG 주소의 표기와 오류 위치

2026-12-30 · macOS arm64 · Node 24.20.0 · Chrome 159.0.8154.113 · [판정 기준](../../../../plan/c02-png-urls.md)

## 입력과 화면

[입력별 Android 빌드와 Chrome 직렬화](comparison.json)는 변경 전 f46863a9c와 변경 후 두 번들러의 결과다. 각 token을 분리한 div의 style.backgroundImage에 대입한 뒤 그 값을 읽었다. 같은 문자열을 App.css의 .tile 규칙에 넣어 문서 앱을 만들었다. Chrome은 아홉 입력을 받아들였다. Vite와 Rspack을 쓰는 Spinon은 각각 한 건에서 아홉 건으로 늘었고 모바일 출력 주소는 모두 같았다.

[웹 픽셀과 모바일 자원](chrome.json)에서 기준 HTML은 모든 위치에 큰따옴표와 ./를 쓴다. 실제 앱에는 원문을 섞어 넣었다. Chrome이 그린 8×6 영역 아홉 곳이 두 번들러에서 각각 432픽셀 모두 일치했다. 기준 픽셀은 이 실험에서 다시 캡처해 [이전 결과의 rows.reference](../c02-background-png-2026-12-30/chrome.json)와 값이 같은지 확인했다. 두 측정에서 같은 픽셀 배열은 링크로 남긴다.

Android와 iOS에서는 표기만 바꿔도 모바일 그래프의 전체 자원 목록, 객체 해시와 참조가 동일했다. 그림 내용만 바꾸면 PNG 객체 한 개만 바뀌었다. C02의 앱 출력 검증으로, 이 실험에서 실제 모바일 화면이나 전송량을 측정하지 않았다.

## 잘못된 주소

[처음 드러난 위치 오차와 수정 결과](diagnostics.json)는 주소 인식 확장 직후와 오류 위치 수정 뒤를 비교한다. 클래스가 길어지면서 열이 22에서 33으로, 두 줄에 걸친 조합 선언이 사라지면서 행이 3에서 2로 바뀌었다. 주소를 포함한 선언의 원래 시작점을 기준으로 두 번들러에서 원래 행과 열을 복구했다.

```sh
node --test packages/cli/test/graph-background.test.mjs packages/cli/test/graph-import-font.test.mjs packages/cli/test/css-classes.test.mjs packages/cli/test/css-compose-files.test.mjs
node tools/css-reference/script-styles.mjs --png
node tools/css-reference/script-styles.mjs --png --urls
```

루트의 함수명·공백·따옴표·상대 경로 조합 54건과 파일 이름 길이, 경로 이탈, 주석, 링크, 서명과 크기 제한을 확인한다. CSS Modules와 자식 스타일에서 주소가 겹쳐도 그림을 한 번만 저장하고 연결한다.
