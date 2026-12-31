// 보관 결과를 실행하지 않는다. 저장소의 고정 생성기만 임시 폴더에 비교 코드를 만든다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {mkdtempSync,readFileSync,rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';

const root=fileURLToPath(new URL('../../../../',import.meta.url));
const scripts=join(root,'packages/cli/scripts');
const revision=readFileSync(join(root,'tools/v8/v8-revision.txt'),'utf8').trim();
const hash=file=>createHash('sha256').update(readFileSync(file)).digest('hex');
const read=(dir,name)=>JSON.parse(readFileSync(join(dir,name+'.json'),'utf8'));
const folders=process.argv.slice(2);
assert.ok([3,4,5,6,7,8,9].includes(folders.length));
const [range,custom,current,kinds,urls,emails,modes,numeric,constraints]=folders.map(dir=>read(dir,'sessions'));
const [first,second,third,selection,address,mail,transitions,numbers,bounds]=folders.map(dir=>read(dir,'chrome'));

function checkRows(rows,size){
  assert.equal(rows.length,size);
  assert.equal(new Set(rows.map(row=>row[0])).size,size);
}
function browser(data,size){
  assert.equal(data.compat,'CSS1Compat');
  assert.match(data.userAgent,/HeadlessChrome\/159\./);
  checkRows(data.rows,size);
}
function observations(){
  assert.match(first.product,/^Chrome\/159\./);
  const {results,emptyValue,sameLine,cleared,receiver}=first.observation;
  checkRows(results,51);
  assert.equal(receiver,'TypeError');
  assert.deepEqual(emptyValue,['',0,0,'none']);
  assert.deepEqual(cleared,emptyValue);
  assert.deepEqual(sameLine,['abc',1,2,'backward']);
  assert.deepEqual(results[33],['line-break','ok','aAbcd',1,5,'none','']);
  assert.equal(results.find(([id])=>id==='reverse')[1],'IndexSizeError');
  browser(second,27);
  assert.deepEqual(second.rows[11],['clone','10011011','']);
  assert.deepEqual(second.rows[22],['events',0,false,true,[
    ['capture',1,true],['target',2,true,false,true,'once']]]);
  browser(third,39);
  assert.deepEqual(third.rows[12],['copy','next','next','a한bc',0,0,'none','10001']);
  assert.deepEqual(third.rows[18],['empty-same','preset','preset','',0,0,'none','11110']);
  for(const row of third.rows){
    if(row.length!==8)continue;
    const [id,attr,initial,value,,,,flags]=row;
    assert.equal(initial,attr??'',id);
    const present=Number(attr!==null), empty=Number(value==='');
    assert.equal(flags,[present,empty,empty,empty,1-empty].join(''),id);
  }
}

function kindObservations(){
  browser(selection,204);
  const {rows}=selection;
  const types=['text','text','search','tel','password','url','text','text','text','text'];
  for(const [i,type] of types.entries()){
    const row=rows[10*i+3];
    assert.equal(row[0],i+'-direction');
    assert.equal(row[2],type);
    assert.deepEqual(row.slice(5),['A\u{1F4A1}BC',1,3,'backward',false]);
  }
  const unsupported=['hidden','email','date','month','week','time','datetime-local','number',
    'range','color','checkbox','radio','file','submit','image','reset','button'];
  const error='InvalidStateError';
  for(const [i,type] of unsupported.entries()){
    assert.deepEqual(rows[100+i],['unsupported-'+type,type,null,null,null,
      error,error,error,'ok',error,error,null,null,null]);
  }
  for(let i=0;i<8;i++){
    const range=i===5?[1,4,'backward']:[5,5,'none'];
    assert.deepEqual(rows[120+7*i],['change-'+i+'-url','url','url',null,'','ab cd',...range,false]);
  }
  assert.deepEqual(rows[173].slice(5),['',0,0,'none',true]);
  assert.deepEqual(rows[175].slice(5),['abc',1,3,'backward',false]);
  assert.deepEqual(rows[177],['argument',error,null,null,null]);
  assert.deepEqual(rows.slice(179,182).map(r=>r.slice(4,7)),[
    [' abc ','abc',3],[' abc ','abc',3],['next','next',3]]);
  assert.deepEqual(rows[195].slice(4),['after','',0,0,'none',true]);
  for(const [i,caret] of [3,0].entries()){
    const start=196+i*4;
    assert.deepEqual(rows.slice(start,start+4).map(r=>r.slice(4,8)),[
      ['  abc  ','abc',caret,caret],['  abc  ','abc',0,0],
      ['  NEW  ','  NEW  ',0,0],['  abc  ','  abc  ',caret,caret]]);
  }
}

