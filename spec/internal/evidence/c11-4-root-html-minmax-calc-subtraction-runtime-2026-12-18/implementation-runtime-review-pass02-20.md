# C11.4 `minmax(calc())` 뺄셈 구현/runtime 적대 검토 pass02 — 20관점

**검토 대상:** [구현 source manifest pass02](./implementation-source-manifest-pass02.json) · source tree SHA-256 `5b069c656b56ec3de2747c80130a96067c70242883f780706051d37ab4c5e0a5` · 26개 파일  
**계획 SHA-256:** `0f2a86ad7df6ad2e8abb29246f590b865220ed7967904dfd4368b582f6d5f738`  
**기준:** `280bd97c02c4b06ec24d175bc5fe9dc84fb55a84`  
**검토 경계:** 이 pass02는 pass01과 다른 manifest·계획 hash에 적용한다. 넓은 suite 중단과 Clippy 실패를 포함하므로 제한 후보의 전체 완료나 병합 승인을 뜻하지 않는다.

| # | 실패 관점 | 판정과 확인 근거 |
|---:|---|---|
| 1 | 변경 caller가 source manifest에서 빠져 리뷰 대상이 축소되는가 | **통과.** 첫 manifest에서 빠진 `auto_repeat.rs`를 추가해 26개 파일로 고정했다. |
| 2 | 검토용 격리 clone과 실제 작업 소스가 달라지는가 | **통과.** 각 파일의 바이트를 비교했고 26개 모두 일치했다. 정렬 경로·NUL·원본 bytes 방식의 source tree hash도 동일하다. |
| 3 | 검토 중인 계획이 구현 전에 검토한 계획과 다른가 | **통과.** 계획 hash `0f2a…f5d6`을 pass02 계획 검토와 source manifest가 함께 가리킨다. |
| 4 | subtraction 표현이 문자열 검사로 느슨해져 다른 CSS 수식을 허용하는가 | **통과.** Cascade는 세 canonical typed AST를 확인하고, 인접 상수·계수·calc maximum을 거부한다. Cascade focused 4/4다. |
| 5 | 뺄셈 부호가 더하기로 뒤집히거나 행·열 상수가 바뀌는가 | **통과.** 열 `4px`, 행 `2px`, 두 축 `20px - 20%` 형태를 각 property와 대조한다. wrong-axis와 근접값 rejection이 포함된다. |
| 6 | NaN·무한 값이나 기대값 밖의 항이 계산으로 전달되는가 | **통과.** 허용 수식 항·계수는 exact match와 finite 조건을 검사하고 관련 projection/layout rejection 테스트를 수행했다. |
| 7 | Calc registry 항목이 다른 node 또는 다른 Grid property에서 재사용되는가 | **통과.** `LayoutCalcId`의 node/property binding을 다시 검사한다. layout focused 4/4다. |
| 8 | 여러 track, repeat, area, 추가 item·text가 단일 Root HTML profile에 섞이는가 | **통과.** profile shape와 자식 수·payload 조건을 검사하고 제한 밖 topology를 거부하는 테스트가 있다. |
| 9 | 결과를 테스트 adapter나 draw overlay가 직접 만들어 Taffy 경로를 우회하는가 | **통과.** 기본 projection과 layout 입력이 기존 Grid track sizing 경로를 사용한다. adapter가 geometry를 주입하는 코드 경로는 이번 manifest에 없다. |
| 10 | cyclic percentage와 definite percentage basis가 혼동되는가 | **통과.** 8 scene에서 definite/cyclic 열·행을 분리하고 고정 10px basis에서 기대값을 비교한다. |
| 11 | `max-content`가 calc minimum보다 작을 때 used track floor와 overflow가 틀리는가 | **통과.** 독립 Chrome 비교와 layout/runtime focused tests가 16px·18px track 및 root/item/payload geometry를 확인한다. |
| 12 | 잘못된 revision 뒤 이전 snapshot이 새 결과처럼 재사용되거나 복구가 누락되는가 | **통과.** RuntimeSession의 accepted→rejected→recovered 시퀀스를 2/2 확인했다. |
| 13 | 기본 test feature가 Git에 없는 CFT sidecar 때문에 깨끗한 checkout에서 컴파일되지 않는가 | **통과.** sidecar 의존 테스트를 별도 `c11-4-gridset-cft-candidate-pair-fixture-test`로 분리했다. 기존 subtraction feature는 sidecar 없이 2/2 통과한다. 최초 누락 실패 로그도 보존했다. |
| 14 | sidecar test를 분리한 뒤 CFT 비교 검사가 실제로 사라지는가 | **통과.** sidecar를 제공한 별도 positive control에서 40/40을 실행했다. 원본 로그는 압축 보존했다. |
| 15 | test-only feature 분리가 앱·기본 산출물 경계를 깨뜨리는가 | **부분.** Cargo 의존성은 test feature에만 연결됐지만 pass02 격리 clone에서 Android/iOS artifact를 다시 만들지 않았다. 기존 플랫폼 artifact 로그는 pass01 mixed-tree 기록으로 분리해 둔다. |
| 16 | broad style suite에 새 회귀가 들어왔는가 | **부분.** 후보 315 pass·3 fail, 기준 313 pass·같은 3 fail이다. 새 회귀는 확인되지 않았으나 두 실행 모두 suite green은 아니다. |
| 17 | broad layout suite에서 새 회귀가 들어왔는가 | **부분.** 후보 603 pass·2 fail이며 두 실패를 기준에서 각각 재현했다. 전체 suite는 실패 상태다. |
| 18 | style-to-layout 전체 suite의 느린 stress 행렬과 실패를 놓치는가 | **부분.** 전체 suite는 505/517로 끝났고 관측된 실패 12건을 기준에서 각각 재실행해 12/12 재현했다. suite 자체는 non-green이다. focused 5/5도 통과했다. |
| 19 | runtime broad feature suite를 완료한 것처럼 보고하는가 | **부분.** pass02 전체 suite는 755/773 통과, 15 실패, 3 ignored로 종료됐다. 관측된 15개 실패를 clean baseline에서 각각 재생해 동일 assertion을 15/15 재현했으며 후보 전용 실패는 없었다. Suite 자체는 non-green이므로 제한 slice의 완료 근거가 아니다. |
| 20 | lint·플랫폼·WPT 근거를 과장해 기능 완료로 올리는가 | **부분.** strict Clippy는 기준에도 있는 `spinon-text-layout::normalize` `needless_bool`에서 실패하고, allowance 진단도 `spinon-image` lint에서 실패했다. Android AVD/iOS Simulator 기존 로그는 pass02 격리 snapshot 재실행이 아니며 readback·실기기·hardware GPU·WPT는 없다. 완료 표시를 하지 않는다. |

## 판정

**PASS 14 / PARTIAL 6 / BLOCKER 0.** 기능의 focused slice는 통과하지만 broad suite, Clippy, pass02 native replay는 남아 있다. C11.4/C11 체크, 공식 `78/214`, 내부 계약 `0.1.0`을 유지한다. 이 판정은 계획 검토나 PR diff 검토를 대신하지 않는다.
