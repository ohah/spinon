import {readFileSync} from "node:fs";
import {documentContext} from "./attribute-context.ts";

const source = readFileSync(new URL("../../native/v8/src/spinon_url_facade.inc",import.meta.url),"utf8")
  .trim().slice('R"SPINONJS('.length,-')SPINONJS"'.length);

// 기기에서는 Rust가 담당하는 주소 변환만 Node의 URL로 대체한다.
function transform(request:string) {
  const [field,raw,value] = JSON.parse(request);
  if (field === "params") return JSON.stringify([...new URLSearchParams(raw)]);
  const url = URL.parse(raw,field === "parse" ? value ?? undefined : undefined);
  if (!url) return "null";
  if (field !== "parse") Reflect.set(url,field,value);
  return JSON.stringify([url.href,url.origin,url.protocol,url.username,url.password,url.host,
    url.hostname,url.port,url.pathname,url.search,url.hash]);
}
export function addressContext(name = "a",namespace?:string) {
  const context = documentContext(namespace,name);
  context.run(source)(transform,context.install.addresses);
  return context;
}