function urlObservations(){
  browser(address,61);
  const mismatches=new Set([
    'clean','relative','network','bad-scheme','empty-host','space-port','space-ip','space-ipv6',
    'bad-space-escape','space-opaque','bad-port','bad-ipv6','ip','bad-host','nul',
    'path-surrogate','host-surrogate','dirty','dirty-default','custom','copy','disabled',
    'readonly','fieldset','legend','list','again',
  ]);
  const {rows}=address;
  for(const [key,flags,message,units] of rows){
    if(key==='events'||key==='getter')continue;
    const eligible=!['disabled','readonly','fieldset','list'].includes(key);
    const missing=['missing','empty','tab'].includes(key);
    const mismatch=mismatches.has(key);
    const customError=['custom','disabled','readonly','fieldset','legend','list'].includes(key);
    const valid=!(missing||mismatch||customError);
    assert.equal(flags,[eligible,missing,mismatch,customError,valid,eligible&&valid,eligible&&!valid,
      !eligible||valid,true].map(Number).join(''),key);
    assert.equal(message,!eligible||valid?'':customError?'다른 주소를 입력하세요.':'default',key);
    assert.equal(units.length===0,missing||key==='optional',key);
  }
  assert.equal(rows[45][3].at(-1),0xd800);
  assert.deepEqual(rows[50][3],rows[49][3]);
  assert.deepEqual(rows[58],['events',false,true,[[true,false,true,true,true]]]);
  assert.deepEqual(rows[60],['getter',true,true,false,'get typeMismatch',0,'TypeError']);
}

function emailObservations(){
  browser(mail,80);
  const {rows}=mail;
  const accepted=new Set(['optional','missing','list','dirty-list','empty','space','label','case',
    'digits','plus','dot','dots','symbols','ip','lines','punycode','63','long-local','long-host',
    'multi-empty','multi-space','list-one','list-ok','repaired']);
  for(const [key,flags,message,units] of rows.slice(0,71)){
    if(key==='events')continue;
    const eligible=!['disabled','readonly','fieldset','datalist'].includes(key);
    const missing=['missing','empty','space','multi-empty','multi-space'].includes(key);
    const mismatch=!accepted.has(key);
    const customError=['custom','disabled','readonly'].includes(key);
    const valid=!(missing||mismatch||customError);
    assert.equal(flags,[eligible,missing,mismatch,customError,valid,eligible&&valid,eligible&&!valid,
      !eligible||valid,true].map(Number).join(''),key);
    assert.equal(message,!eligible||valid?'':customError?'주소를 확인하세요.':'default',key);
    assert.equal(units.length===0,missing||key==='optional',key);
  }
  assert.deepEqual(rows[69],['events',false,true,[[true,false,true,true,true]]]);
  for(const [i,value] of [[2,'a@b , c@d'],[3,'a@b,c@d'],[52,'a@b,,c@d'],[54,'a@b,c@d,e@f'],
    [60,'a@b,\ud800@d'],[70,'a@b,c@d']]){
    assert.equal(String.fromCharCode(...rows[i][3]),value);
  }
  const before='  a@b , c@d \n',after='  d@e , b@c \t';
  const modes=['pre','order','post','same','remove','text','url','rewrite','absent'];
  for(const [i,key] of modes.entries()){
    const type=['text','rewrite','absent'].includes(key)?'text':key==='url'?'url':'email';
    const multiple=type!=='text'&&key!=='remove';
    const value=key==='rewrite'?'  a@b , c@d ':key==='absent'?'a@b , c@d':'a@b,c@d';
    const next=type==='text'?after:type==='url'?'d@e , b@c':
      ['pre','order'].includes(key)?'d@e,b@c':value;
    const a=[type,multiple,value,before,type==='email'];
    const b=[type,multiple,next,after,type==='email'];
    assert.deepEqual(rows[71+i],[key,a,a,b,b],key);
  }
}

