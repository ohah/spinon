// 프레임워크 갱신으로 측정 중인 장면이 바뀌지 않도록 한 묶음의 관찰을 마친 뒤 표시한다.
export function trace(show,commit){
  const field=document.querySelector('input');
  const at=()=>String(field.selectionStart)+field.selectionEnd+field.selectionDirection[0];
  const guards=new AbortController(),options={signal:guards.signal};
  let select=0,change=0,edits=0,timer;
  for(const type of ['select','selectionchange']){
    field.addEventListener(type,e=>{
      if(e.target!==field||!e.isTrusted)return;
      if(type==='select')select++;
      else change++;
    },options);
  }
  const steps=[[1,3,'forward'],[1,3,'forward'],[1,3,'backward'],[1,3,'backward'],
    [1,3,'none'],[2,2,'backward'],[1,3,'backward']];
  function run(){
    const requested=[],observed=[],events=[];
    let index=0;
    function next(){
      if(guards.signal.aborted)return;
      if(index){
        observed.push(at());
        events.push(String(select)+change);
      }
      if(index===steps.length){
        show({requested:requested.join(' '),observed:observed.join(' '),
          events:events.join(' '),state:String(edits)+' '+field.value});
        return;
      }
      select=change=0;
      field.setSelectionRange(...steps[index++]);
      requested.push(at());
      timer=setTimeout(next,300);
    }
    timer=setTimeout(next,350);
  }
  run();
  return {
    change(event){
      const value=event.target.value;
      edits++;
      commit(edits===1?'a💙bc':value);
      clearTimeout(timer);
      if(edits===1)run();
      else timer=setTimeout(()=>show({requested:'-',observed:at(),events:'-',
        state:String(edits)+' '+field.value}),300);
    },
    close(){guards.abort();clearTimeout(timer);},
  };
}
