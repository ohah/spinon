import {verifyLayout} from './verify-layout.mjs';

const colors=[
  [4,'183d5d'],[5,'359992'],[6,'fb7d59'],
  [8,'286acc'],[9,'6553bf'],[10,'f08cb9'],
  [12,'2ba585'],[13,'65b9de'],[14,'9b78ca'],[15,'ffd683'],[16,'e75456'],
];
const tags=['div','p',...Array(15).fill('div'),'button'];
const displays=tags.map((_,i)=>[2,3,7,11].includes(i)?'flex':'block');

function layout(stage) {
  const flip=[1,2,4].includes(stage);
  const width=stage<2?320:290;
  const growY=flip?268:96,shrinkY=flip?224:148,wrapY=flip?96:192;
  const extra=(width-133)/3,first=40+extra,second=40+extra*2;
  // 첫 자식을 82로 고정하면 나머지 두 항목의 축소 가중치는 각각 192다.
  const loss=(386-width)/2,middle=192-loss,last=96-loss;
  const columns=stage<2?3:2;
  const wrapped=Array.from({length:5},(_,i)=>{
    const offset=Math.floor(i/columns)*(columns===3?84:42);
    return [(i%columns)*106,wrapY+(flip?84-offset:offset),98,32];
  });
  return [
    [0,0,320,372],[0,48,320,48],[0,96,width,212],
    [0,growY,width,40],
    [flip?second+8:0,growY+8,first,24],
    [flip?0:first+8,growY,second,40],
    [width-37,growY+8,37,32],
    [0,shrinkY,width,32],
    [flip?width-82:0,shrinkY,82,32],
    [flip?last+8:90,shrinkY,middle,32],
    [flip?0:width-last,shrinkY,last,32],
    [0,wrapY,width,116],...wrapped,
    [0,324,160,48],
  ];
}

await verifyLayout({
  entry:import.meta.url,projectURL:new URL('../../examples/flex/',import.meta.url),
  labels:['방향 바꾸기','원래 방향'],colors,tags,displays,layout,tolerance:0.03,
});
