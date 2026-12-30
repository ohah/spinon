import {pngName,relativeStyle,styleFile} from './style-assets.mjs';

// 선언의 따옴표와 주석을 건너뛴 실제 url()만 바꾼다. 허용한 상대 경로 외의 주소는
// 상위 검사에 그대로 남아 있으므로 지원 범위를 벗어난 표기는 거절된다.
// CSS 함수명에만 대소문자 구분을 없앤다. 파일명과 확장자는 소문자를 유지한다.
const local=new RegExp(String.raw`[uU][rR][lL]\([\t\n\r\f ]*(['"]?)(${pngName})\1[\t\n\r\f ]*\)`);
const token=new RegExp([/\/\*[\s\S]*?\*\//.source,local.source,/"[^"]*"|'[^']*'/.source].join('|'),'g');

export function hasLocalPng(source) {
  return local.test(source);
}

export function maskLocalPng(source) {
  return source.replace(token,(text,quote,name)=>name?text.replace(/[^\r\n\f]/g,' '):text);
}

export function backgroundUrls(directory,source,sheet,png,fail,file,request,web) {
  const pictures=new Map(),edits=[];
  sheet.walkDecls(/^background(?:-image)?$/i,decl=>{
    const {start,end}=decl.source;
    const raw=source.slice(start.offset,end.offset);
    for (const match of raw.matchAll(token)) {
      if (!match[2]) continue;
      const name=relativeStyle(file,match[2]);
      const offset=start.offset+match.index;
      if (/[\w#\u0080-\uffff-]/.test(raw[match.index-1])) fail('PNG의 url() 앞에 함수 이름을 붙일 수 없습니다.',offset);
      let image=pictures.get(name);
      if (!image) {
        try {
          const id=png.register(styleFile(directory,name),true);
          image={id,name,bytes:png.files.get(id)};
          pictures.set(name,image);
        } catch {
          fail('프로젝트의 일반 PNG 파일과 서명, 크기 및 전체 한도를 확인하세요.',offset);
        }
      }
      request?.(offset,'url',match[2],{kind:'image',file:name,resourceId:web?name:image.id});
      edits.push({start:offset,end:offset+match[0].length,replacement:'url("'+image.id+'")'});
    }
  });
  return {pictures:[...pictures.values()],edits};
}
