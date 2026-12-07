# C11.4 `fit-content(calc())` 계획 적대적 검토 · pass04

- 대상 계획 SHA-256: `48a8467a23f8e7aca736047406611df3ffac60b48d4530f32ac1a117e0fe2ad7`
- 검토 범위: 계획 문서와 참조된 fixture·Chrome 관찰의 연결, 지원 profile, 레이아웃/실행 경계, 플랫폼 검증 및 완료 주장의 한계
- 판정: 아래 20개 관점은 각각 다른 실패 경로를 다룬다. 이는 계획 검토이며 구현·WPT 적합성·PR 승인 근거가 아니다.

| # | 실패 관점 | 공격 질문 | 판정 및 계획에 둔 방어 |
| ---: | --- | --- | --- |
| 1 | 계획 해시와 검토 링크 | 문구가 바뀐 계획에 오래된 검토 결과를 붙일 수 있는가? | 통과. 이 검토는 SHA-256 `48a8467a23f8e7aca736047406611df3ffac60b48d4530f32ac1a117e0fe2ad7`에 고정되고 계획 본문이 pass04 파일을 연결한다. |
| 2 | 병합 상태 착오 | 이미 작성된 로컬 spike를 제품 코드나 통과 결과로 오인하는가? | 통과. 공식 feature PR/main 병합 구현이 없음을 명시하면서 로컬 source spike와 그 결과를 분리한다. |
| 3 | 가짜 RuntimeSession 통과 | 필터로 0개 실행한 테스트를 성공으로 셀 수 있는가? | 통과. local pass04의 선택 RuntimeSession 테스트 1/1 및 focused 17/17을 로컬 spike 결과로 분리한다. 뒤쪽 `0 passed; 3 filtered out`은 다른 test binary이며, 테스트 코드가 main에 없어 제품 검증은 feature PR에서 다시 해야 한다. |
| 4 | Chrome oracle 신원 | 브라우저 버전·실행 파일이 바뀐 결과를 섞을 수 있는가? | 통과. 실행 파일 경로·버전·SHA-256·Agent Browser·viewport·DPR를 Chrome 참조에 고정한다. |
| 5 | fixture/oracle 불일치 | 계획의 CSS와 측정된 Chrome 입력이 서로 다를 수 있는가? | 통과. 저장 fixture SHA-256을 계획, 참조 문서와 원시 JSON에서 대조한다. |
| 6 | 양수 calc profile | 음수 항·중첩식이 허용 AST 설명을 우회하는가? | 통과. 양수 finite `LengthPx`와 `Percentage`의 직접 두 항만 허용하며 negate·중첩·곱셈·Min/Max/Clamp를 거부한다. |
| 7 | cyclic percentage basis | intrinsic root에서 percentage basis를 definite로 잘못 단정하는가? | 통과. cyclic column/row를 definite controls와 분리하고 `RootSizingPolicy`/`DefiniteAxes` 대조 및 실제 geometry 판정을 요구한다. |
| 8 | 반대 축 조건 변형 | projection을 통과시키려고 `rows:auto`를 fixed row로 바꾸어 실제 결과를 숨기는가? | 통과. cyclic-column fixture의 auto row와 Chrome 결과를 유지하며 고정 높이의 영향도 별도 확인한다. |
| 9 | 장면 coverage | cyclic column만 통과하고 cyclic row·definite·작은 cap이 깨지는가? | 통과. 네 장면과 각 root/item/content geometry를 독립 판정한다. |
| 10 | item contribution 우회 | fixed-size item으로 intrinsic contribution·auto size를 우회하는가? | 통과. item auto size와 zero minimum을 쓰고, child만 양수 fixed px인 정확한 한 개 shape를 지정한다. |
| 11 | child profile 확장 | 추가 child, nested Grid, decoration 또는 box edge가 좁은 예외로 새는가? | 통과. 추가 child·중첩·장식·position·margin/padding/border와 다른 intrinsic sizing을 거부 목록에 둔다. |
| 12 | alignment 예외 확산 | `start` 예외가 일반 Grid나 item alignment까지 넓어지는가? | 통과. 제한 calc track profile의 container `align-content`/`justify-content:start`만 허용하고 item alignment 및 다른 값은 거부한다. |
| 13 | mode 간 예외 오염 | intrinsic mode의 row-auto 예외가 definite fit-content mode에 퍼지는가? | 통과. 두 layout mode에 별도 admission과 독립 양성/음성 테스트를 요구한다. |
| 14 | 공개 입력 우회 | CSS projection만 검사하고 직접 LayoutInput에서 malformed calc가 통과하는가? | 통과. 각 crate AST 경계와 public LayoutInput/Taffy 변환에서 ID·owner·axis property·shape 검사를 요구한다. |
| 15 | cascade·revision stale 값 | 스타일 갱신 후 이전 calc ID 또는 이전 revision frame을 새 결과로 반환하는가? | 통과. cascade/layout/render revision 일치와 typed track 및 frame을 동일한 새 요청에서 확인한다. |
| 16 | 실패 의미 과장 | 잘못된 입력 뒤 이전 snapshot이 보존된다고 검증 없이 가정하는가? | 통과. 실패 요청을 Ready로 내보내지 않고 오류 revision을 확인하며 이전 화면 보존은 계약에 포함하지 않는다. |
| 17 | 같은 세션 복구 누락 | 새 RuntimeSession만 써서 이전 실패 이후 상태 손상을 놓치는가? | 통과. 같은 세션에서 invalid neighbor 뒤 네 scene을 다시 실행해 owners·revision·geometry 복구를 검사한다. |
| 18 | test artifact 누출 | 고정 fixture ID·payload·FFI가 기본 앱 artifact에 포함되는가? | 통과. opt-in `*-fixture-test`만 사용하고 기본 artifact absence와 positive control presence를 양쪽 플랫폼에서 검사한다. |
| 19 | 모바일 증거 과장 | AVD/Simulator 시작 smoke를 하드웨어 GPU나 화면 pixel parity로 부를 수 있는가? | 통과. API 37 ARM64 AVD와 iOS Simulator의 scene·frame marker만 요구하고 backend를 기록하며 hardware/pixel 주장을 금지한다. |
| 20 | 완료 범위 부풀림 | 네 제한 장면 통과를 전체 CSS Grid/WPT/C11.4 완료로 표시하는가? | 통과. 제한 slice만 기록하고 공식 `78/214`, C11.4/C11 미완료, contract `0.1.0`을 유지한다. |

## 판정

계획은 현재 Chrome 기준과 저장 fixture에 묶였고, 로컬 spike의 RuntimeSession 실행과 main에 병합된 제품 지원을 구분한다. 계획 PR 병합 뒤 로컬 spike를 feature-only PR로 정리·재검증하며, 기본 artifact 분리·동일 세션 복구·Android/iOS simulator 검증까지 통과해야 제한 slice로 기록할 수 있다. 이 검토는 구현/runtime 20관점과 PR diff 30관점을 대체하지 않는다.
