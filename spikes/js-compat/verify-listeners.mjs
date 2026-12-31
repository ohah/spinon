import assert from "node:assert/strict";

// 이전 수집물에는 처리기 프로퍼티 검사와 해당 바이너리 표식이 없다.
export function verifyListenerLog(log, handlers) {
  const lines = log.trim().split(/\r?\n/);
  assert.match(lines.shift(), /^control_after_pressure=(present|gone)$/);
  if (handlers) {
    assert.equal(lines.shift(),
      "handler_cycles=24 connected=24 peer=24 replaced=25 cleared=1 nodes=0 units=0 live=0 deferred=0 poisoned=0");
  }
  assert.deepEqual(lines, [
    "cycles=24 connected=24 peer=24 renderer=1 rejected=1 nodes=0 units=0 live=0 deferred=0 poisoned=0",
  ]);
}
