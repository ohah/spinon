import {execFileSync} from 'node:child_process';
import {randomUUID} from 'node:crypto';
import {writeFileSync} from 'node:fs';
for (const scale of [1,2.625,3]) {
  const session='roots-'+randomUUID();
  const run=(...a)=>execFileSync('agent-browser',['--session',session,...a],{encoding:'utf8',timeout:45000,stdio:'pipe'});
  try {
    run('--args','--force-device-scale-factor='+scale,'open','about:blank');
    const html='<!doctype html><style>body{margin:0}#outer{width:60px;overflow:hidden}#root{margin-left:-44px;width:128px;height:80px;border:4px solid;padding:8px} #inner{width:96px;height:64px;margin-left:-16px} #child{width:120px;height:80px;margin-left:-12px} #other{width:60px;height:44px} #hidden{display:none}</style><div id="outer"><div id="root"><div id="inner"><div id="child"></div><div id="hidden"></div></div></div><div id="other"></div></div>';
    run('eval','document.open();document.write('+JSON.stringify(html)+');document.close()');
    const capture=async()=>{
      const rows=[];
      const [outer,root,inner,child,hidden,other]=['outer','root','inner','child','hidden','other'].map(x=>document.getElementById(x));
      const loose=document.createElement('div');
      const rect=r=>r&&[r.x,r.y,r.width,r.height];
      const input=node=>{
        const style=getComputedStyle(node);
        return {
          rect:rect(node.getBoundingClientRect()),
          "overflow-x":style.overflowX,"overflow-y":style.overflowY,
          "border-width":["Top","Right","Bottom","Left"].map(k=>parseFloat(style["border"+k+"Width"])),
        };
      };
      const read=(anchor,margin,nodes)=>new Promise(resolve=>{
        const o=new IntersectionObserver(entries=>{
          o.disconnect();
          resolve(entries.map(e=>[e.target.id,rect(e.rootBounds),rect(e.boundingClientRect),rect(e.intersectionRect),e.isIntersecting,e.intersectionRatio]));
        },{root:anchor,rootMargin:margin});
        for(const node of nodes)o.observe(node);
      });
      for(const mode of ['visible','hidden','clip','auto']){
        root.style.overflow=mode;
        for(const mid of ['visible','hidden']){
          inner.style.overflow=mid;
          await Promise.all(['0px','8px','-4px','25%','10%','-100px'].map(async margin=>{
            rows.push([mode,mid,margin,[root,inner,child].map(input),await read(root,margin,[child,inner])]);
          }));
        }
      }
      const special=[];
      root.style.overflow='hidden';
      for (const anchor of [root,document,null,loose]){
        special.push(await read(anchor,'4px',[root,child,hidden,other,outer,loose]));
      }
      root.style.display='none';
      special.push(await read(root,'4px',[root,child,hidden,other,loose]));
      return {version:navigator.userAgent,scale:devicePixelRatio,rows,special};
    };
    const result=JSON.parse(run('eval','('+capture+')()'));
    writeFileSync(process.argv[2]+'/chrome-'+scale+'.json',JSON.stringify(result,null,2)+'\n',{flag:'wx'});
    console.log(scale,result.scale,result.rows.length,result.special.length);
  }finally{run('close');}
}
