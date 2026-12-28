<script>
  import { onDestroy } from 'svelte';
  import { createBrowserRouter, createMemoryRouter } from '@spinon/router';
  import { routeStore, routeLink } from '@spinon/router/svelte';

  const routes = ['/', '/feed', '/feed/42', '/missing'];
  const router = typeof window === 'undefined'
    ? createMemoryRouter({routes, links:{notFound:'/missing'}})
    : createBrowserRouter({routes});
  const route = routeStore(router);
  const keys = new Map();
  const titles = {'/':'홈','/feed':'목록','/feed/42':'상세 42','/missing':'경로 없음'};
  const feed = '/feed?q=1&q=2#list';
  const follow = routeLink(router,feed);
  function visit(location) {
    if (!keys.has(location.key)) keys.set(location.key,keys.size+1);
    return '방문 ' + keys.get(location.key);
  }
  onDestroy(router.close);
</script>

<div class="page">
  <p>링크 기록</p>
  <p>{titles[$route.pathname]}</p>
  <p class="path">{$route.href}</p>
  <p class="path">{visit($route)}</p>
  {#if $route.canBack}
    <button data-spinon-back="true" onclick={()=>router.back()}>이전 화면</button>
  {/if}
  {#if $route.pathname !== '/feed'}
    <a href={feed} onclick={follow}>목록 열기</a>
  {/if}
</div>
