// 입력 이름은 고정한다. 사용자 경로나 저장한 JSON에서 실행 파일을 고르지 않는다.
export const groups = [
  {id:'SC-DOM-001', scope:'순서와 관계, 텍스트 대입, 자식 교체와 UTF-16 편집', cases:[
    ['order',25,'j10-node-order-2026-12-28'],
    ['text',23,'j10-text-content-2026-12-28'],
    ['editing',38,'j10-dom-editing-2026-12-29'],
  ]},
  {id:'SC-QUERY-001', scope:'자식 목록과 클래스 토큰, 선택자, 배율별 상자 조회', cases:[
    ['collections',28,'j11-dom-collections-2026-12-28'],
    ['tokens',27,'j11-class-list-2026-12-28'],
    ['selectors',21,'j11-selectors-2026-12-28'],
    ['layout',17,'j11-layout-read-2026-12-28'],
  ]},
  {id:'SC-EVENT-001', scope:'전파, 취소와 JS 합성 키보드·포인터 입력', cases:[
    ['events',18,'j12-dom-events-2026-12-28'],
    ['inputs',37,'j12-input-events-2026-12-29'],
  ]},
];
export const cases = groups.flatMap(({id,cases})=>cases.map(([name,count,record])=>({id,name,count,record})));
