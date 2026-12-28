import { useLayoutEffect, useSyncExternalStore } from 'react';
import { createBrowserRouter, createMemoryRouter } from '@spinon/router';

const routes = ['/', '/feed', '/feed/42', '/feed/43'];
const list = '/feed?q=1&q=2#list';
const router = typeof window === 'undefined'
  ? createMemoryRouter({ routes, initial: list })
  : createBrowserRouter({ routes });
if (router.current().pathname === '/') router.replace(list);
const first = router.current();

export default function App() {
  const route = useSyncExternalStore(router.subscribe, router.current);
  const back = router.canBack();
  const restored = route.key === first.key && route.href === list &&
    new URLSearchParams(route.search).getAll('q').join(',') === '1,2' && route.hash === '#list';
  const feed = route.pathname === '/feed';
  const title = feed ? (restored ? '처음 목록' : '복원 실패') : '상세 ' + route.pathname.slice(-2);
  const web = typeof window !== 'undefined';
  useLayoutEffect(() => {
    if (web) window.document.title = title;
  }, [title,web]);
  return <div className="page">
    <p id="spinon-screen-title" {...(web ? {role:'heading','aria-level':1} : {})}>{title}</p>
    {feed && <button onClick={() => router.push('/feed/42?tab=comments')}>상세 열기</button>}
    {route.pathname === '/feed/42' &&
      <button onClick={() => router.replace('/feed/43?tab=next')}>상세 교체</button>}
    {back && <button data-spinon-back="true" onClick={() => router.back()}>목록으로</button>}
  </div>;
}
