// 사건마다 새로 불러온 문서에서 수행한다. touchEnd는 남은 모든 접촉을 놓는다.
export const scenarios={
  tap:['start','end','extraEnd'],
  pan:['start','pan','cancel'],
  cancel:['start','cancel','extraMove','extraEnd'],
  multi:['start','second','end'],
  switch:['start','hideEnd'],
  detached:['copyStart','end'],
};

const point={id:1,x:201,y:150};
const second={...point,id:2,x:231};
export function input(action){
  const start=touchPoints=>({type:'touchStart',touchPoints});
  switch(action){
    case 'start':case 'copyStart':return start([point]);
    case 'second':return start([point,second]);
    case 'pan':case 'extraMove':return {type:'touchMove',touchPoints:[{...point,y:40}]};
    case 'cancel':return {type:'touchCancel',touchPoints:[]};
    case 'hideEnd':case 'end':case 'extraEnd':return {type:'touchEnd',touchPoints:[]};
    default:throw new Error('알 수 없는 입력');
  }
}
