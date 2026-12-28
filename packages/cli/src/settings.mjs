import { readFileSync } from 'node:fs';
import { demand,validStorageId } from './common.mjs';
import { digest } from './graph-files.mjs';

// 웹도 모바일과 같은 API를 설치한다. 한 작업이 끝나기 전에 다음 저장 작업을 시작하지 않는다.
function installWeb(id,install) {
  const encoder=new TextEncoder();
  const length=value=>encoder.encode(value).length;
  const validName=value=>typeof value==='string' && value.isWellFormed() && value && length(value)<=256;
  function access([op,user,key,value]) {
    return new Promise((resolve,reject)=>{
      const request=indexedDB.open('spinon-settings-'+id,1);
      request.onupgradeneeded=()=>request.result.createObjectStore('settings');
      request.onerror=()=>reject(request.error);
      request.onsuccess=()=>{
        const db=request.result;
        try {
          const tx=db.transaction('settings',op==='get'?'readonly':'readwrite');
          const store=tx.objectStore('settings');
          const all=store.get(1);
          let result=null, failure;
          tx.onabort=()=>reject(failure || tx.error);
          tx.oncomplete=()=>resolve(result);
          all.onsuccess=()=>{
            try {
              const rows=all.result===undefined ? [] : all.result;
              const seen=new Set();
              let size=0;
              const valid=row=>{
                if (!Array.isArray(row) || row.length!==3) return false;
                const [u,k,v]=row, identity=JSON.stringify([u,k]);
                if (!validName(u) || !validName(k) || seen.has(identity) ||
                    typeof v!=='string' || !v.isWellFormed() || length(v)>65536) return false;
                size+=length(u)+length(k)+length(v);
                seen.add(identity);
                return true;
              };
              if (!Array.isArray(rows) || rows.length>256 || !rows.every(valid) || size>1048576)
                throw new DOMException('저장된 설정 형식 오류','DataError');
              if (op==='get') {
                result=rows.find(([u,k])=>u===user && k===key)?.[2] ?? null;
                return;
              }
              const next=rows.filter(([u,k])=>u!==user || (op!=='clear' && k!==key));
              if (op==='set') next.push([user,key,value]);
              if (next.length>256 || next.reduce((n,[u,k,v])=>n+length(u)+length(k)+length(v),0)>1048576)
                throw new DOMException('설정 한도 초과','QuotaExceededError');
              store.put(next,1);
            } catch (error) { failure=error;tx.abort(); }
          };
        } catch (error) { reject(error); }
        finally { db.close(); }
      };
    });
  }
  let tail=Promise.resolve();
  const finish=install((ticket,text)=>{
    tail=tail.then(()=>access(JSON.parse(text))).then(
      value=>finish(ticket,JSON.stringify(['',value])),
      error=>finish(ticket,JSON.stringify([error?.name || 'UnknownError',null])));
    return true;
  });
}

export function settingsPage(html,id) {
  const end=html.lastIndexOf('</head><body>');
  demand(validStorageId(id) && end>=0,'BUILD','설정 저장소의 ID와 문서 셸을 확인하세요.');
  const source=readFileSync(new URL('../../../native/v8/src/spinon_settings_facade.inc',import.meta.url),'utf8').trim();
  demand(source.startsWith('R"SPINONJS(') && source.endsWith(')SPINONJS"'),'BUILD','설정 API가 올바르지 않습니다.');
  const api=source.slice('R"SPINONJS('.length,-')SPINONJS"'.length);
  const script='('+installWeb.toString()+')('+JSON.stringify(id)+','+api+')';
  demand(!/<\/script/i.test(script),'BUILD','설정 스크립트에 종료 태그가 있습니다.');
  return html.slice(0,end)+'<script>'+script+'</script>'+html.slice(end);
}

export function addSettings(bundle,id) {
  bundle.html=settingsPage(bundle.html,id);
  const file=bundle.report.files.find(f=>f.name==='index.html');
  file.bytes=Buffer.byteLength(bundle.html);
  file.sha256=digest(bundle.html);
}
