// 각 비교기의 인자는 고정한다. 입력 경로는 보관된 결과만 가리키며 수집 모드로 넘어가지 않는다.
import {createHash} from 'node:crypto';
import {lstatSync,readFileSync,readdirSync} from 'node:fs';
import {join} from 'node:path';
import {groups} from './dom-inputs.mjs';

const cli='packages/cli/scripts/';
const css='tools/css-reference/s08/';
const bundlers=['vite','rspack'];
const both=(script,dir)=>bundlers.map(b=>[cli+script,dir+'/'+b,'--verify']);
const proof=name=>'spec/internal/evidence/'+name+(/-20\d\d-\d\d-\d\d$/.test(name)?'':'-2026-12-28');
const make=(kind,results,scope,inputs,commands)=>{
  const paths=inputs.map(proof);
  const [web,android,ios]=results;
  return {id:'SC-'+kind+'-001',results:{web,android,ios},scope,paths,commands:commands(...paths)};
};

export const catalog=[
  make('UI',['pass','pass','pass'],'빈 문서와 혼합 자식 순서',['s08-ui'],d=>[
    [cli+'check-mixed.mjs',d+'/empty','--verify'],[cli+'verify-dom.mjs',d,'mixed']]),
  make('CSS',['pass','fail','fail'],'블록 9개의 엄격 비교에서 모바일 기본 글꼴 이름이 다름',['s08-block'],d=>[
    [css+'verify.mjs',d]]),
  make('INPUT',['partial','partial','partial'],'기본 웹 문서 앱은 교체 중 호출 0회, 변경 전과 browser 설정은 1회. 웹의 취소와 다중 접촉, 중복 종료 요청과 콜백 주입을 분리해 확인. Chrome 입력 144건 중 133건은 장면의 시작·표시 순번 일치. 8건은 순번 차이, 3건은 추가 그리기. 내부 선택 번호와 실기기 표시는 미검증. 모바일 연속 탭과 교체 기각 및 제출 확인. iOS와 Android의 취소와 시험용 중복 종료 확인. Android AVD의 이동 이력과 대기 중 이동·취소·두 손가락 입력 및 후속 탭을 확인. iOS Simulator에서 중복 종료 시 보류한 탭의 순서와 길게 누르기·이동 시 폐기 확인. 모든 취소의 프레임은 미검증. 앱 링크와 버튼의 클릭 취소와 라우터 이동 확인. 단일 터치의 활성 경로와 표시 복원 및 비활성 버튼의 클릭 차단 확인. 웹의 터치 도중 링크 교체·주소 변경과 후속 정상 탭 대조',
    ['s08-touch','s08-web-touch','s08-button-taps-2026-12-29','e07-touch-2026-12-29','e07-burst-touch-2026-12-29','s08-tap-frames-2026-12-29','s08-replaced-frame-2026-12-29','s08-ios-cancel-2026-12-29','j12-routed-click-2026-12-29','s08-android-cancel-2026-12-29','s08-web-terminal-2026-12-30','s08-web-presentation-2026-12-30','s08-android-batched-motion-2026-12-31','s08-ios-pending-taps-2026-12-31','c20-tap-state-2026-12-30','s08-link-tap-2026-12-31'],(d,guard,buttons,first,latest,frames,replaced,cancellation,routed,androidCancel,webTerminal,webPresentation,motion,iosPending,tap,links)=>[
      ...both('gesture/check.mjs',d),...both('gesture/check.mjs',first),...both('gesture/check.mjs',latest),[cli+'guard/check.mjs',guard,'--verify'],[cli+'guard/mobile.mjs',guard,'--verify'],
      [cli+'guard/document.mjs',buttons,'--verify'],
      [cli+'burst/verify-frames.mjs',frames],[cli+'burst/replace/verify.mjs',replaced],
      [cli+'routed-click/verify.mjs',routed],[cli+'check-click.mjs',routed+'/buttons','--verify'],
      [cli+'burst/cancel/verify.mjs',cancellation],[cli+'burst/cancel/verify.mjs','--android',androidCancel],
      [cli+'burst/cancel/verify.mjs','--android',androidCancel+'/repeat'],
      [cli+'guard/terminal/verify.mjs',webTerminal],
      [cli+'guard/presentation/verify.mjs',webPresentation],
      [cli+'burst/motion/verify.mjs',motion],[cli+'burst/ios-pending/verify.mjs',iosPending],
      [cli+'tap-state/verify.mjs',tap],[cli+'guard/links/verify.mjs',links]]),
  make('ASYNC',['blocked','blocked','blocked'],'동기 조회와 콜백 순서를 확인했으며 공개 완료 신호 계약은 미정',
    ['s08-async','u02-async','u04-async-2026-12-29','d01-async-2026-12-29','j11-data-async-2026-12-29','u06-input-async-2026-12-29','j10-names-async-2026-12-29','u06-enter-async-2026-12-29','j12-routed-async-2026-12-29','s08-terminal-async-2026-12-30'],(...runs)=>runs.flatMap((dir,i)=>
      i===runs.length-1?bundlers.map(b=>[cli+'async/verify.mjs',dir,b,'web']):
        [[cli+'async/verify.mjs',dir,...(i===runs.length-2?[]:['--records-only'])]])),
  make('DIAG',['pass','pass','pass'],'플랫폼을 지정한 개발용 CSS 진단 명령',['s08-css-diagnostic'],d=>[
    [cli+'check-css-diagnostics.mjs',d,'--verify']]),
  make('LIFE',['na','blocked','blocked'],'이전 프레임을 거부하고 Android 연결 실패 시 응답을 보류했다. 영구 손실 정책은 미정',
    ['s08-surface','s11-android-attach-2026-12-31'],(d,attach)=>[
      [css+'lifecycle/verify.mjs',d],[cli+'rotation/verify.mjs',d+'/rotation'],[cli+'lifecycle/attach/verify.mjs',attach]]),
  make('A11Y',['pass','pass','pass'],'버튼 이름과 단일 활성화. Android 변경 전 처음 읽은 값의 불일치 15건, 변경 후 56단계 모두 일치',
    ['s08-button-name','j12-activation-names-2026-12-29','s08-android-accessibility-transitions-2026-12-29'],(d,current,changes)=>[
      ...both('button-name/check.mjs',d),...both('button-name/check.mjs',current),[cli+'button-name/transitions/verify.mjs',changes]]),
  make('HTML',['pass','pass','pass'],'아홉 요소의 저장과 초기화 5단계, 이미지의 원본과 표시 크기, 숨김과 빈 상자에서 교체와 복원 및 요소 타입, 속성, 주소, 링크의 관계와 본문',
    ['x16-html-matrix','r01-image-dimensions-2026-12-31','r01-image-boxes-2026-12-31',
      'r01-element-types-2026-12-31','r01-html-attributes-2026-12-31','r01-link-address-2026-12-31','r01-link-relations-2026-12-31'],
    (d,images,boxes,types,attributes,address,relations)=>[
      [cli+'check-html.mjs',d,'--verify'],
      [cli+'check-html.mjs',join(images,'record'),'--verify'],
      [cli+'verify-dom.mjs',images,'imagedimensions'],
      [cli+'dom/verify-image-dimensions.mjs',images],
      [cli+'verify-dom.mjs',boxes,'imageboxes'],
      [cli+'dom/verify-image-boxes.mjs',boxes],
      ...['imagedimensions','layout'].map(k=>[cli+'verify-dom.mjs',join(boxes,k),k]),
      ...['layout','clone','groupfields'].map(k=>[cli+'verify-dom.mjs',join(images,k),k]),
      [cli+'element-types/verify.mjs','element',types],
      [cli+'element-types/verify.mjs','attributes',attributes],
      [cli+'element-types/verify.mjs','address',address],
      [cli+'element-types/verify.mjs','relations',relations],
    ]),
  make('KEYBOARD',['pass','pass','pass'],'한 줄 입력의 모드와 Enter 표시, iOS 한국어 키보드 탭과 재열기, 모바일 편집기의 조합 종료, 제어 값 대입 후 선택 범위와 다음 입력, 읽기 전용에서 선택과 변경 차단 및 다시 편집하기, 앱에서 직접 지정한 범위의 교체와 조합 뒤 적용 및 재요청, 커서 이동과 편집기 선택 조회, 앱 입력 이벤트의 대상·전파와 같은 조합 문자 재지정, 선택 범위와 커서 이동 알림, 편집기 응답 뒤 선택 방향과 반복 요청, 입력 사이의 포커스 이동과 활성 요소, 공통 조상과 입력의 포커스 선택자 및 CSS 표시, 편집 가능 여부와 안내 문구 전환, 필수 입력과 선택 입력의 속성 및 형제 스타일, 값이 없을 때의 유효성과 invalid 전파, 범위 교체와 앱 오류, 초기값, 종류별 선택, URL 보정과 형식 오류, 이메일 주소와 목록의 유효성, 종류 전환과 값 보존, 숫자 입력의 변환과 범위·간격 검사를 대조한 모바일 세션',
    ['u06-keyboard-2026-12-29','u06-enter-key-2026-12-29','u06-keyboard-screen-2026-12-29','u06-selection-2026-12-29','u06-composition-end-2026-12-29','u06-readonly-2026-12-30','u06-input-range-2026-12-30','u06-selection-read-2026-12-30','j12-editor-input-2026-12-30','u06-selection-events-2026-12-30','u06-direction-2026-12-30','j12-editor-focus-2026-12-30','c20-editor-state-2026-12-30','c20-editor-eligibility-2026-12-30','c20-required-2026-12-31','c20-validity-2026-12-31','u06-range-text-2026-12-31','c20-custom-validity-2026-12-31','u06-input-default-value-2027-01-01','u06-input-kinds-2027-01-01','c20-url-validity-2027-01-01','c20-email-validity-2027-01-01','u06-input-modes-2027-01-01','u06-number-value-2027-01-01','c20-number-validity-2027-01-01'],
    (mode,enter,screen,selection,composition,locked,range,position,events,notices,direction,focus,state,eligibility,required,validity,replacement,custom,current,kinds,urls,emails,modes,numeric,constraints)=>[
      [cli+'keyboard/verify.mjs',mode],[cli+'keyboard/verify.mjs','--enter',enter],
      [cli+'keyboard/verify.mjs','--field',screen],[cli+'keyboard/screen.mjs',screen],
      [cli+'selection/verify.mjs',selection],
      [cli+'composition/verify.mjs',join(selection,'composition')],
      [cli+'composition/verify.mjs',composition],
      [cli+'readonly/verify.mjs',locked],
      [cli+'composition/verify.mjs',join(locked,'composition'),'--current'],
      [cli+'input-range/verify.mjs',range],
      [cli+'selection-read/verify.mjs',position],[cli+'editor-input/verify.mjs',events],
      [cli+'selection-events/verify.mjs',notices],[cli+'selection-direction/verify.mjs',direction],
      [cli+'editor-focus/verify.mjs',focus],[cli+'editor-state/verify.mjs',state],
      [cli+'editor-eligibility/verify.mjs',eligibility],[cli+'required/verify.mjs',required],
      [cli+'validity/verify.mjs',validity],
      [cli+'input-range/verify-values.mjs',replacement,custom,current,kinds,urls,emails,modes,numeric,constraints]]),
  ...groups.map(({id,scope,cases})=>{
    const paths=cases.map(([, ,record])=>proof(record));
    const commands=cases.map(([kind],i)=>[cli+'verify-dom.mjs',paths[i],kind]);
    // 한 입력과 같은 호스트에서 다시 돌린 주변 동작을 함께 확인한다. 41종 일괄 실행은 별도다.
    function addRun(record,kind,related,detail){
      const extra=proof(record);
      paths.push(extra);
      scope+=detail;
      commands.push([cli+'verify-dom.mjs',extra,kind]);
      for(const name of related)commands.push([cli+'verify-dom.mjs',join(extra,name),name]);
    }
    if(id==='SC-DOM-001'){
      addRun('j10-element-names-2026-12-29','localnames',['htmlns'],
        ' 및 일반 요소의 이름과 옵션 변환, 이름공간 재검사');
      addRun('j10-create-element-ns-2026-12-29','htmlns',['namespaces','clone','selectors'],
        ' 및 HTML 이름공간 생성과 조회, 복제와 선택자 재검사');
      addRun('j10-attribute-namespace-2026-12-29','attrspace',['attributes','aria','namespaces'],
        ' 및 속성의 이름공간과 철자, 제거와 주변 동작 재검사');
      const names='j10-attribute-names-2026-12-30';
      addRun(names,'attrnames',['attributes','attrspace','dataset','clone'],
        ' 및 HTML 속성 이름과 값 변환 순서, 사용자 데이터와 복제, 변경 전후 앱 비교');
      commands.push([cli+'dom/verify-attribute-names.mjs',proof(names)]);
    }
    if(id==='SC-CSSOM-001'){
      const families='c29-font-family-2026-12-30';
      addRun(families,'families',['inline','indices','keywords'],
        ' 및 글꼴 목록의 상속과 복원, 긴 이름, 인라인 선언과 열거·키워드 재검사');
      commands.push([cli+'dom/verify-families.mjs',proof(families)]);
      const sheets='c29-stylesheet-list-2026-12-30';
      addRun(sheets,'sheets',['inline','indices','clone'],
        ' 및 문서의 시트 순서와 소유 관계, 규칙 교체, 인라인 선언과 번호 및 복제 재검사');
      commands.push(['tools/css-reference/cssom-sheets/verify.mjs',proof(sheets)]);
      const edit='c29-rule-edit-2026-12-30';
      addRun(edit,'ruleedit',['sheets','inline','indices','clone'],
        ' 및 규칙의 삽입·삭제 뒤 계산 너비와 원문, 비활성화와 과거 시트의 독립성');
      commands.push(['tools/css-reference/cssom-sheets/verify-edit.mjs',proof(edit)]);
      const declaration='c29-rule-declaration-2026-12-30';
      addRun(declaration,'rulestyle',['ruleedit','sheets','inline','indices'],
        ' 및 스타일 규칙의 선언·선택자와 우선순위, 중첩 보존 및 삭제 후 변경');
      commands.push(['tools/css-reference/cssom-sheets/verify-declaration.mjs',proof(declaration)]);
      const nested='c29-nested-rules-2026-12-30';
      addRun(nested,'nestedrules',['rulestyle','ruleedit','sheets','inline','indices'],
        ' 및 중첩 규칙의 연결과 분리, 그룹 편집, 두 단계 자식의 너비 변경과 복원');
      commands.push(['tools/css-reference/cssom-sheets/verify-nested.mjs',proof(nested)]);
      const constructed='c29-constructed-sheets-2026-12-31';
      addRun(constructed,'constructed',['nestedrules','rulestyle','ruleedit','sheets','inline','indices'],
        ' 및 생성 시트의 동기·비동기 교체, 문서 적용 순서와 중복, 매체 조건 변경과 해제');
      commands.push(['tools/css-reference/cssom-sheets/verify-constructed.mjs',proof(constructed)]);
      const elementMedia='c29-element-media-2026-12-31';
      addRun(elementMedia,'elementmedia',['constructed','nestedrules','rulestyle','ruleedit','sheets','inline','clone'],
        ' 및 요소 시트의 매체 목록과 속성, 인쇄·화면과 너비 조건, 복제·분리와 재연결');
      commands.push(['tools/css-reference/cssom-sheets/verify-element-media.mjs',proof(elementMedia)]);
      const groupFields='c29-group-fields-2026-12-31';
      addRun(groupFields,'groupfields',['elementmedia','constructed','nestedrules','rulestyle','inline'],
        ' 및 컨테이너의 이름과 조건 목록, 범위 경계, 기준 선언의 보존, 너비와 분리 뒤 참조');
      commands.push(['tools/css-reference/cssom-sheets/verify-group-fields.mjs',proof(groupFields)]);
    }
    if(id==='SC-EVENT-001'){
      const click=proof('j12-script-click-2026-12-31');
      paths.push(click);
      scope+=' 및 HTML 클릭의 비활성 상태, 신뢰 여부와 재진입';
      commands.push([cli+'element-types/verify.mjs','click',click]);
      const handlers=proof('j12-event-handlers-2026-12-31');
      paths.push(handlers);
      scope+=' 및 이벤트 처리기 대입·교체·취소와 참조 회수';
      commands.push([cli+'element-types/verify.mjs','handlers',handlers]);
    }
    if(id==='SC-QUERY-001'){
      addRun('j10-namespace-2026-12-29','namespaces',['clone','children','descendants'],
        ' 및 이름공간 검색과 복제·자식·자손 재검사');
    }
    return {id,results:{web:'pass',android:'pass',ios:'pass'},scope,paths,commands};
  }),
];

// 경로와 크기를 JSON 배열로 경계 짓는다. 설명 문서의 편집은 원본 변경으로 세지 않는다.
export function fingerprint(folder){
  const hash=createHash('sha256');
  let files=0;
  function visit(prefix){
    const path=join(folder,prefix);
    const stat=lstatSync(path);
    if(stat.isDirectory()){
      for(const name of readdirSync(path).sort())visit(prefix?prefix+'/'+name:name);
    }else if(!stat.isFile()){
      throw new Error('기록 폴더의 일반 파일만 읽을 수 있습니다.');
    }else if(!prefix.endsWith('.md')){
      const bytes=readFileSync(path);
      hash.update(JSON.stringify([prefix,bytes.length]));
      hash.update(bytes);
      files++;
    }
  }
  visit('');
  if(!files)throw new Error('보관 기록이 없습니다.');
  return {files,sha256:hash.digest('hex')};
}
