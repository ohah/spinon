# C11.4 two-fit overflow fixture 복구 · PR 변경분 실패 관점 검토 30개

- 검토 기준: 현재 PR 후보의 staged diff
- 검토 대상: two-fit 혼합 최소 크기 테스트의 누락 입력 복구, 계획 실행 조건 보강, 원본 근거와 Tailnet 동기화 기록
- 제품 Rust 구현 변경: 없음
- 제품 RuntimeSession 120,960-scene matrix: 미실행. fixture metadata 검증만 실행
- 검토 중 수정: 계획 상단의 최신 검토 링크가 pass04에서 멈춰 있던 것을 pass05로 고치고 대상 계획 SHA-256 `773990166aefb9350f800b660548840c676f7e807255f7f0b0b6c814e790170f`와 일치하도록 다시 stage했다.

| # | 공격 관점 | 확인 및 판정 |
|---:|---|---|
| 1 | 관련 없는 제품 변경이 fixture PR에 섞임 | staged 경로는 계획·근거·비교 fixture 및 `.gitattributes`에 한정되고 Rust 제품 소스 변경은 0개다. **통과.** |
| 2 | 컴파일에서 읽는 correction JSON 경로가 복구 파일과 다름 | tracked `matrix.rs`의 `include_str!` 상대 경로를 신규 JSON 경로와 비교했다. **통과.** |
| 3 | 컴파일에서 읽는 PNG 경로가 복구 파일과 다름 | `include_bytes!` 경로, 신규 PNG 경로와 correction metadata의 상대 경로가 같다. **통과.** |
| 4 | 두 파일 중 하나가 PR에 누락 | staged diff에 JSON과 PNG 두 파일이 모두 새 파일로 포함됐다. **통과.** |
| 5 | correction 문서가 JSON으로 파싱되지 않음 | staged JSON 10개를 모두 파싱했고 correction schema를 읽었다. **통과.** |
| 6 | correction 입력이 다른 scene·topology를 가리킴 | scene `86112`, fit positions `[5,6]`, caps `["0px","0%"]`, `span2Six-forward`, mask `0`을 metadata와 Rust assertion에서 대조했다. **통과.** |
| 7 | 화면 좌표가 문서와 다름 | 40×220px Grid, 30px payload overflow, 250px 마지막 line bottom이 correction metadata에 기록되어 있다. **통과.** |
| 8 | PNG 바이트가 correction metadata와 다름 | PNG SHA-256이 JSON의 `screenshot.sha256`과 같다. **통과.** |
| 9 | PNG 바이트가 Rust test constant와 다름 | 같은 SHA-256을 test constant 및 기존 assertion과 대조했다. **통과.** |
| 10 | viewport 크기와 이미지 픽셀 크기가 다름 | JSON은 1280×900이고 실제 PNG도 1280×900이다. **통과.** |
| 11 | 검토자가 다른 장면 화면을 올바른 캡처로 오인 | 실제 화면을 열어 grid/text 캡처임을 확인했다. 장면·mask의 기계적 일치는 metadata/hash test가 담당하며 시각 확인만으로 판정하지 않는다. **통과.** |
| 12 | 이전 잘못된 장면 자료가 새 캡처와 혼동 | README에서 scene 73824의 이전 선택과 scene 86112의 corrected capture를 구분하고, 이전 선택의 hash를 보존한다. **통과.** |
| 13 | 이전 fixture의 파일 경로를 코드가 계속 참조 | 활성 `include_str!`·`include_bytes!` literal은 corrected 파일을 가리킨다. **통과.** |
| 14 | fixture-test feature 없이 선택 테스트가 0개 실행돼 성공 오인 | 원본 no-feature 로그는 `running 0 tests`, exit 0으로 보존되고 JSON에서 무효 실행으로 분류한다. **통과.** |
| 15 | 수정된 test 명령에서 feature gate가 빠짐 | 계획의 listing 및 실행 명령 모두 `--lib --features c11-4-grid-track-sizing-fixture-test`를 포함한다. **통과.** |
| 16 | Cargo selector typo 또는 중복 매치 | candidate `-- --list` 출력에서 metadata test의 정규화된 전체 이름이 한 번 나온다. **통과.** |
| 17 | listing 결과만으로 테스트 실행 통과 주장 | 별도 실행 로그에 정확한 test가 `running 1 test`, `1 passed`로 기록됐다. **통과.** |
| 18 | candidate test가 실제로 실행되지 않음 | 고정 HEAD snapshot에 두 candidate 파일만 추가한 조건에서 metadata test 1/1, 8.40초 결과가 원본 로그에 있다. **통과.** |
| 19 | metadata 검증을 레이아웃 matrix 통과로 확대 | README와 review는 candidate test가 92,160-scene oracle metadata/hash를 확인했고 RuntimeSession layout matrix는 미실행임을 분리한다. **통과.** |
| 20 | compiler failure의 실제 입력 누락 원인을 숨김 | 원본 compile log는 main snapshot에서 JSON과 PNG 두 include 입력을 찾지 못한 오류를 각각 기록한다. **통과.** |
| 21 | current-source 실험이 untracked WIP를 포함했다고 오해 | manifest는 commit `8de0074ffef12ceb9928baf72729003f58655050` snapshot을 Git tracked HEAD로 만들고 WIP를 제외했다고 기록한다. **통과.** |
| 22 | source manifest의 revision이 현재 기준 HEAD와 불일치 | 현재 `HEAD`와 `origin/main`이 manifest commit `8de0074ffef12ceb9928baf72729003f58655050`이다. **통과.** |
| 23 | 최신 계획과 pass05 검토의 hash가 다름 | staged 계획 SHA-256과 pass05 검토의 대상 hash가 모두 `773990166aefb9350f800b660548840c676f7e807255f7f0b0b6c814e790170f`다. **통과.** |
| 24 | 계획 페이지가 pass05 대신 오래된 검토를 연결 | 계획 상단에서 pass05를 첫 링크로 연결하고 pass03·pass04 이력을 별도로 남긴다. **통과.** |
| 25 | 전체 matrix 분모와 batch 분모를 혼동 | 계획은 120,960 scene과 900 track-list batch를 각각 확인하도록 한다. **통과.** |
| 26 | 회귀 및 recovery test 결과가 한 selector로 뭉개짐 | 계획은 legacy·adjacent·six-row 및 rejection/recovery의 exact selector를 개별 나열하고 matrix 분모를 따로 둔다. **통과.** |
| 27 | 긴 matrix가 timeout으로 끝났는데 통과 처리 | 계획은 이전 유효 실행의 약 2,633초를 적고 더 짧은 외부 timeout 종료를 무효로 규정한다. **통과.** |
| 28 | fixture 복구만으로 공식 기능 완료·버전 상승 주장 | STATUS·0059·공개 roadmap 상태를 이 PR에서 완료로 바꾸지 않고, `78/214`, C11.4/C11 미완료, `0.1.0` 유지가 계획에 명시돼 있다. **통과.** |
| 29 | 과거 Tailnet sync 자료를 최신 계획의 동기화 증거로 오인 | evidence는 PR #1409/pass02의 과거 동기화로 표시한다. pass05 최신 계획은 merge 후 별도 Tailnet sync·브라우저 확인을 해야 하며 현재 동기화로 주장하지 않는다. **주의: merge 후 갱신 예정.** |
| 30 | 메인에 이미 병합된 검증 파일이나 사용자 WIP가 삭제됨 | origin/main과 같은 경로·같은 blob인 미추적 파일은 0개였고, staged 삭제는 없으며 unstaged 기존 삭제와 미추적 WIP는 수정하지 않았다. **통과.** |

**판정:** 이 변경은 누락된 compile-time fixture와 재검증 계획의 입력 경계를 복구한다. candidate metadata test는 통과했지만 120,960-scene RuntimeSession matrix는 아직 실행하지 않았다. Tailnet의 최신 pass05 반영은 병합 뒤 수행한다. 이 PR은 CSS 지원 완료를 표시하지 않는다.
