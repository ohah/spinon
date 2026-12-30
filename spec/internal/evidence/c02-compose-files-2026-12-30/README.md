# 다른 파일에서 가져온 클래스와 CSS 순서

2026-12-30 · macOS arm64 · Node 24.20.0 · Vite 8.3.1 · Chrome 159.0.8154.113 · [계획과 판정 기준](../../../../plan/c02-compose-files.md)

## 같은 이름의 펼침과 파일의 적용 순서

[변경 전후 입력과 결과](comparison.json)에는 base와 theme의 원문, card의 네 가지 원문과 각각의 내보내기를 남겼다. 1e19e84e1은 두 번들러 모두 card의 1행 7열에서 BUILD를 반환했다. 변경 후 두 번들러에서 기본 클래스와 조합한 이름의 목록이 Vite의 preprocessCSS와 4건 모두 같았다. 비교할 때 Vite의 generateScopedName에 같은 이름 규칙을 지정했다.

마지막 입력에서 theme과 card가 모두 base를 참조한다. 비교한 Vite 출력은 theme, base, card 순서였다. Spinon은 두 번들러에서 base, theme, card를 한 번씩 적용했다. [브라우저와 모바일 출력](observation.json)에서는 base와 theme이 같은 우선순위로 다른 색을 지정한다. 독립 HTML에서 base가 먼저 오면 녹색, 나중에 오면 빨간색이다. 두 번들러의 웹 출력은 모두 녹색이었다. 여백 9px와 27px에서 x는 17과 35, 너비는 295와 277, 높이는 모두 32였다. 화면 너비는 320 CSS 픽셀이다.

## 서명 파일 한 개의 실제 크기

| 대상 | 바뀐 자원 | 원본 바이트 | 압축 뒤 | 메타데이터 | 파일 바이트 |
| --- | --- | ---: | ---: | ---: | ---: |
| Android | spm-base.css | 181 | 164 | 2,736 | 2,900 |
| iOS | spm-base.css | 181 | 164 | 2,728 | 2,892 |

Vite와 Rspack으로 Android·iOS 그래프를 각각 만들었다. 여백만 바꿀 때 PNG와 JS 객체는 모두 재사용했다. 기준 그래프와 새 그래프에서 로컬 서명 파일을 만들고 실측 크기와 같은 한도에서 성공, 1바이트 작은 한도에서 Size 거부를 확인했다. 네트워크 재시도, 기기 설치와 모바일 화면은 측정하지 않았다.

## 다시 확인하기

```sh
node --test packages/cli/test/css-compose-files.test.mjs packages/cli/test/css-classes.test.mjs
node tools/css-reference/script-styles.mjs --files --packet
```

첫 명령은 Vite와 키를 대조하고 누락·중복·순환·공유 한도·원본 위치·배경 PNG·개발 모드 변경을 검사한다. 두 번째 명령은 별도 HTML과 웹 출력을 Chrome에서 비교하고 모바일 그래프와 로컬 파일 크기를 출력한다. 임시 키는 저장하지 않는다.
