<script>
import {observe,props} from './trace.js';
let step=$state(0),log=$state('-');
const p=$derived(props(step));
function next(){log=observe();step++;}
</script>
<div class="page">
  <p>Check</p>
  <input id="field" aria-label="Code" type="text" value="7" required={p.required}
    readonly={p.locked} disabled={p.disabled}/>
  <button onclick={next}>Next</button>
  <p class="mark">Rule</p><p class="access">Edit</p>
  <p>State {step} {log}</p>
</div>
