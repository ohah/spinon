import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';
import {setTimeout as sleep} from 'node:timers/promises';

const shiftLeft=fileURLToPath(new URL('./shift_left.py',import.meta.url));

export async function observeForm({web,host,agent,events,inspect,save,capture,until,socket}) {
  const ios=!!host?.device;
  const {PATH,USER,HOME,TMPDIR}=process.env;
  const options={env:{PATH,USER,HOME,TMPDIR},timeout:15000,stdio:'pipe'};
  const apple=(...args)=>execFileSync(process.env.IDB||'idb',['--companion',socket,'ui',...args],options);
  function observe() {
    if(!web)return host.observe(/^(Studio|Done|Name|Clear)$/,{focus:true});
    return JSON.parse(agent('eval',`Array.from(document.querySelectorAll('#app p,#app input,#app button'),el=>{
      const {x,y,width,height}=el.getBoundingClientRect();
      return {role:el.localName,label:el.getAttribute('aria-label')||el.textContent,
        value:el.value,enabled:!el.disabled,frame:{x,y,width,height},
        focused:el===document.activeElement,selection:el.tagName==='INPUT'?[el.selectionStart,el.selectionEnd]:null};
    })`));
  }
  let rows,scene,keyboard;
  const tap=label=>{
    const item=rows.find(x=>x.label===label);
    assert.ok(item,label);
    const {x,y,width,height}=item.frame;
    const point=[x+width/2,y+height/2].map(v=>String(Math.round(v)));
    if(web) {
      agent('mouse','move',...point);
      agent('mouse','down','left');
      agent('mouse','up','left');
    }else host.tap(...point);
  };
  const type=value=>{
    if(web)agent('keyboard','type',value);
    else if(ios)apple('text',value);
    else host.android('input','text',value);
  };
  const key=(name,hid,code)=>{
    if(web)agent('press',name);
    else if(ios)apple('key',String(hid));
    else host.android('input','keyevent',String(code));
  };
  const shift=()=>{
    if(web)agent('press','Shift+ArrowLeft');
    else if(ios)execFileSync(process.env.IDB_PYTHON||'python3',[shiftLeft,socket,host.device.udid],options);
    else host.android('input','keycombination','59','21');
  };
  const scroll=async end=>{
    if(web)agent('eval',end?'window.scrollTo(0,document.body.scrollHeight)':'window.scrollTo(0,0)');
    else host.swipe(end);
    await sleep(1100);
  };
  const actions=[
    ['start','Ready'],
    ['type','7356',async()=>{tap('Name');await sleep(650);type('7356');}],
    ['erase','736',async()=>{key('ArrowLeft',80,21);await sleep(280);key('Backspace',42,67);}],
    ['select','736',shift],
    ['replace','786',()=>type('8')],
    ['finish','786',async()=>{
      key('Enter',40,66);
      if(web||ios)return;
      await sleep(450);
      const visible=()=>host.android('dumpsys','input_method').includes('mInputShown=true');
      keyboard={afterEnter:visible()};
      if(keyboard.afterEnter)host.android('input','keyevent','4');
      await until('키보드 닫기',()=>!visible());
      keyboard.afterDismiss=visible();
    }],
    ['end','Done',()=>scroll(true)],
    ['set','Done',()=>tap('Done')],
    ['back','Done',()=>scroll(false)],
    ['clear','Ready',()=>tap('Clear')],
  ];
  for(const [i,[action,label,send]] of actions.entries()){
    const stage='stage-'+i;
    const last=scene;
    rows??=[];
    try {
      await send?.();
      await sleep(550);
      await until(stage,()=>{
        assert.ok(!events.some(e=>e.type.endsWith('-error')));
        rows=observe();
        scene=inspect();
        if(!scene||!rows.length)return false;
        if(['end','set'].includes(action)){
          if(!rows.some(r=>r.label==='Done'))return false;
          if(action==='set'&&scene.revision<=last.revision)return false;
          return web||scene.scroll[1]>0;
        }
        return rows.some(r=>r.label==='Name')&&rows.some(r=>r.label===label&&
          ['p','AXStaticText','android.widget.TextView'].includes(r.role));
      },7500);
    }finally{
      save(stage,{action,rows,keyboard:action==='finish'?keyboard:undefined,scene:scene&&{...scene,id:undefined,session:undefined}});
      capture(stage);
    }
    console.log(stage,action,scene.scroll,scene.revision,rows.find(x=>x.label==='Name')?.value);
  }
}
