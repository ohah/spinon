import {execFileSync} from 'node:child_process';
import {randomUUID} from 'node:crypto';
import {writeFileSync} from 'node:fs';
for(const factor of [1,2.625,3]){
  const session='pixels-'+randomUUID();
  const run=(...args)=>execFileSync('agent-browser',['--session',session,...args],{encoding:'utf8',timeout:30000,stdio:'pipe'});
  try{
    run('--args','--force-device-scale-factor='+factor,'open','about:blank');
    run('eval','document.open();document.write("<!doctype html><style>body{margin:0}</style>");document.close()');
    const measure=async()=>{
      const cases=[];
      for(const width of [0,10,15,31,47.5,52.25])for(const left of [-20,-16,-12,-8,-4,-2,0,1,2,3,4,5,6,7,8,9,10,12,16]){
        const d=document.createElement('div');
        d.style.cssText='position:absolute;left:'+left+'px;top:'+left+'px;width:'+width+'px;height:'+width+'px;padding:1px 3px;border:8px solid black';
        document.body.appendChild(d);
        cases.push(d);
      }
      const rows=await new Promise(resolve=>{
        const observer=new ResizeObserver(entries=>{
          observer.disconnect();
          resolve(entries.map(e=>{
            const box=e.target.getBoundingClientRect(),d=e.devicePixelContentBoxSize[0];
            return [box.left,box.top,e.contentRect.width,e.contentRect.height,d.inlineSize,d.blockSize];
          }));
        });
        for (const d of cases)observer.observe(d,{box:'device-pixel-content-box'});
      });
      return {version:navigator.userAgent,scale:devicePixelRatio,rows};
    };
    const o=JSON.parse(run('eval','('+measure+')()'));
    writeFileSync(process.argv[2]+'/chrome-'+factor+'.json',JSON.stringify(o,null,2)+'\n',{flag:'wx'});
    const r=x=>Math.round(x*factor);
    const naive=o.rows.filter(([x,y,w,h,a,b])=>r(w)!==a||r(h)!==b);
    const edges=o.rows.filter(([x,y,w,h,a,b])=>r(x+w)-r(x)!==a||r(y+h)-r(y)!==b);
    console.log(o.scale,o.rows.length,naive.length,edges.length,edges.slice(0,2));
  }finally{run('close');}
}
