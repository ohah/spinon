// 한 버전의 문서를 새 디렉터리에 만든다. 기존 배포 폴더나 다른 버전은 수정하지 않는다.
import {noticeSnapshot, verifyNotices, writeNotices} from './notices.mjs';
import {createHash} from 'node:crypto';
import {spawnSync} from 'node:child_process';
import {mkdirSync,readFileSync,readdirSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';

export const version='0.1.0-draft';
export const base='/spinon/versions/'+version+'/';
const root=fileURLToPath(new URL('../../',import.meta.url));
const digest=bytes=>createHash('sha256').update(bytes).digest('hex');

export function prepare(args){
  if(args.length!==2||args[0]!=='--out'||!args[1].trim()||args[1].startsWith('-'))
    throw Error('docs:version --out <새 출력 폴더>');
  const out=resolve(args[1]);
  mkdirSync(out,{mode:0o700});
  const site=join(out,base.slice(1));
  mkdirSync(site,{recursive:true});
  return {out,site};
}

// public 아래의 독립 HTML은 Rspress 링크 변환을 거치지 않는다.
// 로드맵의 스크립트에서 생성하는 링크에도 똑같은 기준 경로를 사용한다.
export function standalone(name,html){
  const linked=html.replaceAll(/(\b(?:href|src)=["'])\/spinon\//g,'$1'+base);
  if(name!=='roadmap.html')return linked;
  const from="const statusUrl = 'https://api.github.com/repos/ohah/spinon/contents/spec/STATUS.md?ref=main';";
  if(linked.split(from).length!==2)throw Error('로드맵 상태 입력을 한 곳에서 찾을 수 없습니다.');
  return linked.replaceAll(/<link [^>]*href="https:\/\/fonts\.(?:googleapis|gstatic)\.com[^"]*"[^>]*>/g,'')
    .replace(from,"const statusUrl = './status.json?ref="+version+"';")
    .replace('공식 상태 동기화 완료 ·',version+' 저장본 ·')
    .replace('마지막 확인 ', '열어 본 시각 ');
}

function execute(command,args,site){
  const result=spawnSync(command,args,{cwd:root,stdio:'inherit',env:{
    ...process.env,SPINON_DOC_BASE:base,SPINON_DOC_OUT_DIR:site,SPINON_NOTICE_BASE:base,
  }});
  if(result.error)throw result.error;
  if(result.status!==0)throw Error('문서 실행 실패 '+args.join(' '));
}

export function build(args){
  const {out,site}=prepare(args);
  const status=join(root,'spec/STATUS.md');
  const bytes=readFileSync(status);
  const notices=noticeSnapshot(root,version);
  execute('bun',['run','docs:build'],site);
  if(!bytes.equals(readFileSync(status)))throw Error('빌드 중 상태 대장이 변경됐습니다.');
  for(const name of readdirSync(join(root,'spec/public'))){
    if(!name.endsWith('.html'))continue;
    const file=join(site,name);
    writeFileSync(file,standalone(name,readFileSync(file,'utf8')));
  }
  const write=(file,data)=>writeFileSync(file,data+'\n',{flag:'wx'});
  write(join(site,'status.json'),JSON.stringify({content:bytes.toString('base64')}));
  writeNotices(site,notices);
  execute(process.execPath,['packages/docs/check-site.mjs'],site);
  verifyNotices(site,noticeSnapshot(root,version));
  const index=join(out,'spinon');
  write(join(index,'versions.json'),JSON.stringify({
    versions:[{version,base,stage:'draft',statusSha256:digest(bytes),
      noticesSha256:digest(notices.get('index.json'))}],
  },null,2));
  // 검사를 통과한 경우에만 시작 페이지를 노출한다.
  write(join(index,'index.html'),[
    '<!doctype html><html lang="ko"><meta charset="utf-8">',
    '<meta name="viewport" content="width=device-width,initial-scale=1">',
    '<title>스피논 문서 버전</title>',
    '<link rel="icon" href="'+base+'icon.svg">',
    '<style>body{font:1.1rem/1.65 system-ui;color:#182535;max-width:42rem;padding:6vw;margin:auto}a{color:#084fb1}small{color:#546174}</style>',
    '<main><h1>스피논 문서 버전</h1>',
    '<p><a href="'+base+'versions.html">'+version+' 문서 열기</a></p>',
    '<p><a href="'+base+'roadmap.html">저장된 로드맵 보기</a></p>',
    '<p><a href="'+base+'notices/index.json">보관한 고지 원문 목록과 해시</a></p>',
    '<p><small>출시 전 초안입니다. 공식 지원 범위는 버전별 API 목록에서 확인하세요.</small></p></main></html>',
  ].join('\n'));
  console.log(JSON.stringify({site,version,base,statusSha256:digest(bytes)}));
}

if(import.meta.main){
  try{build(process.argv.slice(2));}
  catch(error){console.error(error.message);process.exitCode=1;}
}
