import {useSyncExternalStore} from 'react';
import {createBrowserRouter, createMemoryRouter} from '@spinon/router';

const list = '/feed?q=1&q=2#list';
const routes = ['/', '/feed', '/feed/42', '/feed/43'];
const router = typeof window === 'undefined'
  ? createMemoryRouter({routes,initial:list})
  : createBrowserRouter({routes});
if (router.current().pathname === '/') router.replace(list);
const first = router.current();
let returned = false;
export default function App() {
  const route = useSyncExternalStore(router.subscribe,router.current);
  if (route.pathname === '/feed/42') {
    return <button onClick={()=>router.replace('/feed/43?tab=next')}>42</button>;
  }
  if (route.pathname === '/feed/43') {
    return <button onClick={()=>{returned=true; router.back();}}>43</button>;
  }
  const params = new URLSearchParams(route.search);
  const ok = route.key===first.key && route.pathname==='/feed' &&
    params.getAll('q').join(',')==='1,2' && route.hash==='#list';
  return <button onClick={()=>router.push('/feed/42?tab=comments')}>{ok ? returned ? 11 : 10 : 99}</button>;
}