function modeObservations(){
  browser(transitions,90);
  const {rows}=transitions;
  const types=['hidden','button','reset','submit','image','checkbox','radio','file'];
  const states=['absent','clean','edited','empty','remove','next','same','cleared','list','address'];
  function field(kind,raw,names){
    const missing=kind==='checkbox'||kind==='radio'?'on':'';
    const value=kind==='file'?'':raw??missing;
    return [kind,value,raw??'',raw,names,null,null,null];
  }
  let i=0;
  for(const kind of types){
    for(const state of states){
      const previous=' old\r\n ';
      const original={absent:null,cleared:'',remove:null,next:'later'};
      const edited={edited:' AB\ud800 ',remove:' AB\ud800 ',next:' AB\ud800 ',same:' old ',list:'a@b,c@d'};
      const initial=Object.hasOwn(original,state)?original[state]:previous;
      const raw=kind==='file'?initial:edited[state]??initial;
      const names=raw===null?['type']:state==='remove'?['type','value']:
        state==='list'?['value','multiple','type']:['value','type'];
      const before=field(kind,raw,names);
      const after=['text',(raw??'').replace(/[\r\n]/g,''),raw??'',raw];
      assert.deepEqual(rows[i++],[kind+'-'+state,before,before,
        [...after,names,0,0,'none'],[...after,names.filter(n=>n!=='type'),0,0,'none'],'new','copy']);
    }
    const absent=field(kind,null,['type']);
    const writes=['a\r\nb','','','x'].map(value=>[
      kind==='file'&&value?'InvalidStateError':'',field(kind,kind==='file'?'seed':value,['type','value'])]);
    assert.deepEqual(rows[i++],[kind+'-write',absent,...writes,absent]);
  }
  assert.deepEqual(rows[i++],['convert-kind',field('checkbox','bar',['type','value'])]);
  assert.deepEqual(rows[i],['convert-value','InvalidStateError',field('file','bar',['type','value'])]);
}

function numberObservations(){
  browser(numbers,132);
  const {rows}=numbers;
  let index=0;
  function state(value,raw){
    return ['number',value,value===''?'NaN':String(Number(value)),raw,null,null];
  }
  const accepted=new Set(['-0','-0.0','-.0','-01','01','.1','-1.3E+2','1.e2','-1.e+3','1e03','1e308',
    '1e-700','-1e-700','0e9999','1.000000000000001','1.7976931348623157e308','1.7976931348623158e308',
    '5e-324','4e-324','1e-324','-3e-324','00000.0','012345678901234567890123456789','0',
    '0e+99999999999999999999999','-000.1e-1000000000000000000000']);
  for(const [i,[,raw]] of rows.slice(0,56).entries()){
    const value=accepted.delete(raw)?raw:'';
    assert.deepEqual(rows[index++],['literal-'+i,raw,state(value,'8'),state(value,'90')]);
  }
  assert.equal(accepted.size,0);
  const assignments=['0','0','',null,null,'1e-7','0.000001','1e+21','0.30000000000000004',
    '5e-324','1.7976931348623157e+308','0','','7','','2','',null,null];
  for(const [i,value] of assignments.entries()){
    assert.deepEqual(rows[index++],['assign-'+i,value===null?'TypeError':'',
      state(value??'42','42'),state(value??'11','11')]);
  }
  for(const from of ['text','url','email','number','hidden','file','radio']){
    const line=['text','url','email'].includes(from)?'12':'';
    const trimmed=['url','email'].includes(from)?'7':'';
    const values=[line,trimmed,'5','','-0',''];
    for(const [i,raw] of ['1\n2',' 7 ','5','bad','-0',''].entries()){
      const value=values[i], initial=state(value,raw);
      assert.deepEqual(rows[index++],['switch-'+from+'-'+i,initial,initial,[value,value,value],
        raw.replace('\n',''),'9','8','7']);
    }
  }
  for(const [i,value] of ['','1.2e3','','12','-3.5'].entries()){
    assert.deepEqual(rows[index++],['edited-'+i,state(value,'old'),value||'old',value||'old',value,['value','type']]);
  }
  for(const type of ['text','email','file','button','radio']){
    assert.deepEqual(rows[index++],['other-'+type,'NaN','InvalidStateError','InvalidStateError','TypeError','TypeError']);
  }
  assert.deepEqual(rows.slice(index),[
    ['convert-number',1,state('-2.5','')],
    ['convert-text',2,'InvalidStateError',['text','-2.5','NaN','',0,0]],
    ['convert-value',3,state('','')],
    ['brand','TypeError','TypeError'],
    ['shadow',0,'7',''],
  ]);
}

