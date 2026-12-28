# X16 · DOM 구조와 CSSOM을 포함한 실행 자료

2026-12-29 · `0.1.0-draft` · [계획](../../../../plan/x16-dom-style.md) · [시나리오와 명령](../../../0009-conformance-scenarios.md#dom-앱-일괄-검사) · [최초 9종](../x16-dom-matrix-2026-12-29/README.md)

## 저장소 판정 재검사

[기본 모드](replay.json)는 종료 코드 0, [엄격 모드](strict.json)는 2다. 12개 시나리오에서 25개 폴더, 원본 1,574개와 검사기 호출 32건을 대조했다. 36개 플랫폼 판정 중 24개 통과, 3개 실패, 3개 부분 검증, 5개 판정 차단, 1개 해당 없음이다. 버튼 교체 중 웹의 클릭과 두 모바일의 기본 글꼴 차이는 여전히 실패다. SC-CSSOM-001의 세 통과는 기존 SC-CSS-001의 글꼴 비교와 별개다.

첫 격리 복사본에서는 이전 HTML 수집 코드가 들어 있는 x16-tools 폴더가 빠져 SC-HTML-001 검사에 실패했다. 고정한 자료를 복원하고 기존 HTML 30단계와 [검사기 테스트](../../../../tools/conformance/check.test.mjs) 7개를 통과했다. 배율 교체와 파일 손실을 각각 거부한다. 최초 9종을 --verify-original로 재검사한 결과는 234행이다. 그 폴더에 --verify를 적용하면 clone 자료가 없어 종료 코드 1이다.

## 새 앱 실행

macOS ARM64, Node 24.20.0, Bun 1.4.2, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7에서 프로덕션 앱을 빌드했다. 웹은 HeadlessChrome 159, Android는 17 API 37.1 ARM64 AVD, iOS는 iPhone 17 Pro iOS 26.2 Simulator다. 입력별 Chrome 기대값을 새로 얻고 앱에서 기준과 일치하는지 두 번씩 확인했다. 상자·인라인 선언·계산값은 배율 1, 2.625, 3에서 별도로 대조한다.

6fed1abd9의 문서 앱 코드로 05시 52분부터 06시 04분 59초까지 한국 시각으로 12종 319행을 수집했다. 72개 앱의 버튼 입력 144번과 초기 상태를 포함한 화면 216장, 파일 540개를 저장하고 별도로 재검사했다. [입력별 결과](matrix.json)에 각 폴더의 파일 수와 지문을 기록했다. records 아래에 입력명·번들러별로 빌드 보고와 원본을 보관한다. 추가한 입력의 예는 [복제](records/clone/vite/chrome.json), [인라인 선언](records/inline/rspack/chrome-2.625.json), [계산값](records/computed/vite/chrome-3.json)이다. [Android 복제 화면](records/clone/rspack/android-run2.png), [웹 선언 화면](records/inline/vite/web-run2.png), [iOS 계산 화면](records/computed/rspack/ios-run2.png)을 확인할 수 있다.

```sh
p=spec/internal/evidence
bun run test:conformance:dom --verify-original "$p/x16-dom-matrix-2026-12-29"
bun run test:conformance:dom --verify "$p/x16-dom-style-2026-12-29"
bun run test:conformance
bun run test:conformance --strict
```

저장 기록의 재현만으로 새 기기에서 앱을 실행했다거나 제품이 모든 DOM·CSSOM을 지원한다고 판정할 수 없다. 실기기와 전체 CSS 속성, 접근성 발화는 미측정이다.
