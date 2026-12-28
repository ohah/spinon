R"SPINONJS(
// 앱에서 생산하는 응답을 모아 읽거나 복제할 때의 한도다. 직접 읽기는 조각 단위다.
const maxResponseBytes = 1048576, maxResponseChunks = 4096;
const readDefault = Function.call.bind(ReadableStreamDefaultReader.prototype.read);
function responseChunk(value, available) {
  if (viewKind(value) !== 'Uint8Array') fail();
  const [bufferOf,offsetOf,lengthOf] = arrayAccess;
  const buffer = bufferOf(value);
  if (resizable(buffer)) fail();
  const length = lengthOf(value);
  if (length > available) throw new RangeError('스트림 본문 한도 초과');
  return new NativeBytes(new NativeBytes(buffer,offsetOf(value),length));
}
function stopSource(source, reason) {
  // 생산자의 취소 결과가 영원히 오지 않아도 이미 확정한 읽기 오류를 전달한다.
  cancelStream(streamState(source),reason).catch(()=>{});
}
async function collectBody(state) {
  checkAvailable(state);
  const source = state.stream, reader = new ReadableStreamDefaultReader(source);
  const parts = [];
  let remaining = maxResponseBytes;
  for (;;) {
    const {value,done} = await readDefault(reader);
    if (done) return concatenate(parts);
    try {
      if (parts.length === maxResponseChunks) throw new RangeError('스트림 조각 수 초과');
      const bytes = responseChunk(value,remaining);
      remaining -= bytes.byteLength;
      parts.push(bytes);
    } catch (error) {
      stopSource(source,error);
      throw error;
    }
  }
}

// 두 갈래에서 동시에 요청해도 원본에서 한 번만 읽는다. 한쪽이 늦으면 해당 대기열만 늘어난다.
function splitBody(source) {
  const reader = new ReadableStreamDefaultReader(source);
  const controllers = [], cancelled = [false,false], reasons = [];
  const completion = pendingRead();
  let reading, finished = false;
  function end(failed, reason) {
    if (finished) return;
    finished = true;
    for (let i=0;i<2;i++) {
      if (cancelled[i]) continue;
      if (failed) controllers[i].error(reason);
      else controllers[i].close();
    }
    completion.resolve();
  }
  reader.closed.catch(error=>end(true,error));
  async function forward() {
    try {
      const {value,done} = await readDefault(reader);
      if (finished) return;
      if (done) return end(false);
      const bytes = responseChunk(value,maxResponseBytes);
      for (let i=0;i<2;i++) {
        if (cancelled[i]) continue;
        const data = controlState(controllers[i]);
        if (!data.pending.length) {
          if (data.queue.length >= maxResponseChunks ||
              data.queuedBytes + bytes.byteLength > maxResponseBytes)
            throw new RangeError('복제한 응답의 대기 한도 초과');
        }
      }
      // 양쪽 크기와 세션 한도를 모두 확인한 뒤에만 첫 독자에게 전달한다.
      const copies=[cancelled[0]?null:bytes,cancelled[1]?null:new NativeBytes(bytes)];
      holdBytes(copies[0]);
      try {holdBytes(copies[1]);}
      catch (error) {
        if (copies[0]) holdBody(arrayAccess[0](copies[0]),0);
        throw error;
      }
      for (let i=0;i<2;i++) {
        if (cancelled[i]) continue;
        const data=controlState(controllers[i]);
        if (!data.pending.length && !data.live) data.queuedBytes+=bytes.byteLength;
        controllers[i].enqueue(copies[i]);
      }
    } catch (error) {
      end(true,error);
      stopSource(source,error);
    } finally {
      reading = null;
    }
  }
  function branch(i) {
    return new ReadableStream({
      start(control) {
        controllers[i] = control;
        if (streamState(source).live) enableLiveBytes(control);
        else controlState(control).queuedBytes = 0;
      },
      pull() {
        if (finished) return;
        return reading ??= forward();
      },
      cancel(reason) {
        cancelled[i] = true;
        reasons[i] = reason;
        if (cancelled[1-i] && !finished) {
          finished = true;
          completion.resolve(cancelStream(streamState(source),reasons));
        }
        return completion.promise;
      },
    });
  }
  return [branch(0),branch(1)];
}
)SPINONJS"
