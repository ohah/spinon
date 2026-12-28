import {copyFileSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';

const logic=readFileSync(new URL('./integrated-input.js',import.meta.url),'utf8');

function source(origin,kind) {
  const ctor="syncNote("+JSON.stringify(origin)+",";
  if(kind==='react') return `import {useEffect,useState} from 'react';
${logic}
export default function App() {
  const [status,setStatus]=useState('대기');
  const [actions]=useState(()=>${ctor}setStatus));
  useEffect(actions.mount,[actions]);
  return <div className="page">
    <p className="title">기록 동기화</p>
    <p>{status}</p>
    <button disabled={status!=='대기'&&status!=='복원 완료 20'} onClick={actions.click}>실행</button>
  </div>;
}
`;
  if(kind==='vue') return `<script setup>
import {ref,onMounted,onUnmounted} from 'vue';
${logic}
const status=ref('대기');
const actions=${ctor}value=>{status.value=value;});
let off;
onMounted(()=>{off=actions.mount();});
onUnmounted(()=>off?.());
</script>
<template>
  <div class="page">
    <p class="title">기록 동기화</p>
    <p>{{status}}</p>
    <button :disabled="status!=='대기'&&status!=='복원 완료 20'" @click="actions.click">실행</button>
  </div>
</template>
`;
  return `<script>
import {onMount} from 'svelte';
${logic}
let status=$state('대기');
const actions=${ctor}value=>{status=value;});
onMount(actions.mount);
</script>
<div class="page">
  <p class="title">기록 동기화</p>
  <p>{status}</p>
  <button disabled={status!=='대기'&&status!=='복원 완료 20'} onclick={actions.click}>실행</button>
</div>
`;
}

export function createProject(app,framework,origin,storageId) {
  const entry=framework==='react'?'App.jsx':'App.'+framework;
  const config={schemaVersion:1,renderer:'document',entry,platformEvents:true,networkOrigin:origin,storageId};
  if(framework!=='react') config.framework=framework;
  mkdirSync(app);
  writeFileSync(join(app,entry),source(origin,framework));
  copyFileSync(new URL('../examples/record/App.css',import.meta.url),join(app,'App.css'));
  writeFileSync(join(app,'spinon.json'),JSON.stringify(config));
  return config;
}
