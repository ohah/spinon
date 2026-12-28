import { useSyncExternalStore } from 'react';
import { createRoute,createRootRoute,createRouter } from '@tanstack/react-router';
import { createBrowserHistory,createMemoryHistory } from '@tanstack/history';
import { connectTanStackRouter,tanStackSearch } from '@spinon/router';

const mobile=typeof window==='undefined';
const history=mobile?createMemoryHistory():createBrowserHistory();
const root=createRootRoute();
const children=['/','feed','feed/$id','missing'].map(path=>createRoute({
  path,getParentRoute:()=>root,loaderDeps:({search})=>search,
  loader({params,deps,location}) {
    if (path==='/') return '홈';
    if (path==='missing') return '경로 없음';
    if (params.id==='42' && deps.tab==='comments') return '상세 '+params.id;
    if (path==='feed' && deps.q?.join(',')==='1,2' && location.hash==='list') return '목록';
    throw Error('경로 조건 오류');
  },
}));
const router=createRouter({history,routeTree:root.addChildren(children),...tanStackSearch,
  origin:mobile?'https://spinon.invalid':undefined,isServer:false,scrollRestoration:false});
const bridge=connectTanStackRouter(router,{
  routes:['/','/feed','/feed/42','/missing'],links:mobile?{notFound:'/missing'}:undefined,
  onError:()=>console.error('경로 로드 실패'),
});
const keys=new Map();
export default function App() {
  const route=useSyncExternalStore(bridge.subscribe,bridge.current);
  if (!route) return <p>준비 중</p>;
  if (!keys.has(route.key)) keys.set(route.key,keys.size+1);
  return <div className="page">
    <p>링크 기록</p>
    <p>{route.status==='success'?route.data:'로더 오류'}</p>
    <p className="path">{route.href}</p>
    <p className="path">{'방문 '+keys.get(route.key)}</p>
    {route.canBack && <button data-spinon-back="true" onClick={bridge.back}>이전 화면</button>}
    {route.pathname!=='/feed' && <a {...bridge.link('/feed?q=1&q=2#list')}>목록 열기</a>}
  </div>;
}
