import { useSyncExternalStore } from 'react';
import { createBrowserRouter, createMemoryRouter } from '@spinon/router';

const routes = ['/', '/feed', '/feed/42', '/missing'];
const router = typeof window === 'undefined'
  ? createMemoryRouter({routes, links:{notFound:'/missing'}})
  : createBrowserRouter({routes});
const keys = new Map();
function visit(location) {
  if (!keys.has(location.key)) keys.set(location.key,keys.size+1);
}
visit(router.current());
router.subscribe(visit);

export default function App() {
  const route = useSyncExternalStore(router.subscribe,router.current);
  const titles = {'/':'홈','/feed':'목록','/feed/42':'상세 42','/missing':'경로 없음'};
  return <div className="page">
    <p>링크 기록</p>
    <p>{titles[route.pathname]}</p>
    <p className="path">{route.href}</p>
    <p className="path">{'방문 ' + keys.get(route.key)}</p>
    {router.canBack() && <button data-spinon-back="true" onClick={()=>router.back()}>이전 화면</button>}
  </div>;
}
