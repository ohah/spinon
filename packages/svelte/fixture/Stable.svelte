<script>
  let text = $state('이전 문서');
  export function reject() { text = 'x'.repeat(1048577); }
</script>

<div id="stable">{text}</div>
