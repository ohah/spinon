# C11.4 two-fit mixed minimum 구현/runtime 적대적 검토 20개

- 검토 범위: 이번 bounded 구현의 변경 소스, 새 RuntimeSession matrix와 거부·회복 테스트, 2026-12-07 최종 matrix 로그, corrected platform smoke marker와 캡처
- 기준 revision: 구현 작업의 공통 시작 HEAD cdc724d21e7a4d7524c553dc0867b2ad8f77c258와 아래 manifest의 변경 소스 hash
- 계획 검토: 별도 pass03 기록의 정확한 계획 SHA 0f0b1b7c8e45a194e80596f8735fd53a58af6f03d0a4a5d2b30087886c2dcdd8
- 범위 판정: 이 검토는 제한된 후보 동작에 대한 검토다. 전체 C11.4, CSS Grid 전체, WPT 적합성, GPU surface pixel parity를 판정하지 않는다.

| # | 공격 관점 | 확인한 반례·불변식 | 결과 |
| --- | --- | --- | --- |
| 1 | 기능 경계 | zero-containing two-fit 경로로만 새 gate가 적용되는지 확인했다. 일반 Grid나 모든 two-fit 입력으로 확장하지 않는다. | 통과 |
| 2 | 기존 all-auto 경로 회귀 | all-auto + 직접 cap 7px/31%를 RuntimeSession에서 실행해 기존 경로가 계속 받아들이는지 확인했다. | 통과 |
| 3 | typed cap 정확성 | 0px/0%, 10px/20px, 10px/20%, 20%/120%만 통과한다. | 통과 |
| 4 | 순서 민감성 | 네 허용 pair의 양방향 배치를 모두 helper 단위 테스트와 480-list RuntimeSession matrix에서 확인했다. | 통과 |
| 5 | 지원 pair 밖 숫자 | 7px/31%는 computed typed cap까지 검사한 후 거부한다. | 통과 |
| 6 | 계산식 cap 우회 | calc() cap이 실제 computed grid-auto-rows에 도달한 것을 확인한 뒤 거부한다. | 통과 |
| 7 | 최소 높이 mask 범위 | visible span item의 0px/auto mask만 받고 control 및 다른 item 값은 고정 조건을 따른다. | 통과 |
| 8 | 숨겨진 variant 간섭 | 보이지 않는 variant item이 visible mask와 topology를 바꾸지 않는 회귀 검사를 유지한다. | 통과 |
| 9 | 의미 ID와 DOM 순서 | reverse source order에서도 mask bit가 item ID에 붙고 위치에 잘못 붙지 않는다. | 통과 |
| 10 | 두 topology family | span2Six와 span2Span3Six의 item 수·위치·span을 record와 실제 결과에서 확인한다. | 통과 |
| 11 | layout/style gate 일치 | typed computed style gate와 LayoutDimension gate가 같은 두 cap 후보를 허용하며 임의 pair를 fail-closed한다. | 통과 |
| 12 | 보조 allocation | pair 확인은 두 fit cap만 순회하며 임시 vector를 만들지 않는다. | 통과 |
| 13 | track list 형태 | 480개 고정 list 각각에서 두 fit 수, authored track 수와 tail composition을 검증한다. | 통과 |
| 14 | cascade revision 순서 | 거부 전 cascade와 실패 layout의 requested revision이 같고 실패한 layout key가 그 revision을 가리킨다. | 통과 |
| 15 | 실패 publication | 실패 revision에 completed layout/render snapshot이 생기지 않음을 검사한다. | 통과 |
| 16 | 이전 결과 소유권 주장 | caller가 보유한 이전 Arc의 불변성만 검사하며, 이전 frame이 화면에 계속 남는다고 주장하지 않는다. | 통과 |
| 17 | same-session 회복 | 같은 RuntimeSession에서 후속 유효 revision을 실행해 layout과 owner frame이 회복되는지 확인한다. | 통과 |
| 18 | trace·row·text geometry | scene별 row trace, span frame, text line rect, revision/owner와 Chrome record를 비교한다. 8 chunk 전체 92,160 scene을 실행했다. | 통과 |
| 19 | zero-cap visible overflow | payload/text의 visible overflow와 Grid item/used-row 경계를 분리해 320-scene control과 representative를 보존한다. | 통과 |
| 20 | 실행 분모 및 플랫폼 증거 | release matrix 8/8·92,160/92,160, AVD/iOS 새 marker 4/4, fixture 원본 복원 hash를 확인했다. 플랫폼 화면은 startup/fixture smoke로만 분류한다. | 통과 |

검토 중 4번의 역순 layout cap 비교에 단위 테스트가 잡은 결함이 있었다. 역순 비교식을 고친 후 layout/style helper 검사, focused rejection/all-auto 회귀 및 최종 release matrix를 다시 실행했다. 현재 이 20개 범위에서 미해결 blocker는 없다.

최종 소스와 oracle의 SHA-256은 [source manifest](./source-manifest-final.json), 실행 분모와 한계는 [검증 README](./README.md)에 기록한다. 실제 staged PR diff는 이 검토를 대신하지 않으며 독립적인 30개 관점 검토가 필요하다.
