// Chrome에서 버튼 경로와 실제 키 입력 경로를 따로 수집한다.
import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,mkdirSync} from 'node:fs';
import {join} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {browser} from '../record-host.mjs';
import {digest} from '../../src/graph-files.mjs';

function inputSelectionCases() {
  const values = ['abcd','a💙c','한글',''];
  const results=[];
  for (const value of values) {
    for (const context of ['detached','blurred','focused','readOnly','disabled']) {
      const el=document.createElement('input');
      el.type='text';
      el.value=value;
      if (context!=='detached') document.body.appendChild(el);
      if (context==='readOnly') el.readOnly=true;
      if (context==='disabled') el.disabled=true;
      if (context==='focused') el.focus();
      const events=[];
      for (const key of ['input','change','select','selectionchange']) {
        el.addEventListener(key,()=>events.push(key));
      }
      for (const args of [[1,3],[3,1],[1,1],[2,4],[0,20],[2,3,'backward'],[0,1,'foo'],[-1,1],[1,-1],[1.6,3.7],[null,null],[1],[]]) {
        el.setSelectionRange(0,0);
        let error=null;
        try {el.setSelectionRange(...args);} catch(e){error=e.name;}
        results.push({value,context,args,error,selected:[el.selectionStart,el.selectionEnd,el.selectionDirection],
            focused:document.activeElement===el,events:events.slice()});
      }
      if(context!=='detached')document.body.removeChild(el);
    }
  }
  return results;
}
const [dir,phase,output]=process.argv.slice(2);
assert.ok(phase==='focused'||phase==='buttons');
const load=f=>readFileSync(join(dir,f));
const report=JSON.parse(load('report.json'));
assert.equal(report.platform,'web');
for(const file of report.files)assert.equal(digest(load(file.name)),file.sha256);
mkdirSync(output);
const save=(file,data)=>writeFileSync(join(output,file+'.json'),JSON.stringify(data,null,2)+'\n',{flag:'wx'});
const host=await browser(load);
try{
  const device=await host.start();
  save('build',{device,phase,platform:'web',report});
  const focused=phase==='focused';
  const steps=focused?['ready','0','7','2','9']:['ready',0,3,'한',1,'2',2,'끝'];
  for(const [i,step] of steps.entries()){
    if(typeof step==='number'){
      const [x,y]=host.evaluate('(()=>{const r=document.querySelectorAll("button")['+step+'].getBoundingClientRect();return [r.x+r.width/2,r.y+r.height/2]})()');
      host.tap(String(Math.round(x)),String(Math.round(y)));
    }else if(i){
      if(!focused||i===1)host.evaluate('document.getElementById("code").focus(),true');
      host.insert(step);
    }
    await sleep(focused&&i===1?610:180);
    const field=host.evaluate('(()=>{const f=document.getElementById("code");return [f.value,f.selectionStart,f.selectionEnd,f.selectionDirection,document.activeElement===f,...Array.from(document.querySelectorAll("p"),e=>e.textContent)]})()');
    const file=join(output,i+'.png');
    host.capture(file);
    save(String(i),{step,field,png:digest(readFileSync(file)),snapshot:digest(readFileSync(file+'.txt'))});
    console.log(i,field.slice(0,3));
  }
  if(!focused)save('ranges',host.evaluate('('+inputSelectionCases.toString()+')()'));
}finally{await host.close();}
