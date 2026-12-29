import {mkdirSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';

export const panel=`<script setup>
import {ref} from 'vue';
import {label} from './value';
const caption = ref(label);
const count = ref(0);
</script>
<template>
  <div class="page">
    <p>수량 선택</p>
    <button @click="count++">{{ caption }} {{ count }}</button>
  </div>
</template>`;

export function writeApp(dir){
  mkdirSync(dir);
  mkdirSync(join(dir,'부분'));
  const write=(file,data)=>writeFileSync(join(dir,file),data,{flag:'wx'});
  write('spinon.json',JSON.stringify({schemaVersion:1,entry:'App.vue',framework:'vue',renderer:'document'}));
  write('App.vue',`<script setup>
import Panel from './부분/Panel.vue';
</script>
<template><Panel /></template>`);
  write('App.css',`body { margin: 0; }
.page { padding: 24px; }
p { margin: 0; font-size: 20px; line-height: 32px; }
button { display: block; width: 240px; height: 80px; margin: 36px 0 0; font-size: 20px; }
`);
  write('부분/Panel.vue',panel);
  write('부분/value.js',"export const label = '선택 원본';\n");
}
