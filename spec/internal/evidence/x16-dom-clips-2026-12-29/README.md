# X16 · 크기 조건과 스크롤 창을 포함한 27종

2026-12-29 · 0.1.0-draft · [비교 기준](../../../../plan/x16-dom-clips.md) · [앱 일괄 검사](../../../0009-conformance-scenarios.md#dom-앱-일괄-검사)

## 새 앱에서 비교한 범위

macOS ARM64, Node 24.20.0, Bun 1.4.2, Rust 1.100.0에서 React 19.2.8 문서를 Vite 8.3.1과 Rspack 2.2.7로 각각 빌드했다. Chrome 159, Android 17 API 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator에서 [27종 731행](matrix.json)을 대조했다. 새 앱 162개에서 초기 화면과 두 번의 실행 결과를 확인했다. 버튼 동작 324회, 화면 486장, 보관 파일 1,252개다. 22종의 앞선 결과도 새로 실행했다. 합치는 과정에서 이전 앱의 화면이나 빌드 기록을 재사용하지 않았다.

| 추가 입력 | 행 수 | 확인한 차이 |
| --- | ---: | --- |
| [크기 격리 상자의 자동 높이](../c21-size-contained-height-2026-12-29/README.md) | 18 | 자식의 기여와 최소·최대 높이 |
| [Flex 배분](../c21-flex-containers-2026-12-29/README.md) | 18 | 가용 공간과 분배된 크기 |
| [CSS 키워드](../c29-computed-keywords-2026-12-29/README.md) | 28 | 계산값 열거와 변경 뒤 조회 |
| [스크롤 여백](../j12-scroll-margin-2026-12-29/README.md) | 42 | 관찰 영역을 넓히거나 줄이는 경우 |
| [스크롤 창을 clip으로 변경](../c13-document-clip-2026-12-29/README.md) | 42 | 안쪽과 바깥쪽에서 잘리는 위치 |

[항목과 순서](../../../../tools/conformance/dom-inputs.mjs), [수집과 대조](../../../../tools/conformance/dom.mjs), [세 배율 입력의 교체와 누락 검사](../../../../tools/conformance/check.test.mjs)를 사용했다. 이번 앱 실행은 [입력 보관 수 변경](../e07-moving-content-2026-12-29/README.md) 전의 빌드를 사용했다. 기기에서 앱을 실행해 얻은 자료와 변경 후의 보관본 대조를 구분한다.

## 저장소 전체의 보관 기록 판정

[재현](replay.json)과 [엄격 판정](strict.json)은 13개 시나리오의 43개 자료 폴더, 파일 2,817개와 검사 50개를 다룬다. 세 플랫폼의 판정 39개 중 통과 27개, 실패 3개, 일부 확인 3개, 차단 5개, 해당 없음 1개다. 두 모바일의 기본 글꼴 이름과 웹에서 교체 중인 버튼의 클릭이 여전히 다르다. 모바일 입력별 프레임 추적, Android 접근성 전환, 비동기 완료와 표면 영구 손실에 대한 판정도 남았다. 이 수치는 실기기 호환률이나 출시 승인 비율이 아니다.

```sh
p=spec/internal/evidence/x16-dom-clips-2026-12-29
bun run test:conformance:dom --verify "$p"
bun run test:conformance:dom --verify-attributes spec/internal/evidence/x16-dom-attributes-2026-12-29
node --test tools/conformance/check.test.mjs
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
```

마지막 명령은 위 차이로 종료값 2다. [이전 22종](../x16-dom-attributes-2026-12-29/README.md)은 별도의 인자로만 판정한다. 새 실행에서 자료가 빠져도 이전 범위를 적용하지 않는다.
