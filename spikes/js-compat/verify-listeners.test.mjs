import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import test from "node:test";
import {verifyListenerLog} from "./verify-listeners.mjs";

const evidence = new URL("../../spec/internal/evidence/j12-event-handlers-2026-12-31/sessions.json",import.meta.url);
for (const {system,runs} of JSON.parse(readFileSync(evidence,"utf8")).platforms) {
  test(system+" 처리기 회수와 기존 리스너 기록을 모두 요구한다",()=>{
    const {stdout} = runs.find(({argv})=>argv[1]==="--listeners");
    verifyListenerLog(stdout,true);
    const old=stdout.replace(/^handler_cycles=.*\n/m,"");
    verifyListenerLog(old,false);
    assert.throws(()=>verifyListenerLog(stdout,false));
    assert.throws(()=>verifyListenerLog(old,true));
    for (const field of ["handler_cycles","connected","peer","replaced","cleared","nodes","units","live","deferred","poisoned"]) {
      assert.throws(()=>verifyListenerLog(stdout.replace(field+"=",field+"=9"),true),field);
    }
  });
}
