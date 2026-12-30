<script setup>
import {ref,computed} from 'vue';
import {observe,props} from './trace.js';
const step=ref(0),value=ref(''),log=ref('-');
const p=computed(()=>props(step.value,value.value));
function change(e){observe();value.value=e.target.value;}
function next(){const result=observe();if(step.value===5)log.value=result;else step.value++;}
</script>
<template>
  <div class="page">
    <p>Editor</p>
    <input id="field" aria-label="Code" type="text" :value="p.value" :readonly="p.locked"
      :disabled="p.disabled" :placeholder="p.hint" @input="change"/>
    <button @click="next">Next</button>
    <p class="access">Access</p><p class="hint">Hint</p><p class="use">Use</p>
    <p>State {{step}} {{log}}</p>
  </div>
</template>
