import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { constants, copyFileSync, lstatSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { attributeCases, cases, clipCases, collectionCases, containerCases, observerCases, originalCases, styleCases } from './dom-inputs.mjs';
import { fingerprint } from './catalog.mjs';

const root = fileURLToPath(new URL('../../',import.meta.url));
const scripts = join(root,'packages/cli/scripts');
const bundlers = ['vite','rspack'];
const read = path=>JSON.parse(readFileSync(path,'utf8'));
const run = (file,...args)=>execFileSync(process.execPath,[join(scripts,file),...args],{stdio:'inherit'});

export function parse(args) {
  const [mode,dir,android,ios,socket] = args;
  assert.ok(dir && dir.trim() && !dir.startsWith('-'),'새 결과 또는 재검사할 디렉터리가 필요합니다');
  if (mode==='--verify'||mode==='--verify-original'||mode==='--verify-style'||mode==='--verify-containers'||mode==='--verify-observers'||mode==='--verify-attributes'||mode==='--verify-clips'||mode==='--verify-collections') {
    assert.equal(args.length,2);
  } else {
    assert.ok(mode==='--run' && args.length===5,'--run, --verify, --verify-original, --verify-style, --verify-containers, --verify-observers, --verify-attributes, --verify-clips, --verify-collections 중 하나를 지정하세요');
    assert.match(android,/^emulator-\d+$/);
    assert.match(ios,/^[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12}$/i);
    assert.ok(socket && socket.trim());
  }
  return {mode,dir:resolve(dir),android,ios,socket};
}

function files(name) {
  const list = ['chrome.json'];
  if (['layout','inline','computed','containers','containerbox','containerflow','indices','margins','pixels','roots','dataset','containerauto','containerflex','keywords','scrollmargin','scrollclip','containercolumn','containergrid','batches'].includes(name)) list.push('chrome-2.625.json','chrome-3.json');
  for (const p of ['web','android','ios']) {
    list.push(p+'-build.json');
    for (const step of ['initial','run1','run2']) list.push(p+'-'+step+'.json',p+'-'+step+'.png');
  }
  return list;
}

function collect({dir,android,ios,socket},name) {
  const build = join(dir,'build',name);
  mkdirSync(build);
  for (const bundler of bundlers) {
    run('check-dom.mjs',join(build,bundler),android,ios,socket,bundler,name);
  }
  // 보관본에 실행 파일, 앱 소스나 장치 식별 정보를 포함한 명령 로그를 복사하지 않는다.
  const out = join(dir,'records',name);
  mkdirSync(out);
  for (const b of bundlers) {
    mkdirSync(join(out,b));
    for (const file of files(name)) {
      const from = join(build,b,file);
      assert.ok(lstatSync(from).isFile());
      copyFileSync(from,join(out,b,file),constants.COPYFILE_EXCL);
    }
  }
}

export function verifyCase(folder,{id,name,count,record}) {
  // 기대값은 수집이 끝난 뒤에만 기존 Chrome 기록과 대조한다.
  const actual = fingerprint(folder);
  assert.equal(actual.files,files(name).length*bundlers.length);
  for (const b of bundlers) {
    for (const file of files(name).filter(f=>f.startsWith('chrome'))) {
      const reference = read(join(folder,b,file));
      assert.equal(reference.checks.length,count);
      assert.deepEqual(reference,read(join(root,'spec/internal/evidence',record,b,file)),name+' '+b+' '+file);
    }
  }
  run('verify-dom.mjs',folder,name);
  return {id,name,count,...actual};
}

function main(options) {
  const {mode,dir} = options;
  const live = mode==='--run';
  if (live) {
    assert.ok(process.env.SPINON_SIM_DEVICE_SET,'전용 Simulator 세트를 지정하세요');
    assert.ok(lstatSync(options.socket).isSocket(),'idb 소켓이 필요합니다');
    mkdirSync(dir,{mode:0o700});
    mkdirSync(join(dir,'build'));
    mkdirSync(join(dir,'records'));
  } else {
    assert.ok(lstatSync(join(dir,'records')).isDirectory());
  }
  const rows = [];
  const selected=mode==='--verify-original' ? originalCases :
    mode==='--verify-style' ? styleCases :
    mode==='--verify-containers' ? containerCases :
    mode==='--verify-observers' ? observerCases :
    mode==='--verify-attributes' ? attributeCases :
    mode==='--verify-clips' ? clipCases :
    mode==='--verify-collections' ? collectionCases : cases;
  for (const item of selected) {
    console.log(item.id+' '+item.name);
    if (live) collect(options,item.name);
    rows.push(verifyCase(join(dir,'records',item.name),item));
  }
  const summary = {version:'0.1.0-draft',rows};
  const path = join(dir,'matrix.json');
  if (live) writeFileSync(path,JSON.stringify(summary,null,2)+'\n',{flag:'wx'});
  else assert.deepEqual(read(path),summary);
  console.log((live?'기기에서 실행':'보관 결과 재검사')+' · '+rows.length+'종 · '+
    rows.reduce((n,row)=>n+row.count,0)+'항목 · 앱 '+rows.length*6+'개');
}

if (import.meta.main) main(parse(process.argv.slice(2)));
