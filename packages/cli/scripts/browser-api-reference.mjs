// 보안 컨텍스트에서 전역과 속성의 형식만 확인하고 실제 권한을 요청하지 않는다.
import assert from 'node:assert/strict';
import {createServer} from 'node:http';
import {localBrowser} from './browser-session.mjs';

export const apis=['XMLHttpRequest','requestIdleCallback','cancelIdleCallback',
  'navigator.geolocation','navigator.mediaDevices','navigator.clipboard','navigator.share','navigator.canShare'];
export const probe='['+apis.map(name=>'typeof globalThis.'+name.replace('.','?.')).join(',')+']';

export function webTypes(){
  const server=createServer((req,res)=>res.writeHead(200,{'Content-Type':'text/html'})
    .end('<!doctype html><title>J16</title>'));
  return localBrowser('spinon-surface',server,'/',async agent=>{
    assert.equal((await agent('eval','isSecureContext')).trim(),'true');
    const web=JSON.parse(await agent('eval',probe));
    assert.equal(web.length,apis.length);
    return web;
  });
}
