import {join} from 'node:path';

// 선언의 따옴표와 주석을 건너뛴 실제 url()만 바꾼다. 로컬 파일명 외의 주소는
// 상위 검사에 그대로 남아 있으므로 지원 범위를 벗어난 표기는 거절된다.
// CSS 함수명에만 대소문자 구분을 없앤다. 파일명과 확장자는 소문자를 유지한다.
const local=/[uU][rR][lL]\([\t\n\r\f ]*(['"]?)(?:\.\/)?([a-z0-9_-]{1,64}\.png)\1[\t\n\r\f ]*\)/;
const token=new RegExp([/\/\*[\s\S]*?\*\//.source,local.source,/"[^"]*"|'[^']*'/.source].join('|'),'g');

export function hasLocalPng(source) {
  return local.test(source);
}

export function maskLocalPng(source) {
  return source.replace(token,(text,quote,name)=>name?text.replace(/[^\r\n\f]/g,' '):text);
}

export function backgroundUrls(directory,source,sheet,png,fail) {
  const pictures=new Map(),edits=[];
  sheet.walkDecls(/^background(?:-image)?$/i,decl=>{
    const {start,end}=decl.source;
    const raw=source.slice(start.offset,end.offset);
    for (const match of raw.matchAll(token)) {
      const name=match[2];
      if (!name) continue;
      const offset=start.offset+match.index;
      if (/[\w#\u0080-\uffff-]/.test(raw[match.index-1])) fail('PNG의 url() 앞에 함수 이름을 붙일 수 없습니다.',offset);
      let image=pictures.get(name);
      if (!image) {
        try {
          const id=png.register(join(directory,name),true);
          image={id,name,bytes:png.files.get(id)};
          pictures.set(name,image);
        } catch {
          fail('루트의 일반 PNG 파일과 서명, 크기 및 전체 한도를 확인하세요.',offset);
        }
      }
      edits.push({start:offset,end:offset+match[0].length,replacement:'url("'+image.id+'")'});
    }
  });
  return {pictures:[...pictures.values()],edits};
}
