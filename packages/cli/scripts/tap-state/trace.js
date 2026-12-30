// 레이아웃과 클릭을 따로 기록한다. 일시적인 너비를 관찰하는 동안 문서는 변경하지 않는다.
export function trace(show){
  const lamp=document.getElementById('lamp');
  const panel=lamp.parentNode;
  let clicks='',matches='',widths='',late='',timer,first;
  const observer=new ResizeObserver(entries=>{
    const width=Math.round(entries[0].contentRect.width);
    widths+=({64:'-',112:'A',160:'B',208:'C'})[width]||'?';
  });
  observer.observe(lamp);
  return {
    hit(key){
      const item=document.getElementById(key);
      const list=document.querySelectorAll('button:active');
      if(!first)first=list;
      clicks+=key;
      const hit=item.matches(':active')&&item.closest('.page:active')===panel&&
        list.length===1&&list[0]===item&&document.querySelector('button:active ~ .lamp')===lamp;
      matches+=hit?key:'-';
      clearTimeout(timer);
      timer=setTimeout(()=>{
        late+=document.querySelector(':active')?'!':'-';
        const saved=first.length===1&&first[0]===document.getElementById('A')?'A':'-';
        show([clicks,matches,late,saved,widths].join(' '));
      },430);
    },
    close(){observer.disconnect();clearTimeout(timer);},
  };
}
