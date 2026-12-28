import {constants,openSync,closeSync,fstatSync,readSync} from 'node:fs';
import {basename} from 'node:path';
import {createHash} from 'node:crypto';
import postcss from 'postcss';
import {Diagnostic,demand} from './common.mjs';
import {specificity} from './css-rules.mjs';

const limit=1048576;
const block='RuntimeBlockPositioningV1',root='RuntimeRootHtmlTextPaintV1';

function input(file){
  try {
    const fd=openSync(file,constants.O_RDONLY|constants.O_NOFOLLOW|constants.O_NONBLOCK);
    try {
      const stat=fstatSync(fd);
      demand(stat.isFile()&&stat.size<=limit,'PROJECT','1 MiB 이하의 일반 CSS 파일을 지정하세요.');
      const bytes=Buffer.alloc(stat.size+1);
      let offset=0;
      while(offset<bytes.length){
        const n=readSync(fd,bytes,offset,bytes.length-offset,null);
        if(!n) break;
        offset+=n;
      }
      demand(offset===stat.size,'PROJECT','읽는 도중 CSS 파일 크기가 달라졌습니다.');
      const data=bytes.subarray(0,offset);
      const css=new TextDecoder('utf-8',{fatal:true}).decode(data);
      demand(!css.includes('\0'),'PROJECT','CSS 파일에 NUL을 사용할 수 없습니다.');
      return {css,sourceSha256:createHash('sha256').update(data).digest('hex')};
    } finally {closeSync(fd);}
  } catch(error){
    if(error instanceof Diagnostic) throw error;
    throw new Diagnostic('PROJECT','일반 UTF-8 CSS 파일을 읽을 수 없습니다.');
  }
}

// 작성한 위치 지정 선언을 검사한다. 선택자 일치나 최종 계단식 결과를 추정하지 않는다.
export function checkCss({file,platform,profile}){
  demand(file&&['web','android','ios'].includes(platform),'USAGE','--file과 --platform을 지정하세요.');
  profile??=platform==='web'?'browser':root;
  demand(platform==='web'?profile==='browser':[root,block].includes(profile),
    'USAGE','웹은 browser, 모바일은 RuntimeRootHtmlTextPaintV1 또는 RuntimeBlockPositioningV1을 지정하세요.');
  const {css,sourceSha256}=input(file);
  const diagnostics=[];
  const result={platform,profile,file:basename(file),sourceSha256,declarations:0,positions:0,diagnostics};
  const issue=(id,{line,column},message,extra={})=>{
    demand(diagnostics.length<256,'BUILD','CSS 진단이 256개를 넘었습니다.',{...result,truncated:true});
    diagnostics.push({id,severity:'error',file:result.file,line,column,message,...extra});
  };
  let sheet;
  try {sheet=postcss.parse(css,{from:undefined});}
  catch(error){
    if(error.name!=='CssSyntaxError') throw error;
    issue('CSS_SYNTAX',error,'스타일 규칙이나 선언의 구문을 확인하세요.');
  }
  const declaration=node=>{
    const where=node.source.start;
    if(node.type==='comment')return;
    if(node.type!=='decl'){
      issue('CSS_STRUCTURE',where,'중첩 규칙과 at-rule은 이 검사 범위를 벗어납니다.');
      return;
    }
    result.declarations++;
    const property=node.prop.toLowerCase();
    if(property.startsWith('--'))return;
    if(node.raws.before?.endsWith('*')||node.raws.before?.endsWith('_')||property.includes('\\')){
      issue('CSS_PROPERTY',where,'속성 이름의 이스케이프 또는 비표준 접두어는 검사할 수 없습니다.');
      return;
    }
    if(property!=='position')return;
    result.positions++;
    const value=node.value.trim().toLowerCase();
    if(!['static','relative','absolute','fixed','sticky'].includes(value)){
      issue('CSS_POSITION_UNKNOWN',where,'직접 지정한 위치 키워드만 검사할 수 있습니다.',{property});
    } else if(value==='sticky'&&profile===block){
      issue('CSS_POSITION_UNSUPPORTED',where,'이 블록 배치 프로필은 스크롤에 따른 sticky 위치를 계산하지 않습니다.',{property,value});
    }
  };
  let mode;
  for(const node of sheet?.nodes??[]){
    if(node.type==='comment')continue;
    const type=node.type==='decl'?'declarations':'stylesheet';
    if(mode&&mode!==type)issue('CSS_STRUCTURE',node.source.start,'선언 목록과 스타일 규칙을 한 파일에 섞을 수 없습니다.');
    mode=type;
    if(node.type==='rule'){
      if(specificity(node.raws.selector?.raw??node.selector)===null)
        issue('CSS_SELECTOR',node.source.start,'잘못된 선택자이거나 검사 가능한 선택자 범위를 벗어납니다.');
      for(const child of node.nodes)declaration(child);
    }else declaration(node);
  }
  demand(!diagnostics.length,'BUILD','CSS 검사에서 오류를 발견했습니다.',result);
  return result;
}
