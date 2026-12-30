import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {join} from 'node:path';

export function verifyApp(dir,checks,missing,scaledChecks={}){
  const load=(...parts)=>readFileSync(join(dir,...parts));
  const json=(...parts)=>JSON.parse(load(...parts));
  const old='before/vite';
  const payload=json('payload.json');
  for(const key of [old,'vite','rspack']){
    for(const file of ['chrome.json','chrome-2.625.json','chrome-3.json']){
      const data=json(key,file);
      const expected=Object.hasOwn(scaledChecks,file)?scaledChecks[file]:checks;
      assert.equal(expected.length,checks.length);
      assert.deepEqual(data.checks,expected);
      assert.deepEqual(data,json('vite',file));
    }
    for(const platform of ['android','ios']){
      const build=json(key,platform+'-build.json');
      const data=payload[key][platform];
      assert.match(data.host,/^[a-f0-9]{64}$/);
      if(platform==='android'){
        assert.match(data.dex,/^[a-f0-9]{64}$/);
        assert.equal(data.dex,payload.vite.android.dex);
      }
      for(const name of ['app.js','shell.html']){
        assert.equal(data[name],build.files.find(f=>f.name===name).sha256);
      }
    }
  }
  for(const platform of ['android','ios','web']){
    const before=json(old,platform+'-build.json');
    const after=json('vite',platform+'-build.json');
    if(platform!=='web'){
      assert.notEqual(payload[old][platform].host,payload.vite[platform].host);
      assert.match(before.device.app,/^dev\.spinon\.preview\.p[0-9a-f]{16}$/);
      assert.notEqual(before.device.app,after.device.app);
      delete before.device.app;
      delete after.device.app;
    }
    assert.deepEqual(before,after);
    for(const n of [0,1,2]){
      const prefix=platform+'-'+(n?'run'+n:'initial');
      const rows=json(old,prefix+'.json');
      const expected=!n?'대기':platform==='web'?'일치 '+checks.length+' · '+n+'회':'실패 Error '+missing;
      const status=rows.filter(r=>/^(대기|일치|실패)/.test(r.label));
      assert.deepEqual(status.map(r=>r.label),[expected]);
      const buttons=rows.filter(r=>r.tag==='button'||r.role?.endsWith('Button'));
      assert.equal(buttons.length,1);
      const [button]=buttons;
      assert.ok(button.enabled&&button.label==='검사'&&button.frame.width>0&&button.frame.height>0);
      assert.equal(load(old,prefix+'.png').subarray(0,8).toString('hex'),'89504e470d0a1a0a');
    }
  }
  return json('vite','chrome.json').browser;
}

export function verifySession(browser,script,rows,after,before){
  const html='<!doctype html><html lang="ko"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><style>p { width: 17px }</style></head><body><div id="box"></div></body></html>';
  const source=readFileSync(new URL(script,import.meta.url),'utf8');
  const code='(()=>{'+source+'\nconst observed=compareSheets(),expected='+JSON.stringify(rows)+';'+
    'if(JSON.stringify(observed)!==JSON.stringify(expected)){'+
    'const i=expected.findIndex((r,i)=>JSON.stringify(observed[i])!==JSON.stringify(r));'+
    'throw Error("행 "+i+" "+JSON.stringify(observed[i]));}'+
    (script==='adoption.js'?'checkSheetLimits();':'')+'})()';
  const hash=data=>createHash('sha256').update(data).digest('hex');
  for(const data of before?[before,after]:[after]){
    assert.equal(data.browser,browser);
    assert.equal(data.html,html);
    assert.deepEqual(data.rows,rows);
    assert.equal(data.source,hash(source));
    assert.equal(data.input,hash(code));
    for(const [platform,version] of [['android','17'],['ios','26.2']]){
      assert.equal(data[platform].version,version);
      assert.match(data[platform].host,/^[a-f0-9]{64}$/);
      if(before)assert.notEqual(before[platform].host,after[platform].host);
      assert.equal(data[platform].log,data===before?'행 0 '+JSON.stringify([rows[0][0],false]):'검사 통과 1\n검사 통과 2');
    }
  }
}
