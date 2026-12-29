<script>
import {onMount} from 'svelte';
import {trace} from './trace.js';
let value=$state('a💙bc'),log=$state({script:'Waiting',detached:'-',live:'-',position:'-'});
let session;
onMount(()=>{
  session=trace(v=>{log=v;},v=>{value=v;});
  return ()=>session.close();
});
</script>
<div class="page">
  <p>Notices</p>
  <input aria-label="Code" type="text" {value} oninput={e=>session.change(e)}/>
  <p>Groups {log.script}</p><p>Other {log.detached}</p><p>Live {log.live} {log.position}</p><p>State {value||'-'}</p>
</div>
