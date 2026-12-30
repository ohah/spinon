import { closeSync,constants,fstatSync,openSync,readFileSync,realpathSync } from 'node:fs';
import { relative,isAbsolute,sep } from 'node:path';
import { demand } from './common.mjs';
import { digest } from './graph-files.mjs';

export const prefix='spinon:///images/';
const signature=Buffer.from('89504e470d0a1a0a','hex');

// 주소는 프로젝트 안의 경로로 정한다. 원본 바이트의 해시는 별도 객체 ID에 쓴다.
export function pngModules(root) {
  const files=new Map(),ids=new Map();
  let total=0;
  function register(id,direct=false) {
    demand(/\.png$/i.test(id),'BUILD','PNG 경로에 매개변수나 조각을 붙일 수 없습니다.');
    const file=realpathSync(id);
    if (direct) demand(file===id,'BUILD','스타일의 PNG는 직접 연결해야 합니다.');
    const name=relative(root,file);
    demand(!isAbsolute(name) && !name.startsWith('..'+sep) && !name.split(sep).includes('node_modules')
      && /\.png$/i.test(file),'BUILD','프로젝트 안의 PNG 파일을 지정하세요.');
    const fd=openSync(file,constants.O_RDONLY|constants.O_NOFOLLOW|constants.O_NONBLOCK);
    let data;
    try {
      const stat=fstatSync(fd);
      demand(stat.isFile() && stat.size<=1048576,'BUILD','PNG는 1 MiB 이하 일반 파일이어야 합니다.');
      data=readFileSync(fd);
      demand(data.length===stat.size && data.subarray(0,8).equals(signature),'BUILD','PNG 서명 또는 파일 크기가 잘못되었습니다.');
    } finally { closeSync(fd); }
    const url=prefix+digest(name.split(sep).join('/'))+'.png';
    const old=files.get(url);
    if (!old) {
      total+=data.length;
      demand(total<=8388608 && files.size<1024,'BUILD','PNG 합계 또는 개수 한도 초과입니다.');
      files.set(url,data);
    } else demand(old.equals(data),'BUILD','빌드 도중 PNG가 바뀌었습니다.');
    ids.set(id,url);
    return url;
  }
  const load=id=>'export default '+JSON.stringify(register(id))+';';
  return {files,register,load,idFor:id=>ids.get(id)};
}
