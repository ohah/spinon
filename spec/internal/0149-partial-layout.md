# 0149 · 기본 HTML의 부분 배치

0.1.0-draft · E01 · [비교 기준](../../plan/e01-partial-layout.md) · [실행 근거](evidence/e01-partial-layout-2026-12-29/README.md)

## 호출과 소유권

[기본 HTML 작업자](../../crates/spinon-runtime/src/session/ua_cascade.rs)는 세션마다 `PartialLayout` 하나를 둔다. 스타일을 [배치 입력으로 변환](../../crates/spinon-style-to-layout/src/projection.rs)한 뒤 [계산기](../../crates/spinon-layout/src/compute.rs)에 문서, 선택적 이미지 크기, 텍스트 엔진과 직전 성공분을 넘긴다. 호출 예시는 다음과 같다.

```rust
let mut cache = PartialLayout::default();
let first = TaffyLayoutEngine.compute_root_html_partial(&a, None, &text_engine, &mut cache)?;
let next = TaffyLayoutEngine.compute_root_html_partial(&b, None, &text_engine, &mut cache)?;
let stats = cache.stats();
```

각 호출은 독립적인 전체 `LayoutOutput`을 반환한다. `first`의 프레임·변경 번호는 그대로 유지한다. 같은 세대 안에서 변경 번호가 같아도 스타일과 자식을 다시 검사한다. 문서와 화면의 새 번호는 이번 입력에서 가져온다. 캐시에 문서, 텍스트, GPU 리소스, Taffy 노드 번호, 계산식 주소를 보관하지 않는다. [분리된 노드 변경의 전체 장면 재사용](0035-c05-runtime-result-cache.md)과 [스타일 재계산](0036-c05-runtime-incremental-restyle.md)은 별도 단계다.

## 적용 조건

[부분 배치](../../crates/spinon-layout/src/calc_tree/partial.rs)는 작업자 안에서 같은 문서 세대, 루트, 루트 크기 정책, 화면 크기와 환경 변경 번호를 요구한다. 요청마다 구조와 자원, 스타일을 검증하고 후위 순회로 자식부터 비교한다.

1. Flex 항목 중 정적 Flex와 그 안의 빈 상자를 대상으로 한다. 문단 또는 이미지가 있는 항목과 그 조상은 다시 계산한다. 문서 전체에 Grid, CSS 계산식, 비정적 위치, 숨긴 배치 노드, 인라인 상자, 기준선 전파 경로가 있거나 배치 노드가 4,096개를 넘으면 전체 계산을 쓴다. 이 수는 캐시가 보관할 항목의 상한이다.
2. 외부 노드 ID, 순서가 있는 자식 목록과 레이아웃 스타일이 모든 자손까지 일치해야 한다. 한 요청 내부의 Taffy 캐시에서 찾지 못한 최종 배치만 비교한다. 축, 크기 결정 방식, 부모 크기, 알려진 치수와 확정 여부, 사용 가능한 공간, 여백 겹침을 포함한 전체 배치 입력이 같아야 한다. 이번 요청의 별도 측정 결과를 다음 요청으로 넘기지 않는다.
3. 조건을 통과하면 자손의 내부 배치와 줄 번호를 복원한다. 바깥 상자의 위치와 순서는 현재 부모가 정한다. 해당 상자의 절대 좌표와 크기까지 같으면 내부의 프레임, 사용한 상자 변과 그리기 순서를 복사한다. 형제 변경 등으로 이동한 경우에는 자손의 절대 좌표까지 다시 계산한다. 제거된 노드가 들어갈 수 없도록 현재 트리로 결과를 구성한다.
4. `stats().reused_layouts`는 이전 계산으로 답한 최종 배치 호출 수다. `reused_frames`는 그중 좌표 계산까지 생략한 자손 수다. 두 수의 단위가 다르다. 스타일 투영, 트리 생성과 검증, 문단·이미지 측정, 장면 생성과 GPU 제출 비용은 포함하지 않는다.

## 실패와 플랫폼

입력 검증, 측정, Taffy 또는 프레임 오류는 전체 계산과 같은 `LayoutError`로 반환한다. 스타일 계층은 기존 `StyleLayoutError`를 사용한다. 오류, 빈 문서, 강제 재계산과 게시 직전 더 최신 요청이 들어온 경우에는 그 결과를 다음 부분 계산에 쓰지 않는다. 작업자 종료 시 보관한 상태를 해제한다. 화면은 [완전한 장면 단위](../0002-ui-tree-events.md)로 게시한다.

Android와 iOS의 기본 HTML은 같은 Rust 구현을 쓴다. 웹의 배치는 브라우저가 담당한다. 프레임워크별 API 변경은 없다. 다른 프로파일, Grid·문단 내부의 부분 계산, GPU 일부 영역만 다시 그리기와 실기기 성능은 이 계약에 포함하지 않는다.
