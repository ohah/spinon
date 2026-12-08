# PR #1404 공식 상태 대장 동기화 검토

검토 대상은 `spec/STATUS.md`의 C11.4 `minmax(calc(), max-content)` 한 항목과 이 변경 검토다. 구현 코드, CSS 계약, 공식 완료 집계는 수정하지 않는다.

| # | 실패 관점 | 확인 및 판정 |
| --- | --- | --- |
| 1 | 상태 대장이 다른 PR을 참조하는가? | 링크와 제목은 Root HTML `minmax(calc())` 최소 함수 구현 PR #1404를 가리킨다. **통과** |
| 2 | 병합 정보를 GitHub 실제 상태와 대조했는가? | #1404 상태가 `MERGED`임을 확인했다. **통과** |
| 3 | 병합 시각을 잘못 옮겼는가? | `2026-12-08T10:50:29Z`가 GitHub의 병합 시각과 일치한다. **통과** |
| 4 | merge SHA가 틀렸는가? | 전체 SHA `082ab42247ef364d1da6e0a31ed478d6523c2dd2`와 병합 결과를 대조했다. **통과** |
| 5 | 후보라는 이전 표현이 남아 있는가? | 해당 C11.4 항목을 병합된 제한 구현으로 갱신했다. **통과** |
| 6 | 변경이 일반 Grid admission을 암시하는가? | 네 고정 scene을 대상으로 한 Root HTML 경로로 범위를 한정한다. **통과** |
| 7 | parser 입력 경계를 일반 HTML/CSS 지원으로 과장하는가? | 기본 parsed Root HTML 제한 slice라고 명시한다. **통과** |
| 8 | 네 scene 수가 실제 작업 범위와 맞는가? | 계획·fixture·실행 근거의 네 scene 범위와 대조했다. **통과** |
| 9 | oracle 버전이 다른가? | Chrome 158 기준 자료와 일치한다. **통과** |
| 10 | CSS 규범 기대값 검증을 구현 결과로 대체하는가? | CRD 기대값과 RuntimeSession의 관측을 구분해 적는다. **통과** |
| 11 | 실행 fixture가 다른 revision인가? | 고정 fixture SHA-256이 비교·실행 자료와 같다. **통과** |
| 12 | used track 검증을 surface pixel 검증으로 확대하는가? | typed/final used track은 runtime 결과로만 기록하고 pixel 경계는 별도 미검증으로 둔다. **통과** |
| 13 | invalid revision 복구가 다른 session 결과인가? | same-session 거부 후 회복으로 범위를 제한한다. **통과** |
| 14 | Android 환경을 실기기로 표시하는가? | Android API 37 ARM64 AVD로 정확히 표기한다. **통과** |
| 15 | Android AVD를 hardware GPU 결과로 표현하는가? | hardware GPU는 미검증으로 유지한다. **통과** |
| 16 | `draw-present`를 pixel readback 증거로 취급하는가? | draw/present와 raw surface pixel을 별도 관측으로 쓴다. **통과** |
| 17 | iOS 환경을 실기기라고 쓰는가? | iOS 26.2 Simulator로 제한한다. **통과** |
| 18 | iOS Simulator 결과를 Metal pixel readback이라고 확대하는가? | raw surface pixel은 미검증으로 남긴다. **통과** |
| 19 | Release artifact 검증을 주장하는가? | Release 산출물은 미검증으로 명시한다. **통과** |
| 20 | WPT 적합성을 주장하는가? | WPT는 미검증으로 표시한다. **통과** |
| 21 | 체크가 비어 있는데 CI green으로 기록하는가? | GitHub check 미보고를 밝히고 CI 성공으로 기록하지 않는다. **통과** |
| 22 | PR diff에서 고친 UTF-16 결함이 빠졌는가? | Android report의 surrogate 경계 누락 수정과 검토 근거를 연결한다. **통과** |
| 23 | Taffy 내부 알고리즘 순서를 입증된 사실처럼 쓰는가? | sizing phase 순서는 미검증으로 남긴다. **통과** |
| 24 | C11.4 완료 체크를 잘못 올리는가? | 상위 C11.4 checkbox는 미완료 상태로 유지한다. **통과** |
| 25 | 상위 C11 완료를 암시하는가? | C11 미완료를 그대로 둔다. **통과** |
| 26 | 공식 완료 집계가 바뀌는가? | `78/214`을 유지하며 추가 완료 수를 더하지 않는다. **통과** |
| 27 | 내부 계약 버전이 불필요하게 상승하는가? | `0.1.0`을 유지한다. **통과** |
| 28 | 별도 fit-content baseline failure를 해결된 것으로 오해하는가? | 두 broad regression을 별도 미해결로 기록한다. **통과** |
| 29 | 공개 로드맵 링크가 잘못된 파일 또는 앵커를 가리키는가? | Tailnet 선택 빌드에서 `/roadmap.html#kanban-heading` route와 heading id를 대조한다. **통과** |
| 30 | 상태 문서 동기화가 API·코드·GitHub Pages 배포를 몰래 포함하는가? | 문서 상태 한 항목만 변경하며 code/API는 그대로 두고 Pages workflow도 실행하지 않는다. **통과** |

## 판정

30개 서로 다른 실패 관점에서 병합 사실, 구현 경계, 근거 링크, 공식 상태를 대조했다. 이 제한 slice는 병합 상태로만 기록하며 C11.4/C11 전체 완료로 취급하지 않는다.
