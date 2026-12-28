import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {join,resolve} from 'node:path';
import {runInNewContext} from 'node:vm';

const cli=createRequire(new URL('../../../packages/cli/package.json',import.meta.url));
const {rspack}=await import(cli.resolve('@rspack/core'));
const {build}=await import(cli.resolve('vite'));
const versions=Object.fromEntries(['react','vite','@rspack/core'].map(key=>[key,cli(key+'/package.json').version]));
assert.deepEqual(versions,{react:'19.2.8',vite:'8.3.1','@rspack/core':'2.2.7'});
const root=resolve(process.argv[2]);
mkdirSync(root,{mode:0o700});
const rev=readFileSync(new URL('../../../tools/v8/v8-revision.txt',import.meta.url),'utf8').trim();
assert.match(rev,/^[0-9a-f]{40}$/);
const digest=bytes=>createHash('sha256').update(bytes).digest('hex');
const save=(name,bytes)=>writeFileSync(join(root,name),bytes,{flag:'wx'});
const alias={react:cli.resolve('react')};

// 실행할 소스와 독립적으로 각 행의 속성·텍스트·처리기 결과를 계산한다.
const rows=Array.from({length:256},(_,i)=>i);
const prefix='19.2.8/256/';
const expected=rows.reduce((sum,i)=>sum+i*(i+3)+('항목 '+i).length+('열기 '+i).length,0);
const source=[
  "import React from 'react';",
  'const rows = [',
  ...rows.map(i=>" React.createElement('button', {key:"+i+", title:'항목 "+i+"', onClick:n=>n+"+i+"}, '열기 "+i+"'),"),
  '];',
  'let calls=0;',
  'globalThis.readRows = seed => {',
  ' if (++calls !== 1) throw Error("이전 실행 상태가 남았습니다");',
  ' let sum=0;',
  ' for (const row of rows) {',
  '   const {title,children,onClick}=row.props;',
  '   sum += Number(row.key)*onClick(3)+title.length+children.length;',
  ' }',
  " return React.version+'/'+rows.length+'/'+sum+'/'+seed;",
  '};',
].join('\n');
save('entry.mjs',source);

async function bundle(bundler,minify){
  const entry=join(root,'entry.mjs');
  if(bundler==='vite'){
    const results=await build({
      root,logLevel:'silent',mode:'production',configFile:false,envFile:false,publicDir:false,
      resolve:{alias},define:{'process.env.NODE_ENV':'"production"'},
      build:{write:false,target:'es2022',minify,
        lib:{entry,name:'Startup',formats:['iife']},
        rolldownOptions:{experimental:{attachDebugInfo:'none'}}},
    });
    const outputs=[results].flat().flatMap(x=>x.output);
    assert.equal(outputs.length,1);
    return outputs[0].code;
  }
  const path=join(root,minify?'small':'raw');
  // 외부 React 모듈 번호가 임시 출력 경로의 깊이에 따라 달라지지 않게 한다.
  const compiler=rspack({entry,context:root,mode:'production',target:['web','es2022'],resolve:{alias},
    devtool:false,optimization:{minimize:minify,moduleIds:'natural'},output:{path,filename:'entry.js',iife:true}});
  await new Promise((ok,fail)=>compiler.run((error,stats)=>compiler.close(closeError=>{
    if(error||closeError)return fail(error||closeError);
    if(!stats||stats.hasErrors())return fail(Error(stats?.toString({all:false,errors:true})));
    ok();
  })));
  return readFileSync(join(path,'entry.js'),'utf8');
}

const report={rev,versions,node:process.version,entry:digest(source),expected:prefix+expected,inputs:[]};
const header=['constexpr const char *kRevision="'+rev+'";',
  'constexpr const char *kExpected="'+report.expected+'/";','constexpr Bundle bundles[] = {'];
for(const bundler of ['vite','rspack']){
  const content=[];
  for(const minify of [false,true]){
    const start=process.hrtime.bigint();
    const text=await bundle(bundler,minify);
    const buildUs=Number((process.hrtime.bigint()-start)/1000n);
    assert.ok(!text.includes(')SPINON"')&&!text.includes('\0'));
    const context={};
    runInNewContext(text,context,{timeout:5000});
    assert.equal(context.readRows(73),report.expected+'/73');
    assert.throws(()=>context.readRows(74),/이전 실행 상태/);
    const sha=digest(text);
    save(bundler+(minify?'-min':'-raw')+'.js',text);
    report.inputs.push({bundler,minify,sha,bytes:Buffer.byteLength(text),buildUs});
    content.push('R"SPINON('+text+')SPINON","'+sha+'"');
  }
  assert.ok(report.inputs.at(-1).bytes<report.inputs.at(-2).bytes);
  header.push('{"'+bundler+'",'+content.join(',')+'},');
}
save('startup.inc',header.join('\n')+'\n};\n');
save('build.json',JSON.stringify(report,null,2)+'\n');
