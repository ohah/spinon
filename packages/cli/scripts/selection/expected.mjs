// Chrome 159의 React DOM 입력과 같은 순서다. 확정 전 조합 상태는 모바일에서만 검사한다.
// 각 행은 단계, 앱이 받은 원문, 제어 값, 편집 횟수, 선택 시작과 끝, 제출 순번이다.
export const reference=[
  ['range','abcd','abcd',0,1,3,1],
  ['tick','abcd','abcd',0,1,3,2],
  ['expand','axd','aXXd',1,4,4,3],
  ['next','aXXdq','aXXdq',2,5,5,4],
  ['shorten','a!Xdq','줄',3,1,1,5],
  ['seed','abc','abc',4,3,3,6],
  ['upper','awbc','aWbc',5,4,4,7],
  ['echo','afc','afc',6,2,2,8],
  ['emoji','ayc','a💙c',7,4,4,9],
  ['mark','a한c','a한글c',8,4,4,10],
  ['finish','a한c','a한글c',8,4,4,10],
  ['tail','a한글c끝','a한글c끝',9,5,5,11],
  ['empty','Z','',10,0,0,12],
  ['last','ok','ok',11,2,2,13],
];

// 변경 전의 커서 오류가 뒤따르는 앱 입력에도 영향을 준다.
const drift={
  expand:['axd','aXXd',2],
  next:['aXqXd','aXqXd',3],
  shorten:['a!qXd','줄',1],
  upper:['awbc','aWbc',2],
  emoji:['ayc','a💙c',2],
  finish:['a한c','a한글c',2],
  tail:['a한끝글c','a한끝글c',3],
};
export function expected(row,platform,before=false,focused=false){
  const [step,raw,app,count,start,end,revision]=row;
  // 이전 UIKit은 편집기가 포커스를 받은 동안에는 이미 끝에 두었다.
  const prior=before&&!(platform==='ios'&&focused)&&Object.hasOwn(drift,step)?drift[step]:null;
  const [input,response]=prior||[raw,app];
  const state=['State',count,input,response||'-',step==='range'?0:1].join(' ');
  if(platform==='web')return {state,field:{anchor:start,caret:end,value:app,state,focus:true}};
  const android=platform==='android',marked=step==='mark';
  const focus=step==='range'?!android||focused:focused&&step!=='tick';
  const anchor=marked?2:prior?prior[2]:start;
  const caret=marked?2:prior?prior[2]:end;
  return {state,field:{step,original:true,app:response,value:marked?input:response,
    start:marked?1:-1,end:marked?2:-1,anchor,caret,focus,type:android?1:0,action:0,revision,ready:true}};
}
