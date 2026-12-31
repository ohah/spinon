# C20 · U06 숫자 입력의 범위와 간격

2027-01-01 · 0.1.0-draft · [값 대입](u06-number-value.md) · [입력 함수](../packages/cli/scripts/validity/number.mjs)

## 입력 그룹의 비활성 전환

첫 iOS 대조에서 fieldset의 disabled 프로퍼티를 지정해도 자손의 검사 대상 여부가 바뀌지 않았다. 속성과 프로퍼티의 양방향 반영, 첫 legend 예외와 복제, 잘못된 수신자를 [추가 검사](../packages/cli/scripts/validity/number-limits.js)로 확인한다. 자손의 판정을 속성 대입 방식으로만 우회하지 않는다.

## 구현 전 비교

값 대입 이후에도 숫자 입력에서 유효성 상태를 읽을 수 없으며 범위 선택자 둘을 함께 쓸 수 없다. [Chrome 159 측정](../spec/internal/evidence/c20-number-validity-2027-01-01/chrome.json)을 먼저 보관하고 같은 함수를 모바일 V8 두 곳에서 재생한다. 비교 기준은 기록된 Chrome이다. [Blink의 간격 검사](https://github.com/chromium/chromium/blob/main/third_party/blink/renderer/core/html/forms/step_range.cc)와 [십진수 처리](https://github.com/chromium/chromium/blob/main/third_party/blink/renderer/platform/wtf/decimal.cc)는 어떤 경계를 확인할지 정하는 데만 참고했다.

- min과 max 부재, 한쪽만 있는 경우, 역전, 빈 값과 잘못된 문자열을 나눈다. required와 custom 오류, readonly와 disabled, fieldset과 첫 legend, datalist에 따라 검사 대상과 실제 오류가 달라지는지 확인한다. type이 달라질 때 이전 범위 상태가 남으면 실패다.
- step의 기본값, any, 0 이하, 소수와 지수, 기준값으로 쓰는 min과 value 속성, 실제 편집값을 구별한다. 이진 부동소수점의 단순 나머지 연산이 실패하는 0.3과 0.1, 간격 허용 오차의 안팎, 큰 정수와 미세한 차이를 확인한다.
- 기존 유효성 객체, validationMessage의 유무와 앱이 쓴 원문, checkValidity와 invalid 취소 뒤 재검사, :valid·:invalid 및 :in-range·:out-of-range를 대조한다. CSS로 형제 너비를 바꾼 뒤 기존 작업자와 새 작업자 결과도 비교한다.
- OS 키보드에서 입력 중인 불완전한 숫자, 브라우저 언어별 문구, stepUp·stepDown과 날짜·시각·range는 이 비교에서 제외한다. 기존 미지원 제약은 명시적으로 남긴다.
