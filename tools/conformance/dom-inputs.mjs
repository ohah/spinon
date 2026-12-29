// 입력 이름은 고정한다. 사용자 경로나 저장한 JSON에서 실행 파일을 고르지 않는다.
export const groups = [
  {id:'SC-DOM-001', scope:'순서와 관계, 텍스트 대입, 자식 교체와 UTF-16 편집, 분리 복제와 동등성, 같은 문서의 복사와 분리, 일괄 편집과 위치 지정 삽입, 속성 순서와 접근성 문자열', cases:[
    ['order',25,'j10-node-order-2026-12-28'],
    ['text',23,'j10-text-content-2026-12-28'],
    ['editing',38,'j10-dom-editing-2026-12-29'],
    ['clone',31,'j10-clone-2026-12-29'],
    ['owners',23,'j10-document-nodes-2026-12-29'],
    ['children',34,'j10-children-2026-12-29'],
    ['adjacent',31,'j10-adjacent-2026-12-29'],
    ['attributes',25,'j10-attribute-order-2026-12-29'],
    ['aria',53,'j10-aria-reflection-2026-12-29'],
  ]},
  {id:'SC-QUERY-001', scope:'자식 및 자손 목록, 이름 검색과 클래스 토큰, 선택자, 배율별 상자 조회와 사용자 데이터', cases:[
    ['collections',28,'j11-dom-collections-2026-12-28'],
    ['descendants',26,'j10-descendants-2026-12-29'],
    ['names',21,'j10-document-names-2026-12-29'],
    ['tokens',27,'j11-class-list-2026-12-28'],
    ['selectors',21,'j11-selectors-2026-12-28'],
    ['layout',17,'j11-layout-read-2026-12-28'],
    ['dataset',24,'j11-data-attributes-2026-12-29'],
  ]},
  {id:'SC-EVENT-001', scope:'전파, 취소와 사용자 정의 이벤트, JS 합성 키보드·포인터 입력', cases:[
    ['events',18,'j12-dom-events-2026-12-28'],
    ['custom',26,'j12-custom-event-2026-12-29'],
    ['inputs',37,'j12-input-events-2026-12-29'],
  ]},
  {id:'SC-CSSOM-001', scope:'인라인 선언과 계산값 열거, 표시 유형과 키워드·자동 높이·Flex 양축·Grid의 선과 반복 및 자동 배치, 기준 상자 변경', cases:[
    ['inline',27,'c29-inline-style-2026-12-29'],
    ['computed',27,'c29-resolved-box-2026-12-29'],
    ['containers',18,'c21-size-2026-12-29'],
    ['containerbox',18,'c21-content-box-2026-12-29'],
    ['containerflow',18,'c21-block-ancestors-2026-12-29'],
    ['indices',27,'c29-computed-indices-2026-12-29'],
    ['containerauto',18,'c21-size-contained-height-2026-12-29'],
    ['containerflex',18,'c21-flex-containers-2026-12-29'],
    ['containercolumn',18,'c21-column-containers-2026-12-29'],
    ['containergrid',18,'c21-grid-containers-2026-12-29'],
    ['containerline',18,'c21-grid-lines-2026-12-29'],
    ['containerrepeat',18,'c21-grid-repeat-2026-12-29'],
    ['containerimplicit',18,'c21-grid-auto-tracks-2026-12-29'],
    ['displays',19,'c29-computed-display-2026-12-29'],
    ['keywords',28,'c29-computed-keywords-2026-12-29'],
  ]},
  {id:'SC-OBSERVE-001',scope:'교차 관찰의 임계값, 여백과 지정 루트, 스크롤 창·clip 전환과 기기 픽셀 크기, 관찰 취소와 재등록',cases:[
    ['margins',42,'j12-viewport-margin-2026-12-29'],
    ['pixels',21,'j12-device-pixels-2026-12-29'],
    ['precision',30,'j12-observer-options-2026-12-29'],
    ['batches',32,'j12-resize-batches-2026-12-29'],
    ['roots',37,'j12-observer-root-2026-12-29'],
    ['scrollmargin',42,'j12-scroll-margin-2026-12-29'],
    ['scrollclip',42,'c13-document-clip-2026-12-29'],
  ]},
];
export const cases = groups.flatMap(({id,cases})=>cases.map(([name,count,record])=>({id,name,count,record})));

// 첫 보관본에서 사용한 입력 순서를 유지한다. 새 검사 실패를 이 목록으로 재시도하지 않는다.
const original = ['order','text','editing','collections','tokens','selectors','layout','events','inputs'];
export const originalCases = original.map(name=>cases.find(item=>item.name===name));
const style = ['order','text','editing','clone','collections','tokens','selectors','layout','events','inputs','inline','computed'];
export const styleCases = style.map(name=>cases.find(item=>item.name===name));
const containers = ['order','text','editing','clone','children','collections','tokens','selectors','layout','events','inputs','inline','computed','containers'];
export const containerCases = containers.map(name=>cases.find(item=>item.name===name));
const observers = [...containers,'containerbox','containerflow','indices','margins','pixels'];
export const observerCases = observers.map(name=>cases.find(item=>item.name===name));
const attributes = [
  'order','text','editing','clone','children','attributes',
  'collections','tokens','selectors','layout','dataset','events','inputs',
  'inline','computed','containers','containerbox','containerflow','indices','margins','pixels','roots',
];
export const attributeCases = attributes.map(name=>cases.find(item=>item.name===name));
const clips = [
  ...attributes.slice(0, 19),'containerauto','containerflex',
  'keywords','margins','pixels','roots','scrollmargin','scrollclip',
];
export const clipCases = clips.map(name=>cases.find(item=>item.name===name));
const collections = [...clips.slice(0,5),'adjacent',...clips.slice(5,7),'descendants',...clips.slice(7)];
export const collectionCases = collections.map(name=>cases.find(item=>item.name===name));
const delivery = [
  ...collections.slice(0,23),'containercolumn','containergrid',...collections.slice(23,26),
  'batches',...collections.slice(26),
];
export const deliveryCases = delivery.map(name=>cases.find(item=>item.name===name));
const options = [
  'order','text','editing','clone','owners','children','adjacent','attributes',
  'collections','descendants','tokens','selectors','layout','dataset','events','custom','inputs',
  'inline','computed','containers','containerbox','containerflow','indices','containerauto','containerflex',
  'containercolumn','containergrid','displays','keywords','margins','pixels','precision','batches','roots',
  'scrollmargin','scrollclip',
];
export const optionCases = options.map(name=>cases.find(item=>item.name===name));
