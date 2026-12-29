# J10 · HTML 속성 이름 비교

2026-12-30 KST · 0.1.0-draft · [판정 기준](../../../../plan/j10-html-attribute-names.md) · [동작과 한도](../../0154-dom-copy.md#html-속성-이름) · [입력](../../../../packages/cli/scripts/dom/attrnames.js)

## 관찰

- 변경 전 c54d62632의 Vite 앱에서 [웹](before/vite/web-run1.json)은 32개 항목이 일치했다. [Android](before/vite/android-run1.png)와 [iOS](before/vite/ios-run1.png)는 첫 번째 한글 속성을 쓸 때 InvalidCharacterError가 발생했다. 첫 실패 후 다시 눌렀을 때도 같은 문구가 보였다. 실패 문구에는 횟수가 없어 두 번째 호출 여부까지는 구별할 수 없다.
- 수정 후 [Vite](vite/chrome.json)와 [Rspack](rspack/chrome.json) 모두 웹, Android 17 ARM64 AVD, iOS 26.2 ARM64 Simulator에서 32개 항목이 두 번 연속 일치했다. [Android](vite/android-run2.png)와 [iOS](rspack/ios-run2.png)의 화면과 접근성 기록을 함께 남겼다. 비교 기준은 표준 모드의 HeadlessChrome 159다. 최초 화면, 첫 실행, 두 번째 실행을 각각 기록했다.
- ASCII 128개를 차례로 넣어 쓰기와 조회, 삭제, 반전, dataset 대입과 값 변환 횟수를 비교했다. 빈 이름과 공백, 기호뿐 아니라 키가 비어 있을 때 data- 자체를 쓰는 경우를 구별했다. 한글 키를 선택자와 복제에서도 확인했다. 변환 도중 예외가 발생하면 앞선 변경은 남는다. 모바일 앱 안에서는 쓰기 권한이 없는 버튼, 길이 한도와 짝이 없는 대리 문자도 검사했다.
- 변경 전후 Vite의 입력, 앱 코드, 소스 맵과 HTML의 해시가 플랫폼별로 같다. Android DEX도 같다. [수집 시 패키지 대조](payload.json)에서 Android 공유 라이브러리와 iOS 실행 파일 안에 해당 코드와 HTML이 각각 한 번 있음을 확인했다. 실행 파일의 해시는 빌드마다 달라질 수 있다. 저장소 검사는 기록한 해시와 관찰값을 대조한다.
- 같은 구성으로 [속성 목록](attributes/vite/chrome.json) 25개, [이름공간](attrspace/vite/chrome.json) 28개, [사용자 데이터](dataset/vite/chrome.json) 24개, [복제](clone/vite/chrome.json) 31개도 다시 비교했다. 사용자 데이터의 화면 배율은 웹 1, Android 2.625, iOS 3이다. 실기기, 모든 XML 이름공간, 프레임워크가 받는 속성의 확장은 포함하지 않는다.

## 재현

전용 AVD와 Simulator, idb, 모바일 빌드 환경을 준비한다. 변경 전 비교에는 c54d62632의 별도 사본에 이번 check-dom.mjs와 dom/attrnames.js만 추가한다. 저장 위치는 기존 기록과 겹치지 않는 빈 디렉터리로 정한다. 아래에서 scripts는 packages/cli/scripts를 가리킨다.

```sh
# 변경 전 사본에서 실행
node "$scripts/check-dom.mjs" "$before/vite" "$android" "$ios" "$socket" vite attrnames --before-names

# 변경 후 사본에서 실행
for b in vite rspack; do
  node "$scripts/check-dom.mjs" "$after/$b" "$android" "$ios" "$socket" "$b" attrnames
  for k in attributes attrspace dataset clone; do
    mkdir -p "$after/$k"
    node "$scripts/check-dom.mjs" "$after/$k/$b" "$android" "$ios" "$socket" "$b" "$k"
  done
done
node "$scripts/dom/attribute-payload.mjs" "$after/payload.json" "$before" "$after"
mkdir -p "$after/before/vite"
cp "$before/vite/"*.json "$before/vite/"*.png "$after/before/vite/"
node "$scripts/verify-dom.mjs" "$after" attrnames
node "$scripts/dom/verify-attribute-names.mjs" "$after"
for k in attributes attrspace dataset clone; do
  node "$scripts/verify-dom.mjs" "$after/$k" "$k"
done
```

변경 전 수집기는 모바일에서 기대하는 문구만 바꿔 실행했다. 재현용 --before-names도 Vite의 이 입력에서만 같은 문구를 요구한다. 저장한 결과는 [회귀 검사](../../../../tools/ci/regression.sh)에서 다시 확인한다.
