import {execFileSync} from "node:child_process";
import {randomUUID} from "node:crypto";
import {writeFileSync} from "node:fs";
const outDir=process.argv[2];
if(!outDir)throw Error("새 결과를 쓸 빈 폴더를 지정하세요");
for (const scale of [1,2.625,3]) {
 const id="viewport-"+randomUUID();
 const agent=(...args)=>execFileSync("agent-browser",["--session",id,...args],{encoding:'utf8',timeout:45000,stdio:'pipe'});
 try{
  agent("--args","--force-device-scale-factor="+scale,"open","about:blank");
  agent('eval','document.open();document.write("<!doctype html><style>body{margin:0}#rect{width:80px;height:64px;position:absolute;left:-16px;top:0}</style><div id=rect></div>");document.close();');
  const run=async()=>{
   const inputs=['','  ','0','-0%','5PX','1.5px','-1.5px 2.2px','+5px 5% -3px','10% 5% 4% 3%','100px','-100%','-1000px','10px 20px 30px 40px 50px','0em','2px 3','calc(1px + 2px)','1e2px','5%2px','1px/**/2px','1px 2px 3px 4px','20.1234567%','0px 1px ;','0px,','1px+3px','1e20px','1e-2%','-.4px','.2%','+0px','1.px','0px 0px 0px -64px'];
   return [navigator.userAgent,devicePixelRatio,innerWidth,innerHeight,await Promise.all(inputs.map(rootMargin=>new Promise(resolve=>{
    try{
     const io=new IntersectionObserver(([e])=>{
      io.disconnect();
      const rect=r=>[r.x,r.y,r.width,r.height];
      resolve([rootMargin,io.rootMargin,rect(e.rootBounds),e.isIntersecting,e.intersectionRatio,rect(e.intersectionRect)]);
     },{rootMargin});io.observe(document.querySelector('#rect'));
    }catch(e){resolve([rootMargin,e.name,e.code]);}
   })))];
  };
  const out=JSON.parse(agent('eval','('+run+')()'));
  writeFileSync(outDir+'/oracle-margin-'+scale+'.json',JSON.stringify(out,null,2)+'\n',{flag:'wx'});
  console.log(out.slice(1,4));if(scale===1) for(const row of out[4])console.log(JSON.stringify(row));
 }finally{agent('close');}
}
