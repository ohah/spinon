void (async () => {
  const rows=[], add=(...v)=>rows.push(v);
  const error=f=>{try {f();} catch(e){return e.name;} return 'none';};
  const reject=async f=>{try {await f();} catch(e){return e.name;} return 'none';};
  const buf=new Uint8Array([1,65,66,67,2]);
  const b=new Blob(['가😀',new DataView(buf.buffer,1,3),new Blob(['끝']),'\ud800'],
                   {type:'TEXT/PLAIN;Charset=UTF-8'});
  buf.fill(0);
  const bytes=await b.bytes(); bytes.fill(0);
  add('parts',b.size,b.type,await b.text(),[...new Uint8Array(await b.arrayBuffer())]);
  for (const args of [[],[0,3],[-3],[-6,-3],[7,10,'X/Y'],[5,3],[0,1,'bad\n'],
                      [-100,100],[NaN,2],[0,Infinity]]) {
    const out=b.slice(...args);add('slice',out.type,out.size,[...await out.bytes()]);
  }
  for (const type of ['',' A/B ','한글','a\tb','APPLICATION/OCTET-STREAM'])
    add('type',new Blob([],{type}).type);
  add('bom',await new Blob([new Uint8Array([239,187,191,65,255])]).text());
  const f=new File([b,'!'],'경로/a.txt',{type:'Text/PLAIN',lastModified:123.9});
  add('file',f.name,f.lastModified,f.type,f.size,f instanceof Blob,f.slice() instanceof File,
      f.webkitRelativePath,Object.prototype.toString.call(f));
  add('errors',error(()=>new Blob('abc')),error(()=>new Blob(null)),
      error(()=>new Blob([],{endings:'invalid'})),error(()=>new File([])),error(()=>new File()),
      error(()=>Blob.prototype.slice.call({})));
  const form=new FormData();
  form.append('a','1');form.append('b','2');form.append('a','3');
  form.append('file',f); form.append('blob',b); form.append('named',b,'upload.txt');
  add('form',form.getAll('a'),form.get('file')===f,form.get('blob').name,
      form.get('named').name,form.get('named').type,form.has('a'),form.get('absent'));
  form.set('a',false);form.set('file',f,'renamed');
  const file=form.get('file');
  add('set',[...form.keys()],form.getAll('a'),file.name,file.lastModified,await file.text());
  form.delete('b');form.append('a',null);
  const listed=[],receiver={};
  form.forEach(function(v,k,self){listed.push([k,typeof v==='string'?v:v.name,self===form,receiver===this]);},receiver);
  add('forEach',listed,form.has('b'));
  add('bad-form',error(()=>form.append('x','a','filename')),error(()=>form.set('a')),
      error(()=>form.get()),error(()=>form.delete()),error(()=>FormData.prototype.has.call({},'a')));
  const res=new Response(b), copy=res.clone();
  const saved=await res.blob();
  add('response',res.headers.get('content-type'),res.bodyUsed,saved.type,await saved.text(),
      await reject(()=>res.bytes()),await copy.text());
  const req=new Request('https://example.org/',{method:'POST',body:f});
  add('request',req.headers.get('content-type'),await req.text());
  const params=new Response(new URLSearchParams('a=1&a=2&b=%2B'));
  const decoded=await params.formData();
  add('query',[...decoded],params.bodyUsed,await reject(()=>params.formData()));
  const multipart=new FormData();
  multipart.append('a"\nb','line1\nline2');
  multipart.append('f',new File([new Uint8Array([65,0,66])],'t"est.bin',{type:'application/octet-stream'}));
  const body=new Response(multipart);
  multipart.set('f','modified');
  const content=body.headers.get('content-type');
  const boundary=content.split('boundary=')[1];
  const roundTrip=body.clone();
  const wire=await body.text();
  add('multipart',content.startsWith('multipart/form-data; boundary='),boundary.length>10,
      wire.startsWith('--'+boundary+'\r\n'),wire.split('--'+boundary).length,
      wire.includes('name="a%22%0D%0Ab"\r\n\r\nline1\r\nline2\r\n'),
      wire.includes('filename="t%22est.bin"\r\nContent-Type: application/octet-stream\r\n\r\nA\0B\r\n'),
      wire.endsWith('--'+boundary+'--\r\n'),!wire.includes('modified'));
  const decodedForm=await roundTrip.formData();
  const back=decodedForm.get('f');
  add('roundtrip',[...decodedForm.keys()],decodedForm.get([...decodedForm.keys()][0]),
      back.name,back.type,[...await back.bytes()],roundTrip.bodyUsed,await reject(()=>roundTrip.formData()));
  const raw = new Uint8Array([0,255,1,13,10,45,45,65,66,0,255,3]);
  const source=new Blob([
    '--ABC\r\nContent-Disposition: form-data; name="x"\r\n\r\n1\r\n',
    '--ABC\r\nContent-Disposition: form-data; name="x"\r\n\r\n2\r\n',
    '--ABC\r\nContent-Disposition: form-data; name="upload"; filename="a.bin"\r\n',
    'Content-Type: application/octet-stream\r\n\r\n',raw,'\r\n--ABC--\r\n']);
  const contentType='multipart/form-data; boundary="ABC"';
  const result=await new Response(source,{headers:{'Content-Type':contentType}}).formData();
  add('raw',result.getAll('x'),result.get('upload').name,[...await result.get('upload').bytes()]);
  for (const [type,payload] of [
    ['multipart/form-data','x'],[contentType,'--ABC\r\nbroken'],[contentType,'--ABC\r\n\r\nx\r\n--ABC--\r\n'],
    [contentType,'--ABC\r\nContent-Disposition: form-data; name="x"\r\n\r\nmissing'],
    ['text/plain','a=b']
  ]) {
    const example=new Response(payload,{headers:{'content-type':type}});
    add('malformed',await reject(()=>example.formData()),example.bodyUsed);
  }
  globalThis.binaryCheck=JSON.stringify(rows);
})().catch(e=>{globalThis.binaryCheck=JSON.stringify([['unexpected',e.name,e.message]]);});
