import { closeSync, constants, fstatSync, openSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import postcss from 'postcss';
import { Diagnostic, demand } from './common.mjs';

const limit=1048576;
const head=/^[\t\n\f\r ]*@import "\.\/([a-z0-9_-]{1,64}\.css)";/;
function read(directory,file,available) {
  let fd;
  try {
    fd=openSync(join(directory,file),constants.O_RDONLY|constants.O_NOFOLLOW|constants.O_NONBLOCK);
    const stat=fstatSync(fd);
    if (stat.isFile() && stat.size>0 && stat.size<=available) {
      const bytes=readFileSync(fd);
      if (bytes.length===stat.size) return new TextDecoder('utf-8',{fatal:true}).decode(bytes);
    }
  } catch {} finally { if (fd!==undefined) closeSync(fd); }
  throw new Diagnostic('BUILD','같은 폴더의 UTF-8 스타일 파일과 전체 1 MiB 한도를 확인하세요.',{file});
}

// 웹은 원문을 로드하고 모바일은 같은 순서의 그래프 참조를 검증한 후 결합한다.
export function importedStyles(directory,css) {
  const sheets=new Map();
  let remaining=limit;
  function visit(id,source) {
    const file=id==='app.css'?'App.css':id;
    const fail=(message,offset=0)=>{
      const prefix=source.slice(0,offset).split(/\r\n?|\n/);
      throw new Diagnostic('BUILD',message,{file,line:prefix.length,column:prefix.at(-1).length+1});
    };
    remaining-=Buffer.byteLength(source);
    if (!source || remaining<0 || /<\/style|\0/i.test(source)) fail('빈 파일과 스타일 종료 태그, NUL, 전체 1 MiB 초과는 허용하지 않습니다.');
    const imports=[];
    sheets.set(id,{source,imports});
    let body=source,match;
    while ((match=head.exec(body))) {
      const child=match[1];
      if (sheets.has(child) || sheets.size===32) fail('중복 또는 순환 참조와 스타일 32개 한도를 확인하세요.',source.length-body.length+match[0].indexOf('@'));
      imports.push(child);
      visit(child,read(directory,child,remaining));
      body=body.slice(match[0].length);
    }
    const bad=body.search(/@|\\|(?:url|image-set|image|src)\s*\(/i);
    if (bad>=0) fail('스타일 맨 앞의 @import "./name.css";와 외부 자원을 쓰지 않는 일반 규칙만 지원합니다.',source.length-body.length+bad);
    let sheet;
    try { sheet=postcss.parse(source,{from:file}); }
    catch (error) {throw new Diagnostic('BUILD','가져온 스타일 문법을 확인하세요.',{file,line:error.line,column:error.column});}
    const rules=sheet.nodes.filter(node=>node.type==='atrule');
    demand(rules.length===imports.length && rules.every((rule,i)=>rule.name==='import' &&
      rule.params==='"./'+imports[i]+'"'),'BUILD','스타일 참조 순서를 확인하세요.',{file});
  }
  visit('app.css',css);
  return {css,sheets};
}
