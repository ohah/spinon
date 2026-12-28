import {useEffect,useState} from 'react';
import {fileButton,fileInput,subscribePickedFile} from '@spinon/platform';

async function check(file) {
  if (!(file instanceof File) || !/^spinon-sample-[a-f0-9]+\.txt$/.test(file.name) ||
      file.type!=='application/octet-stream' || file.lastModified!==0 || file.size!==262144) throw Error();
  const form=new FormData();
  form.set('file',file);
  const copy=(await new Response(form).formData()).get('file');
  if (copy.name!==file.name || copy.size!==file.size || copy.type!==file.type) throw Error();
  for (const item of [file,copy]) {
    if (!new Uint8Array(await item.arrayBuffer()).every((byte,i)=>byte===(i&255))) throw Error();
  }
  return 'selected '+file.size;
}

export default function App() {
  const [state,setState]=useState({n:0,message:'대기'});
  useEffect(()=>subscribePickedFile(async ({status,file})=>{
    let message;
    try {message=status==='selected'?await check(file):file===null?status:'error';}
    catch {message='error';}
    setState(({n})=>({n:n+1,message:(n+1)+' '+message}));
  }),[]);
  return <div className="page">
    <p>파일 선택 시험</p><p className="path">{state.message}</p>
    <button onClick={()=>fileButton().onClick()}>함수 호출</button>
    {typeof window!=='undefined' && typeof document!=='undefined' ?
      <input {...fileInput()}/> : <button {...fileButton()}>파일 선택</button>}
  </div>;
}
