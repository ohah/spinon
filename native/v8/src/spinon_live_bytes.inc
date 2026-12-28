R"SPINONJS(
// 네트워크에서 받은 바이트를 읽기 요청과 연결한다. 최소 길이가 되기 전까지
// 원본을 대기열에 남겨 두므로 독자 잠금을 해제해도 소비하지 않은 바이트가 남는다.
function enableLiveBytes(control) {
  const data = controlState(control);
  data.live = true;
  data.queuedBytes = 0;
}
function readLive(state, request) {
  if (state.phase === 'closed') {
    const value = request.view ? new request.view(request.target,request.start,0) : undefined;
    return Promise.resolve({done:true,value});
  }
  const read = pendingRead();
  state.pending.push({...request,...read});
  drainLive(state);
  return read.promise;
}
function drainLive(state) {
  while (state.pending.length) {
    const read = state.pending[0];
    if (!read.view) {
      if (!state.queue.length) break;
      const value = state.queue.shift();
      state.queuedBytes -= value.byteLength;
      state.pending.shift().resolve({value,done:false});
      continue;
    }
    const {view,target,start,size,min,width} = read;
    const count = Math.min(size,state.queuedBytes);
    const length = count - count%width;
    if (length < min*width) {
      if (!state.closing) break;
      if (length !== count) {
        complete(state,true,new TypeError('마지막 바이트가 뷰의 원소 크기에 맞지 않습니다'));
        return;
      }
    }
    const output = new NativeBytes(target,start,length);
    let offset = 0;
    while (offset < length) {
      const part = state.queue[0];
      const n = Math.min(part.byteLength,length-offset);
      setBytes(output,new NativeBytes(part.buffer,part.byteOffset,n),offset);
      if (n===part.byteLength) state.queue.shift();
      else state.queue[0] = new NativeBytes(part.buffer,part.byteOffset+n,part.byteLength-n);
      state.queuedBytes -= n;
      offset += n;
    }
    state.pending.shift().resolve({value:new view(target,start,length/width),done:length<min*width});
  }
  if (state.closing && !state.queue.length) {
    // EOF 뒤 대기하던 BYOB 요청도 이전받은 버퍼의 길이 0인 뷰를 돌려준다.
    complete(state,false);
  } else pullIfNeeded(state);
}
function pushLive(state,bytes) {
  if (bytes.byteLength) {
    state.queuedBytes += bytes.byteLength;
    state.queue.push(bytes);
  }
  drainLive(state);
}
)SPINONJS"