function constraintObservations(){
  browser(bounds,128);
  const {rows}=bounds;
  const sequence=['optional','empty','clean','edited','changed-default','default-base','new-base',
    'quarter','overflow','reversed','custom','disabled','readonly','ignored','fieldset','legend','datalist',
    'text','back','events','repaired'];
  for(let i=0;i<19;i++)sequence.push('min-'+i,'max-'+i,'step-'+i);
  for(const [name,count] of [['fraction',16],['edge',13],['mixed',21]]){
    for(let i=0;i<count;i++)sequence.push(name+'-'+i);
  }
  assert.deepEqual(rows.map(row=>row[0]),sequence);
  const flags=new Map();
  for(const row of rows){
    const [key,value,,,,,bits,message]=row;
    if(key==='events'){
      assert.deepEqual(row,['events',false,true,[[true,false,true,true,true]]]);
      continue;
    }
    assert.equal(row.length,8);
    assert.match(bits,/^[01]{15}$/);
    const [candidate,missing,type,custom,below,above,step,bad,valid,yes,no,inside,outside,ok,live]=
      Array.from(bits,s=>s==='1');
    assert.equal(type||bad,false,key);
    assert.equal(valid,!(missing||custom||below||above||step),key);
    assert.equal(yes,candidate&&valid,key);
    assert.equal(no,candidate&&!valid,key);
    assert.equal(inside&&outside,false,key);
    assert.equal(outside,candidate&&(below||above),key);
    assert.equal(ok,!no,key);
    assert.equal(live,true,key);
    assert.equal(message,ok?'':custom?'숫자를 다시 확인하세요':'default',key);
    if(value==='')assert.equal(below||above||step,false,key);
    if(!candidate)assert.equal(inside,false,key);
    flags.set(key,bits);
  }
  for(const [key,bits] of Object.entries({
    optional:'100000001101011',empty:'110000000011001',clean:'100000100011001',
    'default-base':'100000001101011','new-base':'100000100011001',reversed:'100011000010101',
    readonly:'000111000000011',fieldset:'000011000000011',legend:'100011000010101',
    text:'100000001100011',repaired:'100000001101011','fraction-5':'100000001100011',
    'fraction-7':'100000100010001','edge-4':'100001000010101','edge-5':'100001100010101',
    'mixed-0':'100001000010101','mixed-1':'100010000010101',
    'mixed-15':'100001000010101','mixed-16':'100010000010101',
  }))assert.equal(flags.get(key),bits,key);
}

