import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {basename} from 'node:path';
import {verify} from './verify.mjs';

// 정상 기록부터 확인하고 메모리에서 한 항목씩 바꾼다.
const root=process.argv[2];
for(const platform of ['web','ios','android'])verify(root,'vite',platform);
const cases=[
  ['한 글자 선택 누락','web',3,r=>r.rows[1].selection=[2,2]],
  ['수정값 유실','ios',4,r=>r.rows.find(n=>n.label==='Name').value='7386'],
  ['이전 출력','android',4,r=>r.rows.find(n=>n.label==='786').label='736'],
  ['초점 유실','android',5,r=>r.rows.find(n=>n.label==='Clear').focused=false],
  ['키보드 유지','android',5,r=>r.keyboard.afterDismiss=true],
  ['스크롤 누락','ios',6,r=>r.scene.scroll[1]=0],
  ['화면 밖 버튼','android',6,r=>r.rows.find(n=>n.label==='Done').frame.y+=4],
  ['비활성 버튼','ios',6,r=>r.rows.find(n=>n.label==='Done').enabled=false],
  ['이전 문서','ios',7,r=>r.scene.document--],
  ['컨트롤 재생성','android',8,r=>r.scene.nodes.find(n=>n.tag==='input').node++],
  ['입력값 노출','android',8,r=>r.scene.value='Done'],
  ['장면 배경색 오류','web',9,r=>r.scene.nodes.find(n=>n.tag==='button').background[0]=0],
];
for(const [name,platform,index,change] of cases){
  assert.throws(()=>verify(root,'vite',platform,file=>{
    const data=readFileSync(file);
    if(basename(file)!=='stage-'+index+'.json')return data;
    const record=JSON.parse(data);
    change(record);
    return JSON.stringify(record);
  }),assert.AssertionError,name);
}
for(const p of ['web','ios','android']){
  assert.throws(()=>verify(root,'vite',p,file=>readFileSync(file.replace(/stage-3\.png$/,'stage-2.png'))),
    /선택 영역/);
}
console.log(JSON.stringify({rejected:cases.map(([name])=>name),missingSelectionScreens:3},null,2));
