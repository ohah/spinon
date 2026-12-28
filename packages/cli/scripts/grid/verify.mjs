import {verifyLayout} from './verify-layout.mjs';

const colors=[[3,'183d5d'],[5,'359992'],[8,'9b78ca'],[9,'ffd683'],[10,'fb7d59']];
const tags='div p div div div div p div div div div button'.split(' ');
const displays='block block flex block grid block block flex block block block block'.split(' ');

function layout(stage) {
  const wide=[1,2,4].includes(stage);
  const width=stage<2?320:304,gap=stage<2?8:12;
  const remaining=width-48,track=(remaining-64-gap*2)/2;
  const text=wide?24:48,height=text+8+32;
  const second=48+64+gap,third=second+track+gap;
  const band=64+gap+track,y=96+text+8;
  return [
    [0,0,320,160+height],[0,48,320,48],[0,96,width,height],
    [0,96,40,height],[48,96,remaining,height],[48,96,64,text],
    [second,96,wide?2*track+gap:track,text],[48,y,band,32],
    [48,y,32,32],[88,y,band-40,32],[third,wide?y:96,track,wide?32:text],
    [0,112+height,160,48],
  ];
}

function countLines(png,scale,origin,boxes) {
  const [x,y,w,h]=boxes[6];
  let count=0,last=-Infinity;
  for(let row=Math.ceil(y*scale+origin);row<Math.floor((y+h)*scale+origin);row++) {
    for(let col=Math.ceil(x*scale);col<Math.floor((x+w)*scale);col++) {
      const [r,g]=png.getPixel(col,row);
      if(r+g<220) {
        if(row-last-1>=3*scale) count++;
        last=row;
        break;
      }
    }
  }
  return count;
}

await verifyLayout({
  entry:import.meta.url,projectURL:new URL('../../examples/grid/',import.meta.url),
  labels:['두 칸으로','한 칸으로'],colors,tags,displays,layout,countLines,tolerance:0.01,
});
