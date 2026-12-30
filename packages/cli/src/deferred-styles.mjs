import {readFileSync} from 'node:fs';
import MagicString from 'magic-string';
import {validStyle} from './style-assets.mjs';
import {demand} from './common.mjs';

const loader='spinon-styles.js';

// import 키워드의 여섯 글자만 같은 길이의 함수 이름으로 바꾼다. 호출과
// 뒤따르는 원본의 줄·열을 유지하고 생성한 코드는 파일 끝에 별도로 놓는다.
function rewrite(source,sites,identifiers) {
  let next=0;
  function binding() {
    for (;;) {
      const key='$_'+(next++).toString(36).padStart(4,'0');
      demand(key.length===6,'BUILD','지연 스타일을 연결할 이름이 부족합니다.');
      if (!identifiers.has(key)) return key;
    }
  }
  const code=new MagicString(source);
  const load=binding(),bindings=new Map();
  code.append('\nimport {loadStyles as '+load+'} from "./'+loader+'";\n');
  for (const {offset,chunkId,styles} of sites) {
    if (!bindings.has(chunkId)) {
      const fn=binding();
      bindings.set(chunkId,fn);
      code.append('function '+fn+'(){return '+load+'('+JSON.stringify(styles)+').then(()=>import("./'+chunkId+'"))}\n');
    }
    demand(source.slice(offset,offset+6)==='import','BUILD','원래 동적 요청의 위치가 다릅니다.');
    code.overwrite(offset,offset+6,bindings.get(chunkId));
  }
  return code.toString();
}

export function installDeferredStyles(files,names,groups,dependencies) {
  demand(!names.has(loader),'BUILD','웹 스타일 로더의 파일 이름이 겹칩니다.');
  const pending=new Map();
  for (const {chunkId,imports} of groups) {
    demand(names.has(chunkId) && chunkId!=='app.js' && !pending.has(chunkId) && imports.length,
      'BUILD','지연 스타일의 소유 청크가 잘못되었습니다.');
    const ids=imports.map(item=>item.resourceId);
    demand(ids.every(id=>validStyle(id) && id!=='app.css' && Object.hasOwn(files,id)) &&
      new Set(ids).size===ids.length,'BUILD','지연 스타일 목록이 출력 파일과 다릅니다.');
    pending.set(chunkId,ids);
  }
  const seen=new Set(),changes=new Map();
  for (const file of names) {
    const sites=[],identifiers=new Set();
    const before=dependencies(file,files[file],names,undefined,undefined,{
      identifiers,
      request(kind,chunkId,offset) {
        if (!pending.has(chunkId)) return;
        demand(kind==='dynamic','BUILD','정적 JS가 지연 스타일의 청크를 먼저 실행합니다.',{file});
        sites.push({offset,chunkId,styles:pending.get(chunkId)});
        seen.add(chunkId);
      },
    });
    if (sites.length) changes.set(file,{before,code:rewrite(files[file],sites,identifiers)});
  }
  for (const {chunkId,imports} of groups) {
    demand(seen.has(chunkId),'BUILD','최종 JS에서 지연 스타일의 요청을 찾을 수 없습니다.',imports[0]);
  }
  const runtime=readFileSync(new URL('./web-style-loader.mjs',import.meta.url),'utf8');
  const map=new MagicString(runtime).generateMap({file:loader,source:'spinon/web-style-loader.mjs',hires:true,includeContent:true});
  names.add(loader);
  dependencies(loader,runtime,names);
  for (const [file,{before,code}] of changes) {
    const after=dependencies(file,code,names);
    demand(after.some(e=>e.kind==='static' && e.chunkId===loader) && after.length===before.length+1 &&
      before.every(edge=>after.some(e=>e.chunkId===edge.chunkId && e.kind===edge.kind && e.specifier===edge.specifier)),
      'BUILD','스타일 연결 뒤 JS 의존성이 달라졌습니다.',{file});
    files[file]=code;
  }
  files[loader]=runtime;
  files[loader+'.map']=map.toString();
  return [loader,loader+'.map'];
}
