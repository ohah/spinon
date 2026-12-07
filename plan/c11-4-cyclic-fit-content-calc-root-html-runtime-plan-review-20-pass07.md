# C11.4 기본 Root HTML `fit-content(calc())` 계획 검토 pass07

**검토 대상 SHA-256:** `1e07b7e2839b5984b89186138434448956885ff87d99207a7a08a44ab94c5f1a`

**검토 범위:** pass25의 1축 배치 직접 content child 5/5 근거를 계획 상태·지원 경계와 대조했다. pass06의 질문을 복사하지 않고, 새 검증 결과가 제품 계약을 넓히거나 기존 결론을 뒤집는지 확인했다.

| # | 계획 실패 관점 | 검토 결과 |
| ---: | --- | --- |
| 1 | 1축 배치 5개 테스트가 새 CSS 모양 admission으로 오해되는가 | 테스트는 직접 content child의 shape 검증이며 calc AST나 지원 장면 수를 늘리지 않는다. 통과. |
| 2 | 테스트 이름 필터가 다른 테스트 target의 빈 결과로 통과 처리되는가 | runner는 지정된 테스트 이름의 `... ok` 줄을 요구하고 로그에 5 passed가 남는다. 통과. |
| 3 | 다중 content child 거부가 새 계획 상태에 반영되지 않는가 | 다섯 테스트에는 다중 자식 거부가 있고 계획은 단일 direct child만 허용한다. 통과. |
| 4 | auto dimension을 허용하는 경로가 fixed content child에도 적용되는가 | 테스트는 fixed width/height가 아닌 child를 거부하고 계획은 fixed-px child만 허용한다. 통과. |
| 5 | non-block 또는 positioned child가 경계 검증을 우회하는가 | 테스트가 Grid display와 absolute positioning을 거부하며 기존 profile 제약과 일치한다. 통과. |
| 6 | 중첩·장식된 child가 intrinsic contribution에 들어오는가 | nested child와 padding 사례를 거부하는 테스트가 있고 plan은 장식·자손을 제외한다. 통과. |
| 7 | test helper의 fixture tree가 실제 direct-child topology와 다른가 | 테스트는 item 아래 단일 child의 NodeId와 index map을 구성해 검사 대상과 같은 구조다. 통과. |
| 8 | 새 테스트가 다른 Grid mode에 적용되면서 지원 범위를 넓히는가 | 기본 layout 모듈의 candidate guard 테스트이며 mode 판정은 별도 profile predicate에 남아 있다. 통과. |
| 9 | projection의 20px 반대 축 제한과 layout의 child shape 제한이 엇갈리는가 | pass25에서 projection 24px·37px 거부를 추가했고 child shape suite도 별도로 실행했다. 통과. |
| 10 | 5/5 결과가 전체 `spinon-layout` suite 성공으로 과장되는가 | 계획과 근거는 5개 필터 결과만 명시하며 full workspace suite 완료를 주장하지 않는다. 통과. |
| 11 | focused runner가 테스트 성공 전에 `fmt`/diff check 결과만 확인하는가 | 각 검사는 개별 로그와 필수 테스트 이름을 검사하고 마지막에 fmt/diff check가 실행된다. 통과. |
| 12 | scene geometry 검증과 unit boundary 검증이 서로를 대체한다고 읽히는가 | 네 scene RuntimeSession 비교와 1축 item-shape 5개는 별도 evidence 항목으로 기록한다. 통과. |
| 13 | invalid revision 회복 테스트가 같은 세션을 쓰지 않는가 | runtime fixture 로그는 같은 RuntimeSession에서 revision 1→2 reject→3 recovery를 확인한다. 통과. |
| 14 | 기본 및 fixture app marker 경계가 unit test 추가로 변하는가 | 테스트 변경은 app feature gate를 바꾸지 않으며 Android/iOS 기본·opt-in artifact hash 근거가 남아 있다. 통과. |
| 15 | 플랫폼 실행이 실기기·hardware GPU·pixel readback으로 확대 해석되는가 | Android는 API 37 AVD, iOS는 26.2 Simulator로 한정하고 surface pixel과 실기기는 제외한다. 통과. |
| 16 | 화면 캡처가 실제 입력·frame 산출물을 대신하는가 | 앱 화면은 PASS 요약이라고 표시하고 자세한 frame은 platform log에 연결한다. 통과. |
| 17 | Tailnet 문서 미리보기 확인이 full-site build 또는 배포 검증으로 읽히는가 | 선별 문서 root의 개발 미리보기와 full `spec/` build 실패 범위를 분리해 기록한다. 통과. |
| 18 | 모바일 문서 캡처의 viewport 점검이 제품 앱 호환성 주장으로 이어지는가 | 390×844 결과는 문서 페이지의 가로 overflow 측정으로 한정하고 앱 레이아웃 근거로 쓰지 않는다. 통과. |
| 19 | 검증 추가로 공식 완료 수 또는 내부 계약 버전이 바뀌는가 | C11.4/C11 미완료, 공식 `78/214`, 내부 계약 `0.1.0`을 그대로 둔다. 통과. |
| 20 | 계획의 test count 반영으로 미지원 기능이나 WPT 적합성이 완료 처리되는가 | 계획은 네 고정 scene의 bounded profile로 남고 전체 Grid/CSS와 WPT 적합성을 계속 제외한다. 통과. |

## 적용 사항

계획 상태에 보강한 1축 배치 직접 content child 5/5 결과는 기존 단일-child shape 제한을 검증하는 추가 근거다. 입력 profile, 네 고정 scene, artifact 경계와 완료 수는 바꾸지 않았다. 이 검토는 위 계획 SHA에만 대응하며 계획 내용이 바뀌면 다시 검토해야 한다.
