# C07.3 종횡비 계산값 표시 회귀

[기존 범위](c07-3-aspect-ratio.md)를 유지한다. 기준은 [Chrome 154의 두 DPR 관측](../tests/fixtures/css/references/c07-3-aspect-ratio-v1.json)과 [Chrome 159 표시 경계](../spec/internal/evidence/c07-3-ratio-precision-2026-12-20.json)다. 400×1200에서 빈 div를 body에 붙여 aspect-ratio를 지정하고 computedStyleMap의 문자열을 읽었다. 보조 관측에서 getComputedStyle도 대조했다.

- 수정 전 1배율에서 `calc(16 / 9)`가 `1.7777778 / 1`로 표시돼 두 Chrome의 `1.77778 / 1`과 다르다. 표시만 각 수를 유효숫자 여섯 자리로 반올림하고, 반올림된 지수가 −4부터 5까지면 십진 표기를 쓴다. 절댓값이 2⁻²⁰ 이하면 표시용 0으로 처리한다. Stylo의 f32 변환 전 원문 정밀도 전체를 보장하지 않는다.
- 분수의 두 항, auto, 퇴화 비율을 구분한다. 비율 전달값은 반올림하지 않는다. DPR별 고정 관측을 각각 선택하고 기존 30개 노드의 제공된 Typed OM은 문자열로 일치해야 한다. 네 좌표·크기 오차는 각각 0.5 CSS px 이내, 배율 간 CSS px 결과는 동일해야 한다.
- min/max 조합 5개의 제외와 오류 검사는 유지한다. 화면 출력과 새 CSSOM API는 대상에 포함하지 않는다.
