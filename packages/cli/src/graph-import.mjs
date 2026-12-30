import { closeSync, constants, fstatSync, openSync, readFileSync } from 'node:fs';
import {cssName,relativeStyle,styleFile,styleId,validStyle} from './style-assets.mjs';
import {styleRequests} from './style-requests.mjs';
import {backgroundUrls} from './graph-background.mjs';
import {pngModules} from './graph-png.mjs';
import postcss from 'postcss';
import { Diagnostic, demand } from './common.mjs';

const limit=1048576;
const head=/^([\t\n\f\r ]*)@import[\t\n\f\r ]+/;
const quoted=new RegExp(String.raw`^((['"])(${cssName})\2)[\t\n\f\r ]*;`);
const url=new RegExp(String.raw`^([uU][rR][lL]\([\t\n\f\r ]*(['"]?)(${cssName})\2[\t\n\f\r ]*\))[\t\n\f\r ]*;`);

function nextImport(body) {
  const start=head.exec(body);
  if (!start) return;
  const rest=body.slice(start[0].length);
  const address=quoted.exec(rest)??url.exec(rest);
  if (!address) return;
  return {leading:start[1],addressOffset:start[0].length,params:address[1],child:address[3],length:start[0].length+address[0].length};
}
export const unsupportedStyleIndex=source=>source.search(/@|\\|(?:url|image-set|image|src)\s*\(/i);
export function readStylesheet(directory,file,available) {
  let fd;
  try {
    fd=openSync(styleFile(directory,file),constants.O_RDONLY|constants.O_NOFOLLOW|constants.O_NONBLOCK);
    const stat=fstatSync(fd);
    if (stat.isFile() && stat.size>0 && stat.size<=available) {
      const bytes=readFileSync(fd);
      if (bytes.length===stat.size) return new TextDecoder('utf-8',{fatal:true}).decode(bytes);
    }
  } catch {} finally { if (fd!==undefined) closeSync(fd); }
  throw new Diagnostic('BUILD','프로젝트 안의 UTF-8 스타일 파일과 전체 1 MiB 한도를 확인하세요.',{file});
}

// 웹은 원문을 로드하고 모바일은 같은 순서의 그래프 참조를 검증한 후 결합한다.
export function importedStyles(directory,css,extractFont,generated,png=pngModules(directory),web=false,trace) {
  const sheets=new Map(),styleSources=[];
  let remaining=limit,webBytes=0,mobileBytes=0,font;
  function visit(id,source,file=id==='app.css'?'App.css':id,generatedSheet) {
    if (file.includes('/')) styleSources.push({file,resourceId:id});
    const position=offset=>{
      const locations=generatedSheet?.urlLocations;
      const span=locations?.spans.find(s=>s.start<=offset && offset<s.end);
      const raw=span?locations.source.slice(0,span.original+offset-span.start):source.slice(0,offset);
      const prefix=raw.split(/\r\n?|\n/);
      return {file,line:prefix.length,column:prefix.at(-1).length+1};
    };
    const fail=(message,offset=0)=>{
      throw new Diagnostic('BUILD',message,position(offset));
    };
    const size=Buffer.byteLength(source);
    remaining-=generatedSheet?.originalBytes || size;
    webBytes+=size;
    if (!source || remaining<0 || webBytes>limit || /<\/style|\0/i.test(source)) fail('빈 파일과 스타일 종료 태그, NUL, 전체 1 MiB 초과는 허용하지 않습니다.');
    const request=styleRequests(trace,id,file,source,generatedSheet,web);
    const imports=[],params=[],prefix=[];
    sheets.set(id,{source,imports});
    let body=source,match;
    while ((match=nextImport(body))) {
      const {leading}=match;
      const at=source.length-body.length+leading.length;
      const path=relativeStyle(file,match.child);
      if (!validStyle(path)) fail('프로젝트 안의 스타일 파일 경로를 확인하세요.',at);
      const child=styleId(path,web);
      if (sheets.has(child) || sheets.size===32) fail('중복 또는 순환 참조와 스타일 32개 한도를 확인하세요.',at);
      params.push(match.params);
      prefix.push(leading+'@import "./'+child+'";');
      imports.push(child);
      const linked=id==='app.css' && generated?.get(child);
      const original=linked?.file??path;
      let text;
      try { text=linked?.source??readStylesheet(directory,original,remaining); }
      catch (error) {
        // 읽지 못한 대상 파일과 가져오기를 작성한 파일의 위치를 각각 유지한다.
        if (error instanceof Diagnostic) error.details.importer=position(at);
        throw error;
      }
      request?.(source.length-body.length+match.addressOffset,'import',match.child,
        {kind:'stylesheet',file:original,resourceId:child});
      visit(child,text,original,linked);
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
    const {edits,pictures}=backgroundUrls(directory,source,sheet,png,fail,file,request,web);
    const face=extractFont(sheet,file);
    if (face) {
      const {start,end}=face.range;
      if (font) fail('스타일 전체에 하나의 로컬 글꼴만 선언할 수 있습니다.',start.offset);
      if (start.offset<offset) fail('글꼴 선언은 가져오기 뒤에 두세요.',start.offset);
      font={...face.font,owner:id};
      request?.(face.offset,'url',face.address,{kind:'font',file:font.name,resourceId:web?font.name:font.id});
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
  return {css:sheets.get('app.css').source,sheets,...(font && {font}),...(styleSources.length && {styleSources})};
}
