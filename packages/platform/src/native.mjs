function failure(code) {
  return Object.assign(new Error('네이티브 모듈 호출을 완료하지 못했습니다.'),{code});
}

// 호출 한 건의 타이머와 취소 수신자를 함께 정리한다.
// 백그라운드에서는 세션의 타이머가 정지하므로 복귀 후 결과를 받는다.
export async function invokeNative(id,methods,method,input,options={}) {
  const {signal}=options;
  if (!methods.includes(method)) throw failure('METHOD');
  if (typeof input!=='string' || !input.isWellFormed() || (signal!==undefined &&
      (typeof AbortSignal==='undefined' || !(signal instanceof AbortSignal)))) throw failure('INPUT');
  if (input.length>65536 || new TextEncoder().encode(input).length>65536) throw failure('LIMIT');
  if (signal?.aborted) throw failure('CANCELLED');
  const host=globalThis.spinonNative;
  if (typeof host!=='function') throw failure('UNAVAILABLE');
  const ticket=host(0,id,method,input);
  if (ticket===-1) throw failure('VERSION');
  if (ticket===0) throw failure('BUSY');
  if (!Number.isSafeInteger(ticket) || ticket<1) throw failure('NATIVE');
  return new Promise((resolve,reject)=>{
    let delay=2,timer,ended=false;
    function finish(error,value) {
      if (ended) return;
      ended=true;
      if (timer!==undefined) clearTimeout(timer);
      signal?.removeEventListener('abort',cancel);
      if (error) {
        host(2,ticket);
        reject(error);
      } else resolve(value);
    }
    function cancel() {finish(failure('CANCELLED'));}
    function read() {
      if (ended) return;
      try {
        const response=host(1,ticket);
        if (response==='') {
          timer=setTimeout(read,delay);
          delay=Math.min(delay*2,64);
        } else if (typeof response==='string' && response.startsWith('S')) {
          finish(null,response.slice(1));
        } else finish(failure(response==='L'?'LIMIT':'NATIVE'));
      } catch {finish(failure('NATIVE'));}
    }
    try {
      signal?.addEventListener('abort',cancel,{once:true});
      if (signal?.aborted) cancel();
      else timer=setTimeout(read,delay);
    } catch {finish(failure('BUSY'));}
  });
}
