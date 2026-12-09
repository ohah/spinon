# C11.4 Blink GridSet pass01 실행 증거 적대적 검토 20개

검토 대상은 같은 폴더의 Chrome oracle, RuntimeSession 입력 표본, 후보 JSON, 후보 일관성 검증 결과와 README다. 이 검토는 Blink 원인 규명이나 RuntimeSession 전체 재실행을 승인하지 않는다.

| # | 실패 관점 | 판정과 근거 |
|---:|---|---|
| 1 | 기준 fixture가 현재 main에서 바뀌었는가 | 통과. 문서의 fixture SHA-256이 저장소 파일과 일치한다. |
| 2 | Chrome binary 식별이 UA 문자열만으로 추정됐는가 | 통과. 버전·arm64 binary SHA-256·공식 archive 메타데이터가 manifest에 있다. |
| 3 | capture scene 수가 의도한 값으로 강제됐는가 | 통과. capture metadata, verifier, 138,240 scene-record 수가 연결된다. |
| 4 | Chrome scene 순서나 중복 누락이 가려졌는가 | 통과. 독립 verifier가 full scene stream을 검사했고 과거 main stream과 138,240개 모두 byte-identical하다. |
| 5 | 압축 hash가 metadata 변경 때문에 다르게 나온 것을 scene 변경으로 오해했는가 | 통과. 압축 hash와 scene-record stream 비교를 분리해 기록했다. |
| 6 | 3,840 sample이 Chrome oracle에 결속되어 있는가 | 통과. 표본 hash와 원본 oracle hash를 metadata와 검증기로 연결한다. |
| 7 | Runtime 입력 표본을 실제 RuntimeSession 출력으로 잘못 부르고 있는가 | 수정·통과. README·STATUS·roadmap에서 Chrome 기대값 입력이라고 구분한다. |
| 8 | sample 순서나 원래 scene index 대응이 잘못됐는가 | 통과. 독립 sample verifier가 3,840개와 원래 index 순서를 검사한다. |
| 9 | 후보 20개가 같은 sample/oracle scene을 가리키는가 | 통과. 후보 검증기가 두 scene index 매핑과 scene metadata를 대조한다. |
| 10 | 후보 item이나 frame component가 Chrome scene에 없는가 | 통과. 후보 검증기가 item ID, component 위치와 Chrome frame을 대조한다. |
| 11 | Chrome expected row/frame이 oracle과 다른가 | 통과. 후보별 row vector와 전체 Chrome item frame을 독립 비교한다. |
| 12 | +1/−1 LayoutUnit 산술이 잘못됐는가 | 통과. 후보 검증기가 delta arithmetic과 1/64 CSS px 환산을 확인했다. |
| 13 | mismatch 분포가 JSON summary와 다른가 | 통과. 20개 후보는 +1 LU 14개, −1 LU 6개다. |
| 14 | 3,820 match 수를 보존된 원시 출력으로 재검증할 수 있는가 | 부분. raw stdout과 collector 코드는 보존되지 않았다. 이번 기록에 한 번의 관측 결과로만 남기며 독립 재현 완료로 취급하지 않는다. |
| 15 | actual 런타임 값이 Chrome expected sample에서 유도됐는가 | 부분. 후보 JSON에 일회성 실행의 actual 값이 기록됐지만 입력 표본만으로는 actual을 재생성할 수 없다. 원인 확정 전에 보존 출력으로 재수집해야 한다. |
| 16 | positive control이 mixed sample 전체를 대신하는가 | 통과. uniform endpoint 11,520-scene 결과는 별도 positive control로만 기록하며 mixed sample pass로 확대하지 않는다. |
| 17 | 전체 138,240 RuntimeSession 실행이 완료된 것처럼 보이는가 | 통과. 전체 RuntimeSession matrix는 미실행이라고 README·STATUS·roadmap에 명시한다. |
| 18 | 408.60초·776.31초가 성능 비교로 해석되는가 | 통과. 해당 시간은 실행 경과 시간이며 benchmark가 아니라고 표시한다. |
| 19 | 표본 결과가 Blink 내부 원인 또는 플랫폼 결과를 증명하는가 | 통과. 원인 단계와 Android/iOS·GPU·WPT 검증이 미확정·미실행임을 분리한다. |
| 20 | 내부 계획·공식 완료 수·계약 버전이 부주의하게 승격됐는가 | 통과. C11.4 미완료, 78/214, 계약 0.1.0을 유지한다. |

## 판정

증거 파일 간 oracle 대응과 후보 산술은 독립 검증됐다. 그러나 RuntimeSession actual 출력과 3,820개 일치 결과는 독립 재생되지 않았으므로 이번 산출물은 원인 규명용 재현 가능한 runtime 증거가 아니다. 이 한계를 문서와 사용자용 roadmap에 표시했으며, 다음 원인 분석 실행은 실제 RuntimeSession 출력을 보존하는 방식으로 다시 수집해야 한다. Content Shell fetch·build gate는 별도의 same-target 자원 예산이 마련될 때까지 닫혀 있다.
