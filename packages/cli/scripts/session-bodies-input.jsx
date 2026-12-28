import {useState} from 'react';

const mobile=typeof window==='undefined',unit=8388608;
export default function App() {
  const [status,setStatus]=useState('대기');
  async function run() {
    let n=0;
    const check=ok=>{if(!ok) throw Error('판정'); ++n;};
    const boundary=op=>{
      let error;
      try {op();} catch(e) {error=e;}
      check(mobile?error instanceof RangeError:!error);
    };
    try {
      setStatus('확인 중');
      const source=new Uint8Array(unit);
      source[0]=73;
      const blob=new Blob([source]);
      const file=new File([source.subarray(1)],'f');
      const copy=new Blob([blob]);
      const original=new Request('https://example.org/',{method:'POST',body:blob});
      const response=new Response(source),twin=response.clone(),other=new Response(copy);
      const one=new Blob(['a']);
      // 7 × 8 MiB의 고정 바이트와 파일명까지 정확히 8 MiB인 폼 한 개다.
      const form=new FormData();
      form.set('',file);
      check(form.get('').size===unit-1);
      boundary(()=>new Blob(['x']));
      boundary(()=>blob.slice(0,1));
      boundary(()=>original.clone());
      boundary(()=>response.clone());
      boundary(()=>form.append('x',''));
      check(form.has('x')!==mobile);
      if(!mobile) form.delete('x');
      check(form.get('').name==='f'&&!original.bodyUsed&&!response.bodyUsed);
      const moved=new Request(original);
      check(original.bodyUsed&&!moved.bodyUsed);
      form.delete('');
      const reuse=moved.clone();
      check(!moved.bodyUsed);
      boundary(()=>form.set('k',''));
      check(form.has('k')!==mobile);
      const bytes=new Uint8Array(await reuse.arrayBuffer());
      check(bytes.length===unit && bytes[0]===73);
      check([blob,copy,file,one].map(x=>x.size).join(',')===[unit,unit,unit-1,1].join(','));
      for (const body of [moved,response,twin,other]) {
        const data=new Uint8Array(await body.arrayBuffer());
        check(data.length===unit && data[0]===73 && data[unit-1]===0);
      }
      setStatus((mobile?'모바일':'웹')+' 완료 '+n);
    } catch(error) {setStatus('실패 '+(n+1)+' '+error.name);}
  }
  return <div className="page">
    <p className="title">본문 한도</p>
    <p>{status}</p>
    <button onClick={run}>확인</button>
  </div>;
}
