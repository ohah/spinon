<script>
let step = $state(0);
let counts = $state([0,0,0]);
function advance() {
  step++;
  if (step < 81) setTimeout(advance,50);
}
function press() {
  counts[step===0 ? 0 : step<81 ? 1 : 2]++;
  if (!step) advance();
}
</script>
<div class="page">
  <p>터치 확인</p>
  <p>호출 {counts.join(' ')}</p>
  <p>대상 {step}</p>
  {#key step}
    <button onclick={counts[2] ? undefined : press}>{step===0 ? '처음' : step<81 ? '교체' : '최종'}</button>
  {/key}
</div>
