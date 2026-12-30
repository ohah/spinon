// 이 모듈은 빌드할 때가 아니라 브라우저에서 실행된다. 한 세대의 JS 청크가
// 공유하는 모듈 캐시를 사용해 동시 요청과 이미 적용한 스타일을 구분한다.
const links=new Map();

function stylesheet(name) {
  const previous=links.get(name);
  if (previous?.ready) return previous.ready;
  const link=document.createElement('link');
  link.rel='stylesheet';
  link.href=new URL(name,import.meta.url).href;
  // 한 묶음의 나머지 요청이 실패해도 불완전한 스타일을 보이지 않는다.
  link.media='not all';
  const entry={link};
  entry.ready=new Promise((resolve,reject)=>{
    link.onload=()=>resolve(link);
    link.onerror=()=>{
      entry.ready=null;
      reject(new Error('지연 스타일을 읽지 못했습니다. '+name));
    };
  });
  links.set(name,entry);
  // 실패한 첫 파일을 마지막에 추가하면 재시도 때 선언 우선순위가 뒤집힌다.
  if (previous) previous.link.replaceWith(link);
  else document.head.append(link);
  return entry.ready;
}

export async function loadStyles(names) {
  const styles=await Promise.all(names.map(stylesheet));
  for (const link of styles) if (link.media!=='all') link.media='all';
}
