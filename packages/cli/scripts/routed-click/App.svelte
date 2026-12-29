<script>
import {onMount} from 'svelte';
import {trace} from './trace.js';
let status=$state('Loading');
let session;
onMount(()=>{
  session=trace(value=>{status=value;});
  return ()=>session.close();
});
</script>
<div class="page"><p>Routing</p><p>{status}</p>
  <a id="visit" href="/news" onclick={event=>session.link(event)}>Visit</a>
  <button id="back" onclick={event=>session.back(event)}>Return</button>
</div>
