export function ranges(){
  const result=[];
  for(const active of [false,true]){
    const el=document.createElement('input');
    if(active){document.body.appendChild(el);el.focus();}
    const sample=op=>result.push([active,op,el.selectionStart,el.selectionEnd,el.selectionDirection]);
    sample('empty');
    el.setAttribute('value','a💙bc');
    sample('attr');
    el.setSelectionRange(1,3,'backward');
    sample('reverse');
    el.setAttribute('value','a💙bc');
    sample('same');
    el.selectionStart=4;
    sample('start');
    el.selectionEnd=1;
    sample('end');
    el.selectionDirection='invalid';
    sample('direction');
    el.setSelectionRange(1,5);
    sample('range');
    el.selectionStart=null;
    sample('null');
    el.selectionDirection='forward';
    sample('forward');
    el.setAttribute('value','zz');
    sample('changed');
    el.setAttribute('type','checkbox');
    sample('other');
    el.remove();
  }
  return result;
}
