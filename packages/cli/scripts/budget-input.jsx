import {useState} from 'react';

const mobile=typeof window==='undefined';
export default function App() {
  const [status,setStatus]=useState('대기');
  async function run() {
    let n=0;
    const check=ok=>{if(!ok) throw Error('판정'); ++n;};
    const boundary=op=>{
      let error;
      try { op(); } catch(e) {error=e;}
      check(mobile?error instanceof RangeError:!error);
    };
    try {
      setStatus('확인 중');
      const limit=8388608;
      const data=new Uint8Array(limit+1);
      const part=data.subarray(0,limit-4);
      check(new Blob([part,'한']).size===limit-1);
      check(new Blob([part,'🍀']).size===limit);
      check(new File([part,'한\r\n'],'표',{endings:'native'}).size===limit);
      boundary(()=>new Blob([part,'🍀x']));
      boundary(()=>new File([part,'한\r\n'],'표'));
      boundary(()=>new Response(data));
      const request=new Request('https://example.org/',{method:'POST',body:'원본'});
      boundary(()=>new Request(request,{body:data}));
      check(await request.text()==='원본');
      const group=Array(4096).fill('');
      check(new Blob(group).size===0);
      boundary(()=>new Blob([...group,'']));
      const form=new FormData();
      for (const item of group) form.append('k',item);
      boundary(()=>form.set('x','값'));
      check(form.getAll('k').length===4096);
      check(form.has('x')===!mobile);
      form.delete('x');
      form.set('k','한');
      check(form.get('k')==='한'&&[...form][0].length===2);
      form.set('k',new File([part],'표'));
      boundary(()=>new Response(form));
      check(form.get('k').size===limit-4);
      form.delete('k');
      form.append('k','작은 응답');
      const reply=await new Response(form).formData();
      check(reply.get('k')==='작은 응답');
      setStatus((mobile?'모바일':'웹')+' 완료 '+n);
    } catch(error) {setStatus('실패 '+(n+1)+' '+error.name);}
  }
  return <div className="page">
    <p className="title">본문 한도</p>
    <p>{status}</p>
    <button onClick={run}>확인</button>
  </div>;
}
