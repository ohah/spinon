import {crc32,deflateSync} from 'node:zlib';

function uint(value){
  const bytes=Buffer.alloc(4);
  bytes.writeUInt32BE(value);
  return bytes;
}

function chunk(type,data){
  const payload=Buffer.concat([Buffer.from(type),data]);
  return Buffer.concat([uint(data.length),payload,uint(crc32(payload))]);
}

// 외부 그림이나 제품 디코더를 사용하지 않고 단일 색의 기준 파일을 만든다.
export function picture(width,height,color,{broken=false,extra=false,raw=false,filter=0,extraRows=0,split=false}={}){
  const header=Buffer.concat([uint(width),uint(height),Buffer.from([8,color.length===4?6:2,0,0,0])]);
  const row=Buffer.concat([Buffer.from([filter]),Buffer.alloc(width*color.length,Buffer.from(color))]);
  const pixels=Buffer.concat(Array(height+extraRows).fill(row));
  const data=broken?Buffer.from('broken'):deflateSync(pixels,{level:raw?0:6});
  return Buffer.concat([Buffer.from('89504e470d0a1a0a','hex'),chunk('IHDR',header),
    ...(extra?[chunk('tEXt',Buffer.from('tag\0title'))]:[]),...(split?[chunk('IDAT',data.subarray(0,3)),chunk('IDAT',data.subarray(3))]:[chunk('IDAT',data)]),chunk('IEND',Buffer.alloc(0))]);
}
