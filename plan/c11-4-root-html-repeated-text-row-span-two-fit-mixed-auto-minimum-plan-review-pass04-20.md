# C11.4 two-fit mixed minimum 계획 상태 동기화 검토 20개

- 대상 계획 SHA-256: 81eaf9c664eff1f32f4a20d0566559296d6e3fbcae2967f95b9c3617de8ce947
- 성격: 구현 전에 수행한 pass03 계획 검토를 대체하지 않는다. 최종 matrix·플랫폼 smoke 이후 계획 상태 문장과 현재 evidence가 맞는지 확인한다.
- 기준 자료: 계획 본문, RuntimeSession 최종 release matrix, corrected Android/iOS smoke, 독립 구현/runtime 검토, source manifest

| # | 공격 관점 | 확인 | 결과 |
| --- | --- | --- | --- |
| 1 | 계획 상태의 oracle 분모 | Chrome 157 사전 oracle과 최종 RuntimeSession matrix가 모두 92,160 scene임을 원본과 최종 로그에서 대조했다. | 통과 |
| 2 | track-list 분모 | 480 list × 192 scene의 구성과 실행 결과를 확인했다. | 통과 |
| 3 | release matrix의 완전성 | 8개 chunk가 각각 겹치지 않는 60 list 범위를 덮고 전체 8/8이 종료됐음을 확인했다. | 통과 |
| 4 | trace 기준 | 최종 로그의 최대 raw row trace delta 0.020835876 CSS px가 계획의 허용치 0.03225 CSS px보다 작다. | 통과 |
| 5 | cap 허용 도메인 | 네 개 typed pair와 양방향 assignment가 계획과 layout/style 검증에 동일하다. | 통과 |
| 6 | 새 gate 적용 시점 | zero-containing two-fit mixed 경로에만 새 cap gate가 연결됐는지 변경 diff와 양성/음성 테스트로 확인했다. | 통과 |
| 7 | 기존 all-auto 호환 | 미등록 직접 cap 7px/31%를 쓰는 all-auto control이 별도 RuntimeSession positive test로 유지된다. | 통과 |
| 8 | 계산식 cap 거부 | 실제 computed grid-auto-rows와 math marker를 확인한 calc() rejection이 있다. | 통과 |
| 9 | 미등록 direct cap 거부 | computed cap이 7px/31%로 바뀐 뒤 새 mixed 경로가 거부된다. | 통과 |
| 10 | semantic mask 소유권 | reverse source order에서 mask bit가 위치가 아니라 A–E semantic item ID에 유지된다. | 통과 |
| 11 | topology 경계 | span2Six와 span2Span3Six 두 기존 topology 및 고정 placement만 fixture가 생성한다. | 통과 |
| 12 | control row 조건 | mixed zero-containing 경로의 explicit control 0px와 all-auto 경로의 기존 auto control 예외가 문서와 테스트에 있다. | 통과 |
| 13 | source-order 비교 | forward/reverse pair의 row, item, payload, text line geometry를 모두 확인한다. | 통과 |
| 14 | alignment 비교 | start/stretch pair에서 auto row growth와 non-auto row 불변을 따로 비교한다. | 통과 |
| 15 | 실패 revision semantics | 새 요청 후 실패 revision은 완료 snapshot을 게시하지 않는다고 기록하고, 화면에 이전 frame이 유지된다고 주장하지 않는다. | 통과 |
| 16 | RuntimeSession recovery | 같은 session의 후속 유효 revision에서 owner frame과 payload frame을 확인한다. | 통과 |
| 17 | zero-cap overflow 경계 | 320-scene 기존 control, 대표 scene 및 payload/text와 Grid item/used-row의 구분을 유지한다. | 통과 |
| 18 | 플랫폼 주장 한계 | Android AVD와 iOS Simulator는 정확한 launch marker를 가진 narrow fixture app smoke 4/4이며 전체 matrix·PixelCopy·Metal readback·실기기와 구분된다. | 통과 |
| 19 | 도구 검사 주장 | strict Clippy의 변경 밖 baseline 경고와 명시적 예외를 분리했고, 범용 Clippy 통과라고 과장하지 않는다. | 통과 |
| 20 | 완료·버전 집계 | 전체 CSS/WPT, C11.4/C11, 공식 78/214 또는 contract 0.1.0을 변경 완료로 올리지 않는다. | 통과 |

계획 변경은 실행 상태를 완료 사실에 맞춘 동기화이며 지원 경계는 바꾸지 않았다. 이 pass04는 사전 설계 승인이나 구현/runtime 20개, PR diff 30개 검토를 대체하지 않는다.

최종 실행과 한계는 spec/internal/evidence/c11-4-two-fit-mixed-minimum-platform-smoke-2026-12-07/README.md 및 source-manifest-final.json에 연결한다.
