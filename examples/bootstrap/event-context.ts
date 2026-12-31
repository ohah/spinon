import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {documentContext} from "./attribute-context.ts";

export function eventContext(namespace?:string) {
  const {run,install} = documentContext(namespace,"button");
  const script = (name:string)=>{
    const source = readFileSync(new URL("../../native/v8/src/spinon_"+name+".inc",import.meta.url),"utf8").trim();
    assert.ok(source.startsWith('R"SPINONJS(') && source.endsWith(')SPINONJS"'));
    return run(source.slice('R"SPINONJS('.length,-')SPINONJS"'.length));
  };
  const [,activate] = script("abort_facade")(()=>{},script("error_events"),()=>false,install,script("input_events"));
  return {run,activate};
}
