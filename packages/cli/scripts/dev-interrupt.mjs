// 개발 검사 명령에만 보낸 신호도 브라우저와 개발 서버 정리를 거쳐 전달한다.
const signals=['SIGINT','SIGTERM','SIGHUP'];

export function watchInterrupt(web){
  const controller=new AbortController();
  const {signal}=controller;
  const interrupt=name=>controller.abort(name);
  if(web)for(const name of signals)process.on(name,interrupt);

  async function finish(errors,tasks,onInterrupt){
    // 동기 오류도 다른 정리 작업의 시작을 막지 않는다.
    const results=await Promise.allSettled(tasks.map(async task=>task()));
    if(signal.aborted&&onInterrupt){
      results.push(...await Promise.allSettled([Promise.resolve().then(onInterrupt)]));
    }
    if(web)for(const name of signals)process.off(name,interrupt);
    const failures=results.filter(r=>r.status==='rejected').map(r=>r.reason);
    if(signal.aborted){
      for(const error of failures)console.error(error);
      process.kill(process.pid,signal.reason);
      return;
    }
    const all=[...errors,...failures];
    if(all.length===1)throw all[0];
    if(all.length>1)throw new AggregateError(all,'개발 검사와 종료 중 오류가 발생했습니다.');
  }
  return {signal,finish};
}
