# C11.4 `fit-content(calc())` 구현 계획 적대적 검토 pass08

- **검토 대상 계획 SHA-256:** `3c4afaccb6762f134653beeba184bf2acdad3ad0d88a856ad101e34c8e373753`
- **이전 검토:** pass07은 앞선 문서 hash만 대상으로 한다. pass08은 pass26 실행 결과를 반영한 상태 문장 및 검토 링크를 포함한 현재 문서의 새 검토다.
- **검토 결과:** 아래 20개 관점에서 계획의 범위·오라클·거부 경계·플랫폼 증거·완료 판정을 다시 확인했다. 현재 계획에 blocker는 없다. 변경은 상태/근거 연결뿐이며 지원 입력 범위는 그대로다.

| # | 적대적 관점 | 확인 사항 | 판정 |
|---:|---|---|---|
| 1 | 제한 slice가 전체 CSS Grid 완료로 오해되는가 | 문서는 네 고정 scene만 허용하고 C11.4/C11 미완료와 일반 CSS/WPT 범위를 명시한다. | 통과 |
| 2 | calc AST의 입력 공간이 과도하게 열려 있는가 | 정확히 두 직접 항, 비음수 유한 px와 percentage만 허용하며 중첩·음수·추가 항을 거부한다. | 통과 |
| 3 | 행/열 방향 대칭이 불완전한가 | column cyclic과 row cyclic, definite column, small cap 네 관찰을 구분한다. 오류 진단 축 수정도 기능 admission과 분리했다. | 통과 |
| 4 | 순환 percentage basis가 임의의 definite size에 의존하는가 | 기준 CSS shape, root dimensions, Taffy 단계 및 Chrome 관찰값이 입력으로 묶여 있다. | 통과 |
| 5 | auto 반대 축 admission이 다른 track 조합으로 확장되는가 | intrinsic column/auto-row와 고정 20px 반대 축 profile을 별도 mode로 제한한다. | 통과 |
| 6 | 이전 20px projection/layout 경계 차이가 재발해도 통과할 수 있는가 | projection과 direct `LayoutInput` 양쪽의 제한 및 24px·37px 인접 거부를 검증 순서에 둔다. | 통과 |
| 7 | alignment 값의 계산 차이를 놓치는가 | `start`만 허용하고 typed `Position(Start, safety=None)`와 Chrome frame을 양쪽 boundary에서 비교한다. | 통과 |
| 8 | item 자동 최소 크기 때문에 Taffy 변환이 Chrome과 달라지는가 | item auto dimensions, zero minimum, 직접 content child의 고정 크기·min/max·aspect-ratio를 명시한다. | 통과 |
| 9 | nested Grid·텍스트·추가 child가 제한 profile을 우회하는가 | root 한 item, item 한 content child 구조와 텍스트/중첩/장식 거부를 계약했다. | 통과 |
| 10 | position, inset, margin, padding, border를 통해 geometry가 변하는가 | 세 노드의 static/inset-auto 및 무 box edge 조건을 명시하고 admission에서 확인한다. | 통과 |
| 11 | Calc ID가 다른 node/property에 붙어도 성공으로 간주되는가 | owner, ID 중복, `GridTemplateColumns/Rows` binding 검증이 layout boundary에 남는다. | 통과 |
| 12 | cascade snapshot 업데이트 후 stale calc/스타일이 남는가 | 계산 AST projection과 incremental cascade 경계를 단계별로 포함하고 invalid input은 fail-closed다. | 통과 |
| 13 | invalid revision이 이전 Ready frame을 현재 revision으로 노출하는가 | 실패 revision의 Ready 금지와 동일 RuntimeSession의 이후 복구를 판정 기준으로 적었다. | 통과 |
| 14 | Chrome과 Spinon 기대값이 서로 종속되어 비교가 무의미한가 | 독립 고정 Chrome 실행 파일·버전·fixture hash·geometry와 허용 오차 0.02px를 계획에 고정했다. | 통과 |
| 15 | Chrome 기준이 다른 viewport/DPR로 재사용되는가 | 기준 viewport `1280×633`, DPR 1과 관찰값 출처가 계획 및 별도 capture에 있다. | 통과 |
| 16 | 테스트 수만 통과하고 frame/typed track이 틀려도 성공하는가 | typed track, root/item/content frame, revision key를 비교하고 단위 테스트만으로 완료하지 않는다. | 통과 |
| 17 | Android Emulator 결과를 하드웨어 GPU 결과로 과장하는가 | AVD 실행은 명시하되 software/renderer 한계, hardware GPU와 physical device 미검증을 유지한다. | 통과 |
| 18 | iOS Simulator의 draw/log를 surface pixel parity로 부풀리는가 | 현재 pass26은 화면·RuntimeSession log 근거만 포함하며 Metal readback/compositor pixel parity는 미검증이다. | 통과 |
| 19 | fixture-test API가 기본 앱/Release bundle에 포함되는가 | 기본 및 opt-in artifact marker scan을 분리하며 Debug 경계만 증명한다고 제한한다. | 통과 |
| 20 | 최신 구현 상태가 완료 체크·API 버전을 잘못 올리는가 | 계획은 미병합, C11.4/C11 미완료, 공식 `78/214`, 내부 `0.1.0` 유지로 기록한다. pass26 상태 문장은 그 경계와 일치한다. | 통과 |

계획 검토는 코드 실행·PR diff 검토를 대체하지 않는다. 구현/runtime 20개와 실제 PR diff 검토는 각각 별도 근거로 관리한다.
