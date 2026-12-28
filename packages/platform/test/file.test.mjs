import assert from 'node:assert/strict';
import test from 'node:test';
import {fileButton,fileInput,subscribePickedFile} from '../src/index.mjs';

const key=Symbol.for('spinon.platform.file');
const base=value=>Buffer.from(value).toString('base64');

test('기기 결과의 중복 구독과 해제, 합성 클릭 및 취소를 구분한다',t=>{
  const log=[],run=result=>log.push(result);
  assert.throws(()=>subscribePickedFile(0),TypeError);
  const off=subscribePickedFile(run),again=subscribePickedFile(run);
  t.after(off);
  t.after(again);
  const send=globalThis[key];
  fileButton().onClick();
  assert.deepEqual(log.map(x=>x.status),['unavailable','unavailable']);
  off();off();
  for (const code of [0,3,4,2,5,'1']) send(code);
  assert.deepEqual(log.slice(2).map(x=>x.status),['cancelled','too-large','unavailable']);
  assert.ok(log.every(x=>x.file===null && Object.isFrozen(x)));
  again();
  assert.equal(Object.hasOwn(globalThis,key),false);
  send(3);
  assert.equal(log.length,5);
});

test('선택한 바이트와 파일명을 복사하고 길이, 패딩, 경로와 인코딩을 검사한다',async t=>{
  let row;
  t.after(subscribePickedFile(x=>{row=x;}));
  const send=globalThis[key],name=base('자료 원본.txt');
  for (const size of [0,1,2,3,4,127,262143,262144]) {
    const buffer=Buffer.alloc(size);
    for(let n=0;n<size;n++) buffer[n]=n&255;
    send(1,name,base(buffer));
    assert.equal(row.status,'selected');
    const file=row.file;
    assert.equal(file.name,'자료 원본.txt');
    assert.equal(file.lastModified,0);
    assert.equal(file.type,'application/octet-stream');
    assert.deepEqual(Buffer.from(await file.arrayBuffer()),buffer);
  }
  for (const value of ['','..','.','a/b','a\\b','x\ny','1'.repeat(256)]) {
    send(1,base(value),'');
    assert.equal(row.file.name,'file.bin');
  }
  for(const [a,b] of [[name,base(Buffer.alloc(262145))],[name,'YQ='],[name,'AA==AA=='],
    [name,'AA?='],[name,'Zh=='],[name,'AB=='],[base([255]),''],['A===',''],[null,null]]) {
    send(1,a,b);
    assert.deepEqual(row,{status:'unavailable',file:null});
  }
});

test('웹 파일은 길이를 먼저 확인하고 선택을 비운다. 취소 구독도 해제한다',async t=>{
  const log=[];
  t.after(subscribePickedFile(x=>log.push(x)));
  const input=fileInput(),node=new EventTarget(),off=input.ref(node);
  node.dispatchEvent(new Event('cancel'));
  off();
  node.dispatchEvent(new Event('cancel'));
  let reads=0;
  for(const files of [[],[1,2],[{size:262145,arrayBuffer(){reads++;}}],
      [new File([new Uint8Array([0,1,127,255])],'입력')]]) {
    node.files=files;
    node.value='파일';
    await input.onChange({currentTarget:node});
    assert.equal(node.value,'');
  }
  assert.equal(reads,0);
  assert.deepEqual(log.map(x=>x.status),['cancelled','unavailable','unavailable','too-large','selected']);
  assert.deepEqual([...new Uint8Array(await log.at(-1).file.arrayBuffer())],[0,1,127,255]);
});
