<script setup>
import {ref,computed} from 'vue';
import {observe,props} from './trace.js';
const step=ref(0),log=ref('-');
const p=computed(()=>props(step.value));
const value=ref('');
function next(v){log.value=observe(v);value.value=v;step.value++;}
</script>
<template>
  <div class="page">
    <p>Check</p>
    <input id="field" aria-label="Code" type="text" :value="value" @input="next($event.target.value)" :required="p.required"
      :readonly="p.locked" :disabled="p.disabled"/>
    <button @click="next(value)">Next</button>
    <p class="mark">Rule</p><p class="access">Edit</p>
    <p>State {{step}} {{log}}</p>
  </div>
</template>
