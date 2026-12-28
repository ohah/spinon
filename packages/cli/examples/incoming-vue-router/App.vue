<script setup>
import { onUnmounted,shallowRef } from 'vue';
import { createMemoryHistory,createWebHistory,createRouter } from 'vue-router';
import { connectVueRouter } from '@spinon/router';

const mobile=typeof window==='undefined';
const history=mobile?createMemoryHistory():createWebHistory();
const page={render:()=>null};
const routes=[{path:'/',component:page,children:['','feed','feed/:id','missing'].map(path=>({path,component:page}))}];
const router=createRouter({history,routes});
const view=shallowRef(null);
const keys=new Map();
const report=()=>{view.value=null;};
const bridge=connectVueRouter(router,{
  routes:['/','/feed','/feed/42','/missing'],links:mobile?{notFound:'/missing'}:undefined,onError:report,
});
const link=bridge.link('/feed?q=1&q=2#list');
const off=bridge.subscribe(route=>{
  const {path,query,params,matched}=router.currentRoute.value;
  if (matched.length!==2) throw Error('중첩 경로 오류');
  const title=path==='/'?'홈':path==='/missing'?'경로 없음':
    path==='/feed' && query.q?.join(',')==='1,2'?'목록':
    params.id==='42' && query.tab==='comments'?'상세 42':'잘못된 조건';
  if (!keys.has(route.key)) keys.set(route.key,keys.size+1);
  view.value={...route,title,visit:'방문 '+keys.get(route.key)};
});
bridge.ready.catch(report);
onUnmounted(()=>{off();bridge.close();history.destroy();});
</script>
<template>
  <div v-if="view" class="page">
    <p>링크 기록</p>
    <p>{{view.title}}</p>
    <p class="path">{{view.href}}</p>
    <p class="path">{{view.visit}}</p>
    <button v-if="view.canBack" data-spinon-back="true" @click="bridge.back()">이전 화면</button>
    <a v-if="view.pathname!=='/feed'" :href="link.href" @click="link.onClick">목록 열기</a>
  </div>
  <p v-else>준비 중</p>
</template>
