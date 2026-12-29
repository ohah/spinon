<script setup>
import {ref,onMounted,onUnmounted} from 'vue';
import {trace} from './trace.js';
const value=ref(''),log=ref('Loading');
let session;
onMounted(()=>{session=trace(v=>{log.value=v;},v=>{value.value=v;});});
onUnmounted(()=>session.close());
</script>
<template>
  <div class="page">
    <p>Editor</p>
    <input aria-label="Code" type="text" :value="value" @input="session.change($event)"/>
    <p>{{log}}</p><p>State {{value||'-'}}</p>
  </div>
</template>
