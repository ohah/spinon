const sources=['button','external','modules','presented','script','snapshot','style','text','viewport'];
const other=['frame','network','settings','timer'];
const report=['version','capacity','peak','depth','stopped','commands','selected'];
const signals=['accepted','replaced','discarded','rejected','pending'];
const fields=['accepted','failed','full','removed'];
const natural=n=>Number.isSafeInteger(n)&&n>=0;
const exact=(value,names)=>value!==null&&typeof value==='object'&&!Array.isArray(value)&&
  Object.keys(value).length===names.length&&names.every(name=>Object.hasOwn(value,name));

// 현재 앱의 대기열만 내보낸다. 출처별 남은 합과 같은 잠금에서 복사한 등급별 합을 대조한다.
export function decodeScheduler(tuple){
  if(!Array.isArray(tuple)||tuple.length!==2||typeof tuple[0]!=='boolean')return null;
  const [weighted,raw]=tuple;
  // 이전 기록과 신호를 아직 받지 않은 세션에는 이 필드가 없다.
  const measured=raw!=null&&Object.hasOwn(raw,'frameSignals');
  if(!exact(raw,measured?[...report,'frameSignals']:report))return null;
  const {version,capacity,peak,depth,stopped,commands,selected}=raw;
  if(version!=='0.1.0-draft'||capacity!==64||!natural(peak)||peak>capacity||typeof stopped!=='boolean'||
     !Array.isArray(depth)||depth.length!==3||!depth.every(n=>natural(n)&&n<=peak)||
     !exact(commands,sources)||!exact(selected,other)||!other.every(k=>natural(selected[k])))return null;
  const pending=depth[0]+depth[1]+depth[2];
  if(pending>peak)return null;
  let remaining=0,received=0;
  const minimum=[0,0];
  for(const source of sources){
    const entry=commands[source];
    if(!exact(entry,fields)||!fields.every(k=>natural(entry[k])))return null;
    const {accepted,failed,full,removed}=entry;
    const left=accepted-removed-failed;
    if(left<0||left>pending||(full>0&&peak!==capacity))return null;
    remaining+=left;
    received=Math.min(capacity,received+Math.min(capacity,accepted));
    if(['button','presented','text','viewport'].includes(source))minimum[0]+=left;
    if(['snapshot','style'].includes(source))minimum[1]+=left;
  }
  if(remaining!==pending||minimum.some((n,i)=>n>depth[i])||received<peak||(!peak&&received))return null;
  const policy=weighted?'weighted-8-4-1-fifo':'strict-priority-fifo';
  const result={version,policy,capacity,peak,depth,stopped,commands,selected};
  if(measured){
    const data=raw.frameSignals;
    if(!exact(data,signals)||!signals.every(k=>natural(data[k])))return null;
    const {accepted,replaced,discarded,pending}=data;
    // 접수한 신호가 하나라도 있으면 한 건 이상은 대기·폐기·선택 중 하나에 남는다.
    if(pending>1||(stopped&&pending)||(accepted>0&&replaced>=accepted)||
       accepted-replaced-discarded-pending!==selected.frame)return null;
    result.frameSignals=data;
  }
  return result;
}