function checkRange(){
  assert.equal(range.v8Revision,revision);
  assert.equal(range.fixtureSha256,hash(join(root,'examples/bootstrap/range-text.fixture.mjs')));
  assert.equal(range.chromeSha256,hash(join(folders[0],'chrome.json')));
  assert.deepEqual(range.sessions.map(({os,triple,stdout})=>[os,triple,stdout]),[
    ['Android AVD API 37','aarch64-linux-android','browser_apis=matched'],
    ['iOS 26.2 Simulator','aarch64-apple-ios-sim','browser_apis=matched'],
  ]);
  const binaries=range.sessions.flatMap(r=>[r.sessionSha256,r.ffiSha256]);
  for(const digest of binaries)assert.match(digest,/^[a-f0-9]{64}$/);
  assert.equal(new Set(binaries).size,4);
}

function checkRuns(record,names,android){
  assert.equal(record.v8,revision);
  const expected=[];
  const devices=[['ios-session','iPhone 16 · iOS 26.2 Simulator'],['android-session',android]];
  for(const [executable,device] of devices)for(const round of [1,2])for(const script of names){
    expected.push({device,round,executable,script,stdout:'browser_apis=matched\n'});
  }
  assert.deepEqual(record.runs,expected);
  const keys=[...names,'ios-session','android-session','ios.gn','android.gn'];
  assert.deepEqual(Object.keys(record.sha256).sort(),keys.sort());
  const hashes=Object.values(record.sha256);
  for(const digest of hashes)assert.match(digest,/^[a-f0-9]{64}$/);
  assert.equal(new Set(hashes).size,keys.length);
}

function bundles(){
  const dir=mkdtempSync(join(tmpdir(),'spinon-input-'));
  function make(name,script,args,expected,record=current){
    const file=join(dir,name);
    execFileSync(process.execPath,[join(scripts,script),...args,file],{timeout:15000});
    assert.equal(hash(file),record.sha256[name],name);
    // 생성된 비교기의 전체 기대 행이 실제로 대조하는 원문과 같은지 확인한다.
    assert.ok(readFileSync(file,'utf8').includes(JSON.stringify(expected)),name);
  }
  try{
    make('value.js','input-default-value.mjs',['session'],third.rows);
    make('validity.js','validity/custom.mjs',['session'],second.rows);
    make('range.js','input-range/bundle-text.mjs',[],first.observation);
    assert.equal(current.sha256['range.js'],range.bundleSha256);
    assert.equal(current.sha256['validity.js'],custom.sha256['custom.js']);
    assert.equal(current.sha256['limits.js'],hash(join(scripts,'input-default-value-limits.js')));
    assert.equal(custom.sha256['limits.js'],hash(join(scripts,'validity/custom-limits.js')));
    for(const platform of ['ios','android']){
      assert.equal(current.sha256[platform+'.gn'],custom.sha256[platform+'.gn']);
      assert.notEqual(current.sha256[platform+'-session'],custom.sha256[platform+'-session']);
    }
    if(kinds){
      make('kinds.js','input-kinds.mjs',['session'],selection.rows,kinds);
      assert.equal(kinds.sha256['limits.js'],hash(join(scripts,'input-kinds-limits.js')));
      assert.equal(kinds.sha256['previous.js'],current.sha256['limits.js']);
      for(const key of ['range.js','validity.js','value.js','ios.gn','android.gn']){
        assert.equal(kinds.sha256[key],current.sha256[key],key);
      }
      if(urls){
        make('url.js','validity/url.mjs',['session'],address.rows,urls);
        assert.equal(urls.sha256['limits.js'],hash(join(scripts,'validity/url-limits.js')));
        assert.equal(urls.sha256['previous.js'],custom.sha256['limits.js']);
        for(const key of ['kinds.js','range.js','validity.js','value.js','ios.gn','android.gn']){
          assert.equal(urls.sha256[key],kinds.sha256[key],key);
        }
      }
      if(emails){
        make('email.js','validity/email.mjs',['session'],mail.rows,emails);
        assert.equal(emails.sha256['mail-limits.js'],hash(join(scripts,'validity/email-limits.js')));
        for(const [key,sha] of Object.entries(urls.sha256)){
          if(!key.endsWith('-session'))assert.equal(emails.sha256[key],sha,key);
        }
      }
      if(modes){
        make('modes.js','input-modes.mjs',['session'],transitions.rows,modes);
        assert.equal(modes.sha256['value-limits.js'],hash(join(scripts,'input-modes-limits.js')));
        for(const [key,sha] of Object.entries(emails.sha256)){
          if(!key.endsWith('-session'))assert.equal(modes.sha256[key],sha,key);
        }
      }
      if(numeric){
        make('number.js','input-number.mjs',['session'],numbers.rows,numeric);
        assert.equal(numeric.sha256['number-limits.js'],hash(join(scripts,'input-number-limits.js')));
        for(const [key,sha] of Object.entries(modes.sha256)){
          if(!key.endsWith('-session'))assert.equal(numeric.sha256[key],sha,key);
        }
      }
      if(constraints){
        make('constraints.js','validity/number.mjs',['session'],bounds.rows,constraints);
        assert.equal(constraints.sha256['constraints-limits.js'],hash(join(scripts,'validity/number-limits.js')));
        for(const [key,sha] of Object.entries(numeric.sha256)){
          if(!key.endsWith('-session'))assert.equal(constraints.sha256[key],sha,key);
        }
      }
      const binaries=[custom,current,kinds,urls,emails,modes,numeric,constraints].filter(Boolean).flatMap(r=>[
        r.sha256['ios-session'],r.sha256['android-session']]);
      assert.equal(new Set(binaries).size,binaries.length);
    }
  }finally{rmSync(dir,{recursive:true,force:true});}
}

