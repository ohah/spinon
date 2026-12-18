# C11.4 `minmax(calc())` 뺄셈 최소값 계획 검토 pass02 — 20관점

**대상 계획 SHA-256:** `0f2a86ad7df6ad2e8abb29246f590b865220ed7967904dfd4368b582f6d5f738`  
**기준 입력 SHA-256:** `bad5be07dd3764acdfb2c926308032cdf3aab82d10aeada4657752a58fbb6adf`  
**검토 유형:** 구현 전 계획 검토. 제품 코드·Spinon runtime 결과를 승인하지 않는다. 이전 pass01 검토는 변경 전 계획 hash에만 적용된다.

1. **기능 범위가 CSS 전체로 번지는가:** 기본 Root HTML의 단일 Grid profile과 8개 고정 scene으로 제한하고 C11.4/C11 전체 완료 승격을 금한다. 통과.
2. **열·행 fixture가 누락되는가:** 각 subtraction 식을 definite/cyclic 열과 행에 교차해 여덟 장면을 모두 고정했다. 통과.
3. **기하 기대값이 독립 계산되는가:** 각 10px basis에서 결과 16px·18px, root/item/payload frame과 축별 반대 track을 분리해 적었다. 통과.
4. **Chrome oracle를 재현할 수 있는가:** 버전·viewport·DPR·관측 결과를 고정 비교 파일에 묶고 허용 오차를 0.02 CSS px로 정했다. 통과.
5. **비교 입력이 바뀌어도 통과하는가:** oracle HTML과 runtime fixture의 byte-identical SHA-256 확인을 실행 전 관문으로 둔다. 통과.
6. **`calc(200% - px)`의 부호가 보존되는가:** `%`와 `Negate(LengthPx)`의 direct two-term AST만 canonical 입력으로 허용한다. 통과.
7. **`calc(px - %)`의 별도 표현을 놓치는가:** signed percentage와 positive length AST를 별도 canonical 형태로 지정했다. 통과.
8. **열 상수가 행으로 또는 반대로 넘어가는가:** `4px`/`2px`를 property별로 고정하고 wrong-axis negative control을 둔다. 통과.
9. **수식 항 수·순서·계수가 느슨하게 허용되는가:** 항 추가, 다른 비율·상수, 중첩식, calc maximum, 비지원 최대 track을 거부하도록 경계를 기록했다. 통과.
10. **cascade만 검사하고 실제 입력 AST를 놓치는가:** HTML parse 이후 실제 computed AST와 property가 유지되는지 확인하게 했다. 통과.
11. **projection이 다른 node의 math 값을 재사용하는가:** `LayoutCalcId`, node, Grid property를 묶어 소유권과 축을 검사하도록 했다. 통과.
12. **layout profile이 cascade 허용을 그대로 신뢰하는가:** layout에서도 shape·수식·finite value를 독립적으로 재검증하도록 정했다. 통과.
13. **다른 Grid나 Taffy 사용처까지 영향이 퍼지는가:** opt-in Root HTML profile만 cyclic calc minimum 규칙을 켜고 일반 container 기본값을 유지한다. 통과.
14. **cyclic과 definite 입력을 혼동하는가:** intrinsic sizing 단계와 최종 definite 10px basis 계산을 별도 scene·기댓값으로 비교한다. 통과.
15. **정확한 계산 후 geometry가 어긋나도 통과하는가:** 8 scene 모두 root/item/payload frame, resolved/used track과 sizing trace를 검사한다. 통과.
16. **overflow를 잘못 주장하는가:** Spinon item frame의 시각적 overflow와 Chrome `scrollWidth`/`scrollHeight` 관측을 구분한다. 통과.
17. **실패 뒤 이전 snapshot을 새 결과처럼 재사용하는가:** 같은 RuntimeSession의 adjacent calc 거부, 완료 snapshot 비게시, 새 revision 복구를 계획했다. 통과.
18. **기준 checkout에서 runtime 테스트가 컴파일되지 않는가:** Git에 없는 CFT sidecar를 참조하는 테스트를 `c11-4-gridset-cft-candidate-pair-fixture-test`로 분리하고, 기존 subtraction feature는 sidecar 없이 실행하게 했다. 통과.
19. **새 CFT feature가 제품 앱에 들어가거나 기존 검증을 잃는가:** 새 feature는 기존 test feature에만 의존시키고 앱 build flag와 기본 artifact에서는 켜지 않으며, sidecar 양성 대조도 별도로 계획했다. 통과.
20. **플랫폼·artifact·문서 상태가 과장되는가:** Android/iOS 실행과 기본/opt-in artifact를 나누고, readback·실기기·WPT 한계를 유지하며 STATUS·roadmap·계약 `0.1.0`·공식 `78/214`를 동기화한다. 통과.

## 판정

**PASS 20 / PARTIAL 0 / BLOCKER 0.** 이 판정은 위 계획 hash에만 적용한다. 구현 뒤에는 실제 변경 source set과 runtime 동작을 대상으로 별도의 신규 20관점 검토가 필요하다.
