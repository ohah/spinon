# C11.4 two-fit overflow fixture 복구 · 실패 관점 검토 20개

- 검토 대상: JSON correction metadata, corrected PNG, 사전 비교 README 연결과 계획된 compile-time include 관계
- 기준 source: main commit `48e0c2830ad97a17568d13107ef017d1a6f5dfcb`; PR 대상은 아래 두 파일과 README의 문서 연결뿐
- 제품 Rust 코드 변경: 없음

| # | 공격 관점 | 검증 및 판정 |
|---:|---|---|
| 1 | fixture 파일이 main에 이미 있어 중복 추가 | 두 exact path에 `git ls-tree HEAD` 결과가 없고 현재 status는 `??`다. **통과.** |
| 2 | 파일 경로가 tracked Rust include와 다름 | `matrix.rs`의 `include_str!` 및 `include_bytes!` literal과 대조했다. **통과.** |
| 3 | correction JSON이 잘못된 schema | schema가 `spinon.c11-4.root-html-row-span-two-fit-mixed.overflow-screenshot-correction/v1`이다. **통과.** |
| 4 | correction이 다른 scene을 지시 | JSON과 matrix assertion 모두 scene `86112`다. **통과.** |
| 5 | fit positions가 선택 기준과 불일치 | JSON은 `[5,6]`; test assertion도 `[5,6]`이다. **통과.** |
| 6 | cap 순서가 달라져 zero-cap profile을 바꿈 | metadata가 `["0px","0%"]`를 지정하고 test가 같은 순서를 검사한다. **통과.** |
| 7 | minimum mask가 잘못됨 | JSON의 mask `0`이 Rust assertion과 같다. **통과.** |
| 8 | Grid 기준 좌표가 다름 | `[0,0,40,220]` CSS px frame을 correction JSON과 코드 assertion이 공유한다. **통과.** |
| 9 | overflow payload 위치나 높이가 다름 | `[0,220,40,30]` payload frame을 JSON과 test가 확인한다. **통과.** |
| 10 | text line 끝 좌표가 frame과 불일치 | line bottom `250 CSS px`와 220px Grid edge의 30px 차이가 JSON에 있다. **통과.** |
| 11 | PNG 바이트가 test constant와 다름 | PNG SHA-256이 JSON 및 Rust constant의 `8c7667…d5c8`과 일치한다. **통과.** |
| 12 | PNG dimension이 캡처 viewport와 불일치 | 실제 파일은 1280×900이며 Chrome capture viewport와 같다. **통과.** |
| 13 | 다른 scene의 화면을 corrected 경로에 둠 | correction JSON·scene index·fit assignment·mask와 파일의 capture name을 함께 대조했다. **통과.** |
| 14 | 이전 이미지나 증거를 덮어써 audit trail을 잃음 | 기존 overflow sample은 보존하고 README에서 이전 선택과 교정 scene을 구분한다. **통과.** |
| 15 | 이전 screenshot의 hash 검증이 깨짐 | 이전 JSON hash와 원래 Rust constant는 변경하지 않는다. **통과.** |
| 16 | compile을 위해 임의 placeholder를 추가 | 원본 workspace 파일 바이트만 복구하고 빈 파일 생성이나 변환을 하지 않는다. **통과.** |
| 17 | 제품 로직 변경이 함께 섞임 | PR 범위는 두 evidence input과 README 연결이며 Rust source는 건드리지 않는다. **통과.** |
| 18 | one-fit 120,960 matrix 결과로 과장 | 이 PR은 fixture 컴파일 blocker 복구일 뿐이며 one-fit matrix 실행을 완료로 표시하지 않는다. **통과.** |
| 19 | 모바일·GPU·WPT 결과로 확대 | 캡처는 Chrome 157 사전 비교 입력이며 Native/GPU/WPT 결과를 주장하지 않는다. **통과.** |
| 20 | 지원 상태나 공식 완료 수치 상승 | `STATUS`, 0059, 공식 완료 수 및 CSS 지원 범위는 이 PR에서 변경하지 않는다. **통과.** |

**판정:** 두 파일은 main의 실제 test compile dependency이며 고정 hash·scene metadata와 일치한다. 이 검토는 fixture feature test 실행이나 제품 동작 검증을 대신하지 않는다.
