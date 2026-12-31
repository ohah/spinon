<script>
import {observe,props} from './trace.js';
let step=$state(0),log=$state('-');
const p=$derived(props(step));
let value=$state('');
function next(v){log=observe(v);value=v;step++;}
</script>
<div class="page">
  <p>Check</p>
  <input id="field" aria-label="Code" type="text" {value} oninput={e=>next(e.target.value)} required={p.required}
    readonly={p.locked} disabled={p.disabled}/>
  <button onclick={()=>next(value)}>Next</button>
  <p class="mark">Rule</p><p class="access">Edit</p>
  <p>State {step} {log}</p>
</div>