observations();
checkRange();
checkRuns(custom,['custom.js','limits.js'],'Pixel 7 · Android API 37 arm64-v8a AVD');
checkRuns(current,['value.js','range.js','validity.js','limits.js'],'Pixel 7 · Android API 37 AVD');
if(kinds){
  kindObservations();
  checkRuns(kinds,['kinds.js','value.js','range.js','validity.js','limits.js','previous.js'],
    'Pixel 7 · Android API 37 arm64-v8a AVD');
}
if(urls){
  urlObservations();
  checkRuns(urls,['url.js','limits.js','kinds.js','value.js','range.js','validity.js','previous.js'],
    'Pixel 7 · Android API 37 arm64-v8a AVD');
}
if(emails){
  emailObservations();
  checkRuns(emails,['email.js','mail-limits.js','url.js','limits.js','kinds.js','value.js','range.js',
    'validity.js','previous.js'],'Pixel 7 · Android API 37 arm64-v8a AVD');
}
if(modes){
  modeObservations();
  checkRuns(modes,['modes.js','value-limits.js','email.js','mail-limits.js','url.js','limits.js',
    'kinds.js','value.js','range.js','validity.js','previous.js'],'Pixel 7 · Android API 37 arm64-v8a AVD');
}
if(numeric){
  numberObservations();
  checkRuns(numeric,['number.js','number-limits.js','modes.js','value-limits.js','email.js','mail-limits.js',
    'url.js','limits.js','kinds.js','value.js','range.js','validity.js','previous.js'],
    'Pixel 7 · Android API 37 arm64-v8a AVD');
}
if(constraints){
  constraintObservations();
  checkRuns(constraints,['constraints.js','constraints-limits.js','number.js','number-limits.js','modes.js',
    'value-limits.js','email.js','mail-limits.js','url.js','limits.js','kinds.js','value.js','range.js',
    'validity.js','previous.js'],'Pixel 7 · Android API 37 arm64-v8a AVD');
}
bundles();
console.log(constraints?'한 줄 입력 812행과 모바일 세션 실행 270건 대조':numeric?'한 줄 입력 684행과 모바일 세션 실행 210건 대조':modes?'한 줄 입력 552행과 모바일 세션 실행 158건 대조':
  emails?'한 줄 입력 462행과 모바일 세션 실행 114건 대조':urls?'한 줄 입력 382행과 모바일 세션 실행 78건 대조':kinds?'한 줄 입력 321행과 모바일 세션 실행 50건 대조':
  '한 줄 입력 117행과 모바일 세션 실행 26건 대조');
