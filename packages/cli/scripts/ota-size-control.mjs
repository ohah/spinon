// 같은 서명과 객체를 원본 전송 형식으로 바꾸고, 제한을 낮추지 않은 설치기로도 확인한다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {gunzipSync} from 'node:zlib';
import {root} from '../src/common.mjs';
import {digest} from '../src/graph-files.mjs';

export const appLimit=128*1024;

export function sizeControl(dir,packet,expected){
  assert.equal(packet.subarray(0,4).toString(),'SPU1');
  const field=8+packet.readUInt32BE(4)+64;
  const header=field+4+packet.readUInt32BE(field);
  let offset=header;
  const pieces=[packet.subarray(0,offset)];
  while(offset<packet.length){
    const mode=packet[offset];
    const n=packet.readUInt32BE(offset+1);
    offset+=5;
    assert.ok((mode===0||mode===1)&&offset+n<=packet.length);
    const payload=packet.subarray(offset,offset+n);
    const raw=mode?gunzipSync(payload,{maxOutputLength:64*1024*1024}):payload;
    const prefix=Buffer.alloc(5);
    prefix.writeUInt32BE(raw.length,1);
    pieces.push(prefix,raw);
    offset+=n;
  }
  const large=Buffer.concat(pieces);
  assert.ok(packet.length<=appLimit && large.length>appLimit);
  assert.equal(expected.wireBytes,packet.length);
  assert.ok(expected.gzipObjects>0);
  const check=join(dir,'control');
  const unpack=JSON.parse(execFileSync('cargo',['run','--quiet','--locked','-p','spinon-ota',
    '--features','local-publisher','--bin','spinon-publish','--','unpack-stdin','30000',
    join(dir,'policy.json'),join(dir,'A'),check],{input:large,cwd:root,encoding:'utf8'}));
  assert.deepEqual(unpack,{ok:true,data:{...expected,gzipObjects:0,wireBytes:large.length}});
  for(const name of ['manifest.json','release.json','release.sig']){
    assert.deepEqual(readFileSync(join(dir,'B',name)),readFileSync(join(check,name)));
  }
  return {large,report:{limit:appLimit,header,normal:expected,raw:unpack.data,
    encodedDigest:digest(packet),rawDigest:digest(large)}};
}
