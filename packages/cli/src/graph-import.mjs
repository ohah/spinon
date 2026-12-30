import { closeSync, constants, fstatSync, openSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import {backgroundUrls} from './graph-background.mjs';
import {pngModules} from './graph-png.mjs';
import postcss from 'postcss';
import { Diagnostic, demand } from './common.mjs';

const limit=1048576;
const head=/^([\t\n\f\r ]*)@import[\t\n\f\r ]+/;
const quoted=/^((['"])(?:\.\/)?([a-z0-9_-]{1,64}\.css)\2)[\t\n\f\r ]*;/;
const url=/^([uU][rR][lL]\([\t\n\f\r ]*(['"]?)(?:\.\/)?([a-z0-9_-]{1,64}\.css)\2[\t\n\f\r ]*\))[\t\n\f\r ]*;/;

function nextImport(body) {
  const start=head.exec(body);
  if (!start) return;
  const rest=body.slice(start[0].length);
  const address=quoted.exec(rest)??url.exec(rest);
  if (!address) return;
  return {leading:start[1],params:address[1],child:address[3],length:start[0].length+address[0].length};
}
export const unsupportedStyleIndex=source=>source.search(/@|\\|(?:url|image-set|image|src)\s*\(/i);
export function readStylesheet(directory,file,available) {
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
export function importedStyles(directory,css,extractFont,generated,png=pngModules(directory)) {
  const sheets=new Map();
  let remaining=limit,webBytes=0,mobileBytes=0,font;
  function visit(id,source,file=id==='app.css'?'App.css':id,generatedSheet) {
    const fail=(message,offset=0)=>{
      const locations=generatedSheet?.urlLocations;
      const span=locations?.spans.find(s=>s.start<=offset && offset<s.end);
      const raw=span?locations.source.slice(0,span.original+offset-span.start):source.slice(0,offset);
      const prefix=raw.split(/\r\n?|\n/);
      throw new Diagnostic('BUILD',message,{file,line:prefix.length,column:prefix.at(-1).length+1});
    };
    const size=Buffer.byteLength(source);
    remaining-=generatedSheet?.originalBytes || size;
    webBytes+=size;
    if (!source || remaining<0 || webBytes>limit || /<\/style|\0/i.test(source)) fail('빈 파일과 스타일 종료 태그, NUL, 전체 1 MiB 초과는 허용하지 않습니다.');
    const imports=[],params=[],prefix=[];
    sheets.set(id,{source,imports});
    let body=source,match;
    while ((match=nextImport(body))) {
      const {child,leading}=match;
      if (sheets.has(child) || sheets.size===32) fail('중복 또는 순환 참조와 스타일 32개 한도를 확인하세요.',source.length-body.length+leading.length);
      params.push(match.params);
      prefix.push(leading+'@import "./'+child+'";');
      imports.push(child);
      const linked=id==='app.css' && generated?.get(child);
      if (linked) visit(child,linked.source,linked.file,linked);
      else visit(child,readStylesheet(directory,child,remaining));
      body=body.slice(match.length);
    }
    let sheet;
    try { sheet=postcss.parse(source,{from:file}); }
    catch (error) {throw new Diagnostic('BUILD','가져온 스타일 문법을 확인하세요.',{file,line:error.line,column:error.column});}
    const offset=source.length-body.length;
    const validate=(start,end)=>{
      const bad=unsupportedStyleIndex(source.slice(start,end));
      if (bad>=0) fail('가져오기, 로컬 글꼴과 배경 PNG 외의 지시문과 URL은 지원하지 않습니다.',start+bad);
    };
    const {edits,pictures}=backgroundUrls(directory,source,sheet,png,fail);
    const face=extractFont(sheet,file);
    if (face) {
      const {start,end}=face.range;
      if (font) fail('스타일 전체에 하나의 로컬 글꼴만 선언할 수 있습니다.',start.offset);
      if (start.offset<offset) fail('글꼴 선언은 가져오기 뒤에 두세요.',start.offset);
      font={...face.font,owner:id};
      edits.push({start:start.offset,end:end.offset,replacement:'/* '+font.id+' */'});
    }
    let cursor=offset;
    // 위치와 URL 편집은 끝까지 원문 기준이다. 모바일 객체에만 기존의 지시문을 쓴다.
    const prelude=prefix.join('');
    const parts=[prelude];
    for (const {start,end,replacement} of edits.sort((a,b)=>a.start-b.start)) {
      if (start<cursor) fail('스타일의 자원 선언 범위가 겹칩니다.',start);
      validate(cursor,start);
      parts.push(source.slice(cursor,start),replacement);
      cursor=end;
    }
    validate(cursor);
    if (edits.length || prelude!==source.slice(0,offset)) {
      parts.push(source.slice(cursor));
      sheets.set(id,{source:parts.join(''),imports,webSource:source,...(pictures.length && {pictures})});
    }
    mobileBytes+=Buffer.byteLength(sheets.get(id).source);
    if (mobileBytes>limit) fail('변환된 스타일이 전체 1 MiB 한도를 넘었습니다.');
    const rules=sheet.nodes.filter(node=>node.type==='atrule');
    demand(rules.length===imports.length && rules.every((rule,i)=>rule.name==='import' &&
      rule.params===params[i]),'BUILD','스타일 참조 순서를 확인하세요.',{file});
  }
  visit('app.css',css);
  if (font) {
    const marker='/* '+font.id+' */';
    for (const [name,{source}] of sheets) {
      demand(source.split(marker).length===(font.owner===name?2:1),'BUILD',
        '글꼴의 선언 위치가 중복되었습니다.',{file:name==='app.css'?'App.css':name});
    }
  }
  return {css:sheets.get('app.css').source,sheets,...(font && {font})};
}
