R"SPINONJS(
function installSettings(submit) {
  const pending = new Map();
  const encoder = new TextEncoder();
  const encode = value => encoder.encode(value).length;
  const valid = value => typeof value === 'string' && value.isWellFormed();
  const name = value => valid(value) && value.length > 0 && encode(value) <= 256;
  const parse = JSON.parse, serialize = JSON.stringify;
  let sequence = 0;
  function finish(id, text) {
    const job = pending.get(id);
    if (!job) return;
    pending.delete(id);
    try {
      const [error,value] = parse(text);
      if (error) throw new DOMException('설정 작업을 마칠 수 없습니다', error);
      job.resolve(value);
    } catch (error) { job.reject(error); }
  }
  async function request(op, user, key, value) {
    if (!name(user) || (op !== 'clear' && !name(key)) || !valid(value))
      throw new TypeError('설정 사용자와 키, 값을 확인하세요');
    if (value.length > 65536 || encode(value) > 65536)
      throw new DOMException('설정 값은 UTF-8 64 KiB까지 저장합니다', 'QuotaExceededError');
    if (pending.size >= 32 || sequence >= 0xffffffff)
      throw new DOMException('설정 작업이 너무 많습니다', 'InvalidStateError');
    const message = serialize([op,user,key,value]);
    const id = ++sequence;
    return new Promise((resolve,reject) => {
      pending.set(id,{resolve,reject});
      try {
        if (!submit(id,message)) finish(id,'["InvalidStateError",null]');
      } catch (error) {
        pending.delete(id);
        reject(error);
      }
    });
  }
  const api = Object.freeze({
    get(user,key) {return request('get',user,key,'');},
    set(user,key,value) {return request('set',user,key,value);},
    remove(user,key) {return request('remove',user,key,'');},
    clear(user) {return request('clear',user,'','');}
  });
  Object.defineProperty(globalThis,'spinonStorage',{value:api});
  return finish;
}
)SPINONJS"
