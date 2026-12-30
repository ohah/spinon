import {demand} from './common.mjs';
import {styleId} from './style-assets.mjs';

// 같은 선언에 URL이 여러 개 있어도 각 주소마다 파일 전체를 다시 읽지 않는다.
function positionAt(source) {
  const lines=[0];
  for(const sep of source.matchAll(/\r\n?|\n/g))lines.push(sep.index+sep[0].length);
  return offset=>{
    let left=0,right=lines.length;
    while(left+1<right){
      const mid=(left+right)>>>1;
      if(lines[mid]<=offset)left=mid;
      else right=mid;
    }
    return {line:left+1,column:offset-lines[left]+1};
  };
}

// app.css 앞에 합성한 가져오기와 CSS Modules의 선택자 치환을 원본 위치에서 제외한다.
export function styleRequests(trace,id,file,source,generated,web) {
  if(!trace)return;
  const skip=id==='app.css'?trace.skip:0;
  if(skip===source.length)return;
  const imports=[];
  trace.styles.push({file,resourceId:id,imports});
  for(const {name,...site} of generated?.compositions??[]){
    imports.push({...site,kind:'composes',target:{kind:'stylesheet',file:name,resourceId:styleId(name,web)}});
  }
  const locations=generated?.urlLocations;
  let position,index=0;
  return (offset,kind,specifier,target)=>{
    if(offset<skip)return;
    if(locations){
      // 배경 선언은 PostCSS가 원본 순서로 방문한다.
      const {spans}=locations;
      while(index<spans.length && offset>=spans[index].end)index++;
      const span=spans[index];
      demand(span && offset>=span.start,'BUILD','CSS Modules 원본 URL 위치가 없습니다.',{file});
      offset=span.original+offset-span.start;
    }
    position??=positionAt(locations?.source??source.slice(skip));
    imports.push({...position(offset-skip),kind,specifier,target});
  };
}
