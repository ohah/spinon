void (async () => {
  const rows = [], add = (...v) => rows.push(v);
  const error = f => {try {f();} catch(e) {return e.name;} return 'none';};
  const reject = async f => {try {await f();} catch(e) {return e.name;} return 'none';};
  const base = 'https://EXAMPLE.org:443/a?b=2';
  const h = new Headers([['X-Z',' value\t'],['x-A','1'],['X-A','2'],['Set-Cookie','a=1'],['set-cookie','b=2']]);
  add('headers',[...h],h.get('x-A'),h.get('not-here'),h.has('X-Z'),h.getSetCookie());
  const copied = new Headers(h);
  h.set('x-a','\t 3 '); h.delete('X-Z'); h.append('a','a,b');
  const items = [], receiver={};
  h.forEach(function(v,k,self){items.push([k,v,this===receiver,h===self]);},receiver);
  add('changed',items,[...copied.keys()],[...copied.values()]);
  for (const [name,value] of [['','a'],['bad name','ok'],['x','한'],['x','a\0b'],['x','a\nb'],
                              ['x','\n tab\r'],['x','é'],[':path','/']]) {
    const headers = new Headers();
    add('valid',name,value,error(()=>headers.set(name,value)),[...headers]);
  }
  add('bad-list',error(()=>new Headers([['a']])),error(()=>new Headers([['x','a','b']])),
      error(()=>new Headers(null)),error(()=>h.get()),error(()=>h.append('x')),
      error(()=>Headers.prototype.set.call({},'a','b')));
  const req = new Request(base,{headers:{cookie:'id=1',host:'foo',origin:'null',
    'Content-Length':'123','Sec-Fetch-Dest':'script','X-Ok':'ok'}});
  add('request',req.url,req.method,req.bodyUsed,[...req.headers],req.signal.aborted);
  for (const method of ['get','head','post','delete','options','put','patch','Custom','TRACE','CONNECT','track','a b']) {
    let result;
    add('method',method,error(()=>{result=new Request(base,{method}).method;}),result);
  }
  add('bad-request',error(()=>new Request('https://a:b@example.org/')),
      error(()=>new Request('https://[')),error(()=>new Request(base,{body:'x'})),
      error(()=>new Request(base,{method:'HEAD',body:''})),error(()=>new Request(base,{signal:{}})));
  const controller=new AbortController();
  const original=new Request(base,{body:new URLSearchParams({q:'가 나'}),method:'post',signal:controller.signal});
  const clone=original.clone();
  const reason={id:3};controller.abort(reason);
  add('clone',clone.signal!==original.signal,original.signal!==controller.signal,
      clone.signal.reason===reason,original.signal.reason===reason,[...clone.headers],
      await original.text(),original.bodyUsed,clone.bodyUsed,await clone.text(),
      error(()=>original.clone()),error(()=>new Request(original)));
  const src = new Request(base,{method:'POST',body:'copied'});
  const dst = new Request(src);
  add('transfer',src.bodyUsed,dst.bodyUsed,await dst.text(),await reject(()=>src.text()));
  for (const status of [0,100,199,200,201,204,205,299,300,304,400,404,500,599,600]) {
    let result;
    const err=error(()=>{const r=new Response('x',{status});result=[r.status,r.ok,r.type,r.statusText,r.redirected,r.url];});
    add('status',status,err,result,error(()=>new Response(null,{status})));
  }
  const res = new Response('한😀\ud800',{status:404,statusText:'Missing',headers:{'X-A':'a','Set-Cookie':'id=1'}});
  const res2=res.clone(); res2.headers.set('X-A','b');
  const reading=res.text();
  add('text',res.status,res.statusText,res.ok,[...res.headers],res.bodyUsed,res2.bodyUsed,
      await reject(()=>res.arrayBuffer()),await reading,[...await res2.bytes()],error(()=>res.clone()));
  const empty = new Response(null,{status:204});
  add('empty',await empty.text(),(await empty.arrayBuffer()).byteLength,empty.bodyUsed,await reject(()=>empty.json()));
  const binary=new Uint8Array([9,1,2,3,8]);
  const bytes=new Response(new DataView(binary.buffer,1,3));
  binary.fill(0);
  add('bytes',[...new Uint8Array(await bytes.arrayBuffer())],bytes.headers.get('content-type'));
  add('bom',await new Response(new Uint8Array([239,187,191,65,255])).text());
  const json=Response.json({answer:'한'},{status:201});
  add('json',json.status,json.headers.get('content-type'),(await json.json()).answer,
      await reject(()=>new Response('{').json()),error(()=>Response.json(undefined)));
  const failure=Response.error();
  add('error',failure.type,failure.status,failure.ok,error(()=>failure.headers.set('x','y')),await failure.text());
  const redirect=Response.redirect(base,301);
  add('redirect',redirect.status,redirect.headers.get('location'),error(()=>redirect.headers.delete('location')),
      error(()=>Response.redirect(base,200)),error(()=>Response.redirect('https://[')));
  add('invalid',error(()=>new Response('',{statusText:'bad\nline'})),
      error(()=>new Response('',{statusText:'한'})),error(()=>new Request()),
      error(()=>Response.prototype.clone.call({})));
  const changing = new Headers({a:'1',b:'2'});
  const cursor = changing.entries();
  const row = cursor.next().value;
  row[1]='wrong';
  changing.set('b','updated');
  changing.append('c','3');
  add('iterate',changing.get('a'),cursor.next().value,cursor.next().value,cursor.next().done);
  const source = new Request(base,{method:'POST',body:'kept'});
  const invalid = error(()=>new Request(source,{method:'GET'}));
  add('atomic',invalid,source.bodyUsed,await source.text());
  const snapshot = new Response(new Uint8Array([4,5,6]));
  const snapshot2 = snapshot.clone();
  const view = await snapshot.bytes();
  view[0]=99;
  add('independent',[...view],[...await snapshot2.bytes()]);
  const fixed = Response.redirect(base).clone();
  add('fixed',error(()=>fixed.headers.append('x','y')),fixed.headers.get('location'));
  const counter = new Response('a');
  const first = counter.text();
  const again = counter.json();
  add('async',first instanceof Promise,again instanceof Promise,await first,await reject(()=>again));
  const originalHeaders = new Response('text',{headers:{a:1}});
  originalHeaders.headers[Symbol.iterator] = function*() { yield ['a','wrong']; };
  add('internal',originalHeaders.clone().headers.get('a'));
  globalThis.fetchCheck = JSON.stringify(rows);
})().catch(e=>{globalThis.fetchCheck=JSON.stringify([['unexpected',e.name,e.message]]);});
