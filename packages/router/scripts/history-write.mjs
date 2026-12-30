import assert from 'node:assert/strict';
import {once} from 'node:events';
import {readFileSync,writeFileSync} from 'node:fs';
import {createServer} from 'node:http';
import {setTimeout as sleep} from 'node:timers/promises';
import {findChromiumExecutable,runChromiumPage,sha256File} from '../../../tools/css-reference/chromium-session.mjs';

// 실제 History에 저장된 결과를 라우터와 독립적으로 읽는다.
async function exercise() {
  const {createBrowserRouter}=await import('/index.mjs');
  const href=()=>location.pathname+location.search+location.hash;
  const stored=()=>history.state?.__spinon_visit_v1;
  const routes=['/','/feed'];
  const attempt=action=>{
    try { action(); return 'ok'; } catch (error) { return error.code ?? error.name; }
  };
  function cancel(action) {
    let prevented=false;
    const stop=e=>{e.preventDefault(); prevented=e.defaultPrevented;};
    navigation.addEventListener('navigate',stop,{once:true});
    try { return {result:attempt(action),prevented}; }
    finally { navigation.removeEventListener('navigate',stop); }
  }
  const target='/feed?a=1&a=2#list';
  const raw=cancel(()=>history.pushState({raw:true},'',target));
  const control={...raw,href:href(),empty:history.state===null};
  let router;
  const start=cancel(()=>{router=createBrowserRouter({routes});});
  const initial={...start,created:!!router,empty:history.state===null};
  router?.close();
  router=createBrowserRouter({routes});
  const visits=[];
  router.subscribe(next=>visits.push(next));
  const rows=[];
  for(const method of ['push','replace']){
    for(const same of [false,true]){
      const before=router.current(),count=visits.length;
      const to=same?before.href:before.href===target?'/':target;
      const stop=cancel(()=>router[method](to));
      const canceled={...stop,unchanged:router.current()===before && href()===before.href &&
        stored()?.key===before.key,notifications:visits.length-count};
      // 실패한 이전 구현도 다음 사례에서는 브라우저의 실제 기록에서 다시 시작한다.
      if(!canceled.unchanged){
        router.close();
        router=createBrowserRouter({routes});
        router.subscribe(next=>visits.push(next));
      }
      const previous=router.current(),index=visits.length;
      let next;
      const result=attempt(()=>{next=router[method](to);});
      const saved=!!next && next.href===to && href()===to && next.key!==previous.key &&
        stored()?.key===next.key && next===router.current() && visits[index]===next;
      rows.push({method,same,canceled,retry:{result,saved,notifications:visits.length-index}});
    }
  }
  // 새 항목 전후의 URL이 같아도 앞뒤 이동은 서로 다른 키로 돌아와야 한다.
  const first=router.replace(target);
  const second=router.push(target);
  async function travel(move,expected) {
    const index=visits.length;
    const event=new Promise((resolve,reject)=>{
      const timer=setTimeout(()=>reject(Error('popstate 대기 시간 초과')),3000);
      addEventListener('popstate',e=>{clearTimeout(timer);resolve(e);},{once:true});
    });
    move();
    const {isTrusted}=await event;
    return {isTrusted,notifications:visits.length-index,restored:router.current()===visits[index] &&
      router.current().key===expected.key && stored()?.key===expected.key && href()===expected.href};
  }
  const back=await travel(()=>router.back(),first);
  const forward=await travel(()=>history.forward(),second);
  let nested;
  navigation.addEventListener('navigate',()=>{
    nested=attempt(()=>router.replace('/feed'));
  },{once:true});
  const index=visits.length;
  const outer=attempt(()=>router.push('/'));
  const reentrant={outer,nested,notifications:visits.length-index,consistent:href()===router.current().href &&
    stored()?.key===router.current().key};
  router.close();
  return {control,initial,rows,back,forward,reentrant};
}

async function inspect(page,url) {
  const evaluate=async expression=>{
    const {result,exceptionDetails}=await page.send('Runtime.evaluate',{expression,awaitPromise:true,returnByValue:true});
    assert.equal(exceptionDetails,undefined,exceptionDetails?.exception?.description);
    return result.value;
  };
  await page.send('Page.enable');
  const {errorText}=await page.send('Page.navigate',{url});
  assert.equal(errorText,undefined);
  for(let i=0;i<150;i++){
    if(await evaluate("document.title==='spinon-history'"))return evaluate('('+exercise.toString()+')()');
    await sleep(30);
  }
  throw Error('방문 기록 대조 페이지가 열리지 않았습니다.');
}

async function capture() {
  const chromiumPath=await findChromiumExecutable();
  const browserHash=await sha256File(chromiumPath);
  const files=new Map(['index','receiver','tanstack','vue-router'].map(name=>[
    '/'+name+'.mjs',readFileSync(new URL('../src/'+name+'.mjs',import.meta.url))
  ]));
  const server=createServer((req,res)=>{
    if(req.url==='/')res.writeHead(200,{'Content-Type':'text/html'}).end('<!doctype html><title>spinon-history</title>');
    else if(files.has(req.url))res.writeHead(200,{'Content-Type':'text/javascript'}).end(files.get(req.url));
    else res.writeHead(404).end();
  });
  server.listen(0,'127.0.0.1');
  try {
    await once(server,'listening');
    const url='http://127.0.0.1:'+server.address().port+'/';
    const {captureResult}=await runChromiumPage({chromiumPath,onPage:async({page,browserVersion})=>{
      try {
        return {product:browserVersion.product,browserHash,...await inspect(page,url)};
      } finally {
        await page.send('Browser.close');
        await sleep(350);
      }
    }});
    return captureResult;
  } finally {
    server.close();
    server.closeAllConnections();
  }
}

const [out]=process.argv.slice(2);
assert.ok(out);
const report=await capture();
assert.deepEqual(report.control,{result:'ok',prevented:true,href:'/',empty:true});
writeFileSync(out,JSON.stringify(report,null,2)+'\n',{flag:'wx'});
assert.deepEqual(report.initial,{result:'BROWSER',prevented:true,created:false,empty:true});
assert.deepEqual(report.rows,['push','replace'].flatMap(method=>[false,true].map(same=>({
  method,same,canceled:{result:'BROWSER',prevented:true,unchanged:true,notifications:0},
  retry:{result:'ok',saved:true,notifications:1},
}))));
for(const row of [report.back,report.forward]){
  assert.deepEqual(row,{isTrusted:true,notifications:1,restored:true});
}
assert.deepEqual(report.reentrant,{outer:'ok',nested:'BUSY',notifications:1,consistent:true});
console.log(report.product,'시작과 이동 취소, 재시도 및 중첩 호출 일치');
