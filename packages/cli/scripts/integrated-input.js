import {getPlatformState,subscribePlatformState} from '@spinon/platform';

// 세 프레임워크가 같은 작업과 오류 처리를 실행한다.
function syncNote(origin,publish) {
  const storage=globalThis.spinonStorage;
  let stage='initial',n=0,hidden=false;
  const check=value=>{if(!value) throw Error('불일치'); ++n;};
  const fail=error=>{stage='failed';publish('실패 '+(n+1)+' '+error.name);};
  const delay=ms=>new Promise(done=>setTimeout(done,ms));
  const wire=new Uint8Array([0,1,73,127,255]);
  async function save(){
    const order=[0];
    const start=performance.now();
    const timer=setTimeout(()=>order.push(9),0);
    clearTimeout(timer);
    Promise.resolve().then(()=>order.push(1));
    queueMicrotask(()=>order.push(2));
    await delay(1);
    order.push(3);
    check(order.join(',')==='0,1,2,3');
    check(performance.now()>=start);
    const time=await new Promise(done=>requestAnimationFrame(done));
    check(Number.isFinite(time)&&time>=0);
    const url=new URL('/note',origin);
    url.searchParams.set('q','서울 73');
    check(url.searchParams.get('q')==='서울 73');
    const codec=new TextDecoder();
    check(codec.decode(new TextEncoder().encode('기록🍀'))==='기록🍀');
    const data=new FormData();
    data.set('photo',new File([wire],'작은 파일.bin',{type:'application/octet-stream'}));
    const copy=(await new Response(data).formData()).get('photo');
    check(copy.name==='작은 파일.bin'&&copy.size===5);
    check([...new Uint8Array(await copy.arrayBuffer())].join()===wire.join());
    const abort=new AbortController();
    const pending=fetch(origin+'/hold',{signal:abort.signal}).then(()=>'',e=>e.name);
    let seen=false;
    for(let i=0;i<10&&!seen;i++){
      seen=(await fetch(origin+'/seen')).status===204;
      if(!seen) await delay(50);
    }
    check(seen);
    abort.abort();
    check(await pending==='AbortError');
    const error=await fetch(origin+'/retry');
    check(!error.ok&&error.status===503&&await error.text()==='재시도');
    const request=new Request(url.href,{method:'POST',body:wire});
    const result=await fetch(request);
    check(result.ok&&result.status===201);
    check(result.headers.get('x-record')==='73');
    const reply=new Uint8Array(await result.arrayBuffer());
    check(reply.join()===wire.join()&&result.bodyUsed);
    let reason;
    try{await result.text();}catch(e){reason=e.name;}
    check(reason==='TypeError');
    reason=undefined;
    try{await storage.set('alpha','n',73);}catch(e){reason=e.name;}
    check(reason==='TypeError');
    check(await storage.get('alpha','n')===null);
    await storage.set('beta','n','별도');
    await storage.set('alpha','n','서울 '+reply[2]);
    check(await storage.get('alpha','n')==='서울 73');
    stage='saved';
    publish('저장 완료 '+n);
  }
  async function restore(){
    check(hidden&&getPlatformState().active);
    check(await storage.get('alpha','n')==='서울 73');
    check(await storage.get('beta','n')==='별도');
    stage='resumed';
    publish('복원 완료 '+n);
  }
  async function clear(){
    await storage.clear('alpha');
    check(await storage.get('alpha','n')===null);
    check(await storage.get('beta','n')==='별도');
    await storage.remove('beta','n');
    check(await storage.get('beta','n')===null);
    stage='done';
    publish('삭제 완료 '+n);
  }
  return {
    mount(){
      return subscribePlatformState(({active})=>{
        if (stage!=='saved') return;
        if (!active) hidden=true;
        else if (hidden) {
          stage='busy';
          restore().catch(fail);
        }
      });
    },
    click(){
      const run=stage==='initial'?save:stage==='resumed'?clear:null;
      if (run) {
        stage='busy';
        publish('처리 중');
        run().catch(fail);
      }
    }
  };
}
