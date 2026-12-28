// 앱과 별개로 보관하는 서버 수신 기록이다. 첫 두 바이트 전에는 확인 요청에 응답하지 않는다.
export function uploadServer() {
  const events=[], waiting=new Map(), received=new Map();
  function release(name) {
    const ack=waiting.get(name);
    const data=received.get(name);
    if (!ack || data?.bytes!=='4142') return;
    data.ack=true;
    waiting.delete(name);
    clearTimeout(ack.timer);
    ack.res.end('AB');
  }
  function accept(req,res) {
    const [,route,name]=req.url.split('/');
    if (route==='web-post') {
      events.push({method:req.method});
      res.writeHead(204,{'Access-Control-Allow-Origin':'*','Access-Control-Allow-Methods':'POST'}).end();
      return true;
    }
    if (route==='seen') {
      const timer=setTimeout(()=>res.writeHead(408).end(),3000);
      waiting.set(name,{res,timer});
      release(name);
      return true;
    }
    if (route!=='stream') return false;
    const data={name,method:req.method,encoding:req.headers['transfer-encoding'],
      credential:!!(req.headers.cookie||req.headers.authorization),bytes:'',ack:false,ended:false};
    events.push(data);
    received.set(name,data);
    if (name==='early') req.socket.once('close',()=>{data.connectionClosed=true;});
    req.on('data',chunk=>{
      data.bytes+=chunk.toString('hex');
      release(name);
      if (name==='early' && !res.writableEnded) res.end('먼저 응답');
    });
    req.on('end',()=>{
      data.ended=true;
      if (!res.writableEnded) res.end(Buffer.from(data.bytes,'hex'));
    });
    req.on('error',e=>{data.error=e.code;});
    req.on('close',()=>{data.closed=true;});
    return true;
  }
  return {accept,events};
}
