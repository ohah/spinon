import { createBrowserRouter,createMemoryRouter,RouterProvider,Outlet,useLocation,
  useLoaderData,useNavigation } from 'react-router';
import { connectReactRouter } from '@spinon/router';

const mobile=typeof window==='undefined';
const paths=['/','/feed','/feed/42','/missing'];
const keys=new Map();
const list='/feed?q=1&q=2#list';
function loader({request,params}) {
  const url=new URL(request.url);
  if (request.method!=='GET' || request.signal.aborted) throw Error('요청 오류');
  if (url.pathname==='/feed' && url.searchParams.getAll('q').join(',')==='1,2') return '목록';
  if (params.id==='42' && url.searchParams.get('tab')==='comments') return '상세 '+params.id;
  if (url.pathname==='/') return '홈';
  if (url.pathname==='/missing') return '경로 없음';
  throw Error('데이터 오류');
}
function Page() {
  const title=useLoaderData();
  const route=useLocation();
  const navigation=useNavigation();
  if (!keys.has(route.key)) keys.set(route.key,keys.size+1);
  return <div className="page">
    <p>링크 기록</p>
    <p>{title}</p>
    <p className="path">{route.pathname+route.search+route.hash}</p>
    <p className="path">{'방문 '+keys.get(route.key)}</p>
    {navigation.state==='idle' && bridge.canBack() &&
      <button data-spinon-back="true" onClick={bridge.back}>이전 화면</button>}
    {route.pathname!=='/feed' && <a {...bridge.link(list)}>목록 열기</a>}
  </div>;
}
function report() { console.error('화면 이동 실패'); }
const routes=[{path:'/',element:<Outlet/>,hydrateFallbackElement:<p>준비 중</p>,errorElement:<p>로더 오류</p>,
  children:['','feed','feed/:id','missing'].map(path=>({path,loader,element:<Page/>}))}];
const router=mobile?createMemoryRouter(routes):createBrowserRouter(routes);
const bridge=connectReactRouter(router,{routes:paths,links:mobile?{notFound:'/missing'}:undefined,onError:report});
export default function App() { return <RouterProvider router={router}/>; }
