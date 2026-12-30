import { closeSync, constants, fstatSync, openSync, readFileSync } from 'node:fs';
import {fontName,relativeStyle,styleFile} from './style-assets.mjs';
import {styleRequests} from './style-requests.mjs';
import postcss from 'postcss';
import { importedStyles } from './graph-import.mjs';
import { hasLocalPng } from './graph-background.mjs';
import { Diagnostic, demand } from './common.mjs';

// 단일 TrueType의 Windows 유니코드 이름만 읽는다. 실제 등록은 모바일 텍스트 엔진에서 확인한다.
function matches(bytes,family) {
  if (bytes.length<12 || bytes.readUInt32BE(0)!==0x10000) return false;
  const count=bytes.readUInt16BE(4);
  if (12+16*count>bytes.length) return false;
  const tables=new Map();
  for (let i=0;i<count;i++) {
    const p=12+16*i;
    const name=bytes.toString('latin1',p,p+4),start=bytes.readUInt32BE(p+8),size=bytes.readUInt32BE(p+12);
    if (tables.has(name) || start<12+16*count || start+size>bytes.length) return false;
    tables.set(name,bytes.subarray(start,start+size));
  }
  if (!['glyf','loca','head','hhea','hmtx','maxp','cmap','name'].every(name=>tables.get(name)?.length)) return false;
  const table=tables.get('name');
  if (table.length<6) return false;
  const n=table.readUInt16BE(2),strings=table.readUInt16BE(4);
  if (strings<6+12*n || strings>table.length) return false;
  const expected=Buffer.from(family,'utf16le').swap16();
  let found=false;
  for (let i=0;i<n;i++) {
    const p=6+12*i;
    const start=strings+table.readUInt16BE(p+10),size=table.readUInt16BE(p+8);
    if (start+size>table.length) return false;
    if (table.readUInt16BE(p)===3 && [1,10].includes(table.readUInt16BE(p+2)) &&
        [1,16].includes(table.readUInt16BE(p+6)) && table.subarray(start,start+size).equals(expected)) found=true;
  }
  return found;
}

function readFont(root,name,family,location) {
  let fd;
  try {
    fd=openSync(styleFile(root,name),constants.O_RDONLY|constants.O_NOFOLLOW|constants.O_NONBLOCK);
    const stat=fstatSync(fd);
    if (stat.isFile() && stat.size<=1048576) {
      const bytes=readFileSync(fd);
      if (bytes.length===stat.size && matches(bytes,family)) return bytes;
    }
  } catch {} finally { if (fd!==undefined) closeSync(fd); }
  throw new Diagnostic('BUILD','1 MiB 이하의 프로젝트 TTF 파일과 실제 글꼴 이름을 확인하세요.',{...location,asset:name});
}

// CSS 공백만 건너뛴다. 서명과 내부 이름을 확인하는 TTF만 형식 힌트를 생략할 수 있다.
const srcPattern=new RegExp(String.raw`^[uU][rR][lL]\([\t\n\f\r ]*(['"]?)(${fontName})\1[\t\n\f\r ]*\)`+
  String.raw`(?:[\t\n\f\r ]+[fF][oO][rR][mM][aA][tT]\([\t\n\f\r ]*(['"]?)truetype\3[\t\n\f\r ]*\))?$`);

function extractFont(root,sheet,file,allowImports=false) {
  let font,range,request;
  const check=value=>demand(value,'BUILD','문서 그래프에는 최상위 @font-face 하나와 직접 지정한 로컬 TTF만 사용할 수 있습니다.',{file});
  sheet.walkAtRules(rule=>{
    if (allowImports && rule.name==='import') return;
    // PostCSS는 이스케이프 직전에서 이름과 나머지 인자를 분리하기도 한다.
    check(!rule.name.includes('\\') && !rule.params.startsWith('\\') && rule.name.toLowerCase()!=='import');
    if (rule.name.toLowerCase()!=='font-face') return;
    check(!font && rule.parent===sheet && !rule.params && rule.nodes?.length===2 &&
      rule.nodes.every(n=>n.type==='decl' && !n.important));
    const values=Object.fromEntries(rule.nodes.map(n=>[n.prop.toLowerCase(),n.value]));
    const family=/^(["'])([A-Za-z][A-Za-z0-9 ]{0,63})\1$/.exec(values['font-family'])?.[2];
    const src=rule.nodes.find(n=>n.prop.toLowerCase()==='src');
    check(family && family.trim()===family && !family.includes('  ') && src);
    const start=src.source.start.offset+src.prop.length+src.raws.between.length;
    const lines=src.source.input.css.slice(0,start).split(/\r\n?|\n/);
    const location={file,line:lines.length,column:lines.at(-1).length+1};
    const address=srcPattern.exec(src.raws.value?.raw??src.value)?.[2];
    const name=address && relativeStyle(file,address);
    demand(name,'BUILD','글꼴의 로컬 TTF 주소와 형식 힌트를 확인하세요.',location);
    const id='spinon:///fonts/'+Buffer.from(family).toString('hex')+'.ttf';
    font={id,name,bytes:readFont(root,name,family,location)};
    request={offset:start,address};
    range=rule.source;
    // 모바일에서 외부 글꼴 요청이 발생하지 않도록 참조를 그래프로 옮긴다.
    rule.replaceWith(postcss.comment({text:id}));
  });
  return font && {font,range,...request};
}

export function graphStyle(root,css,generated,png,web=false,trace) {
  if (!css) return {css};
  if (/@import/i.test(css) || hasLocalPng(css)) {
    return importedStyles(root,css,(sheet,file)=>extractFont(root,sheet,file,true),generated,png,web,trace);
  }
  let sheet;
  try { sheet=postcss.parse(css,{from:'App.css'}); }
  catch { throw new Diagnostic('BUILD','문서 그래프의 App.css를 해석할 수 없습니다.'); }
  const request=styleRequests(trace,'app.css','App.css',css,undefined,web);
  const face=extractFont(root,sheet,'App.css');
  const font=face?.font;
  if(font)request?.(face.offset,'url',face.address,{kind:'font',file:font.name,resourceId:web?font.name:font.id});
  const body=font?sheet.toString():css;
  demand(!/\\|(?:url|image-set|image|src)\s*\(/i.test(body),'BUILD',
    '그래프에 연결되지 않은 스타일 URL과 이스케이프는 지원하지 않습니다.',{file:'App.css'});
  return font ? {css:body,font} : {css};
}
