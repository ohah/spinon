void (async () => {
  const rows = [], add = (...v) => rows.push(v);
  const err = f => {try { f(); } catch(e) {return e.name;} return 'none';};
  const rejected = async p => {try {await p;} catch(e){return e.name;}return 'none';};
  async function collect(stream) {
    const reader=stream.getReader();
    const data=[];
    try {
      while (true) {
        const chunk=await reader.read();
        if (chunk.done) break;
        if (!(chunk.value instanceof Uint8Array)) throw Error('bytes');
        for (const value of chunk.value) data.push(value);
      }
      await reader.closed;
      return data;
    } finally { reader.releaseLock(); }
  }
  const blob=new Blob(['한글',new Uint8Array([0,255])]);
  add('blob',blob.stream() instanceof ReadableStream,blob.stream()!==blob.stream(),
      await collect(blob.stream()),await collect(new Blob().stream()));
  const r=new Response('abc'), stream=r.body;
  add('initial',r.body===stream,stream.locked,r.bodyUsed,new Response().body===null);
  const reader=stream.getReader();
  add('lock',reader instanceof ReadableStreamDefaultReader,stream.locked,r.bodyUsed,
      err(()=>stream.getReader()),err(()=>r.clone()),await rejected(r.text()),
      await rejected(stream.cancel('blocked')),r.bodyUsed);
  reader.releaseLock();
  const clone=r.clone();
  add('unlock',stream.locked,r.bodyUsed,await rejected(reader.read()),await rejected(reader.closed),
      clone.body!==r.body);
  const next=r.body.getReader();
  const pending=next.read();
  add('disturbed',r.bodyUsed,r.body.locked,err(()=>r.clone()));
  const chunk=await pending;
  add('read',chunk.done,[...chunk.value],(await next.read()).done);
  await next.closed;
  next.releaseLock();
  add('release',r.bodyUsed,r.body.locked,await rejected(r.text()),await clone.text(),clone.body.locked);
  const cancelled=new Request('https://example.org/',{method:'POST',body:'cancelled'});
  await cancelled.body.cancel('stop');
  add('cancel',cancelled.bodyUsed,cancelled.body.locked,await rejected(cancelled.bytes()),
      (await cancelled.body.getReader().read()).done);
  const viaText=new Response('ok');
  const saved=viaText.body;
  add('consume',await viaText.text(),saved===viaText.body,saved.locked,err(()=>saved.getReader()));
  const reason={name:'stop'};
  let ctl, why, calls=0;
  const source=new ReadableStream({start(c){ctl=c;},cancel(x){why=x;++calls;}},{highWaterMark:0});
  const lease=source.getReader();
  const first=lease.read();lease.releaseLock();
  add('pending',await rejected(first),await rejected(lease.closed),source.locked);
  const active=new ReadableStreamDefaultReader(source);
  const read=active.read();ctl.enqueue(7);
  const read2=active.read();await active.cancel(reason);await active.cancel('duplicate');
  add('handoff',(await read).value,(await read2).done,why===reason,calls,source.locked,
      err(()=>ctl.enqueue(8)),err(()=>ctl.close()));
  const fault=new Error('source');
  const bad=new ReadableStream({pull(){throw fault;}});
  const b=bad.getReader();
  add('error',await b.read().catch(e=>e===fault),await b.closed.catch(e=>e===fault),
      await b.cancel().catch(e=>e===fault));
  let count=0,busy=false,overlap=false;
  const ordered = new ReadableStream({async pull(c) {
    if (busy) overlap=true;
    busy=true; await Promise.resolve();
    c.enqueue(++count);
    if (count===3) c.close();
    busy=false;
  }},{highWaterMark:0});
  await Promise.resolve();
  const before=count;
  const current=ordered.getReader();
  const results=await Promise.all([current.read(),current.read(),current.read(),current.read()]);
  add('backpressure',before,count,overlap,results.map(x=>[x.done,x.value]));
  const queued=new ReadableStream({start(c){c.enqueue('a');c.enqueue('b');c.close();}});
  const q=queued.getReader();
  add('queue',(await q.read()).value,(await q.read()).value,(await q.read()).done);
  add('invalid',err(()=>new ReadableStreamDefaultReader({})),err(()=>new ReadableStreamDefaultController()),
      err(()=>new ReadableStream({},{highWaterMark:-1})),err(()=>new ReadableStream({pull:1})));
  const pattern = Uint8Array.from({length:262161},(_,i)=>(i*17+3)%251);
  const large = new Blob([pattern]);
  let offset=0, match=true;
  for await (const bytes of large.stream()) {
    for (const value of bytes) if (pattern[offset++]!==value) match=false;
    bytes.fill(0);
  }
  add('large',offset,match,(await large.bytes()).every((v,i)=>pattern[i]===v));
  let stopped=0;
  const limited = new ReadableStream({start(c){c.enqueue('one');c.enqueue('two');},cancel(){++stopped;}});
  const it = limited.values({preventCancel:true});
  const locked=limited.locked;
  const one=await it.next();
  const done=await it.return('stop');
  add('iterator',locked,one.value,done.done,done.value,limited.locked,stopped);
  for await (const value of limited) {add('value',value);break;}
  add('break',limited.locked,stopped);
  const rejectedStart = new ReadableStream({start(){return Promise.reject(reason);}});
  const rejectedReader=rejectedStart.getReader();
  add('start',await rejectedReader.read().catch(e=>e===reason),await rejectedReader.closed.catch(e=>e===reason));
  globalThis.streamsCheck=JSON.stringify(rows);
})().catch(e=>{globalThis.streamsCheck=JSON.stringify([['unexpected',e.name,e.message]]);});
