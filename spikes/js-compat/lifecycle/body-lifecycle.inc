constexpr char kHoldBody[] = R"SPINONJS(
(() => {
  const id = crypto.randomUUID();
  const url = new URL('/items','https://example.org/');
  url.searchParams.set('id',id);
  const form = new FormData();
  form.append('file',new File([new Uint8Array([0,255,cycle])],'body.bin'));
  const timer = AbortSignal.timeout(0);
  const request = new Request(url,{method:'POST',signal:timer,body:form});
  const copy = request.clone();
  const decoder = new TextDecoder('utf-8',{fatal:true});
  if (decoder.decode(new Uint8Array([234]),{stream:true}) !== '') throw Error('partial');
  const body = new Response('한글');
  const reader = body.body.getReader();
  const held = {id,timer,request,copy,body,reader,decoder,events:0,verified:false,cycle};
  copy.signal.onabort = () => ++held.events;
  globalThis.heldBody = held;
})();
)SPINONJS";

constexpr char kBeforeResume[] = R"SPINONJS(
if (heldBody.timer.aborted || heldBody.events || heldBody.request.bodyUsed ||
    heldBody.copy.bodyUsed || !heldBody.body.body.locked || heldBody.body.bodyUsed)
  throw Error('suspended-body');
)SPINONJS";

constexpr char kVerifyBody[] = R"SPINONJS(
(async held => {
  const {id,timer,request,copy,body,reader,decoder} = held;
  if (held.cycle + 1 !== cycle || held.events !== 1 || timer.reason?.name !== 'TimeoutError' ||
      request.signal.reason !== timer.reason || copy.signal.reason !== timer.reason ||
      new URL(copy.url).searchParams.get('id') !== id ||
      decoder.decode(new Uint8Array([176,128])) !== '가') throw Error('restore');
  const file = (await copy.formData()).get('file');
  const bytes = await file.bytes();
  if (bytes.length !== 3 || bytes[0] !== 0 || bytes[1] !== 255 || bytes[2] !== held.cycle ||
      !copy.bodyUsed || request.bodyUsed) throw Error('file');
  const result = await reader.read();
  if (result.done || decoder.decode(result.value) !== '한글' || !(await reader.read()).done)
    throw Error('stream');
  reader.releaseLock();
  if (!body.bodyUsed || body.body.locked) throw Error('lock');
  held.verified = true;
})(heldBody).catch(() => {heldBody.verified=false;});
)SPINONJS";
