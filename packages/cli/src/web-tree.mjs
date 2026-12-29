import { randomBytes } from 'node:crypto';
import { parseWebTree } from './tree.mjs';

// 한 세대에서 마지막으로 관찰을 시작한 문서 하나만 받는다. 장면 응답 역전도 거절한다.
export function treeReceiver(session, reporter) {
  let page, generation, frame;
  return (req, send) => {
    const requested = session.generation;
    const size = Number(req.headers['content-length']);
    if (!Number.isSafeInteger(size) || size < 1 || size > 65536) {
      req.resume();
      return send('',undefined,413);
    }
    const chunks = [];
    req.on('data',chunk=>chunks.push(chunk));
    req.on('error',()=>{});
    req.on('end',()=>{
      if (session.generation !== requested || reporter().failed) return send('',undefined,409);
      const raw = Buffer.concat(chunks).toString('utf8');
      if (raw === 'open') {
        page = randomBytes(16).toString('hex');
        generation = requested;
        frame = 0;
        session.invalidate();
        return send(page);
      }
      if (!page || generation !== requested || req.headers['x-spinon-page'] !== page) return send('',undefined,409);
      let packet;
      try { packet = JSON.parse(raw); } catch { return send('',undefined,400); }
      if (!Array.isArray(packet) || !Number.isSafeInteger(packet[0]) || packet[0] <= frame) return send('',undefined,409);
      frame = packet[0];
      const tree = parseWebTree(packet);
      if (tree) session.document(tree);
      else session.invalidate();
      send('');
    });
  };
}

// 앱의 이벤트 처리기보다 먼저 설치한다. 교체 중에도 기본 클릭과 포커스를 막는다.
export function pickDocument(identity) {
  const root = document.getElementById('app');
  const intercept = event => {
    if (!root.contains(event.target)) return;
    event.stopImmediatePropagation();
    event.preventDefault();
    if (event.type === 'pointerup' && event.isPrimary && event.button === 0) {
      identity.pick?.(document.elementFromPoint(event.clientX,event.clientY));
    }
  };
  for (const type of ['pointerdown','pointerup','mousedown','mouseup','click','dblclick','auxclick']) {
    addEventListener(type,intercept,true);
  }
}

// 텍스트와 입력값은 읽지 않는다. 원본 위치는 지정한 속성의 숫자만 전송한다.
export async function observeDocument(endpoint, identity, keywords) {
  const response = await fetch(endpoint,{method:'POST',body:'open'}).catch(()=>null);
  if (!response?.ok) return;
  const page = await response.text();
  const root = document.getElementById('app');
  const allowed = new Set(['main','div','button','span','input','img','p','a','ul','li','#text']);
  const {ids} = identity;
  let frame = 0, pending = 0, picked;
  function post(body) {
    fetch(endpoint,{method:'POST',body,headers:{'X-Spinon-Page':page}}).catch(()=>{});
  }
  const color = value => {
    if (!/^rgba?\(/.test(value)) return null;
    const channels = value.slice(value.indexOf('(')+1,-1).split(',').map(Number);
    if (![3,4].includes(channels.length) || !channels.every(Number.isFinite)) return null;
    return [channels[0]/255,channels[1]/255,channels[2]/255,channels[3]??1];
  };
  function details(style,layout) {
    const keyword = (value,choices) => choices.includes(value) ? value : null;
    const sides = (name,suffix='') => ['Top','Right','Bottom','Left'].map(side=>parseFloat(style[name+side+suffix]));
    let box = null;
    if (layout && style.display !== 'inline') {
      const margin = sides('margin'), border = sides('border','Width'), padding = sides('padding');
      const size = [parseFloat(style.width),parseFloat(style.height)];
      if ([...margin,...border,...padding,...size].every(Number.isFinite)) {
        if (style.boxSizing === 'content-box') {
          for (let i=0;i<4;i++) size[1-i%2] += border[i]+padding[i];
        }
        box = [size,margin,border,padding];
      }
    }
    const z = style.zIndex === 'auto' ? 'auto' : Number(style.zIndex);
    const overflow = ['visible','hidden','clip','scroll','auto'];
    return [box,parseFloat(style.fontSize),color(style.color),
      keyword(style.display,['none','contents','block','inline','inline-block','flex','inline-flex','grid','inline-grid','list-item','flow-root']),
      keyword(style.boxSizing,['border-box','content-box']),
      keyword(style.position,['static','relative','absolute','fixed','sticky']),Number(style.opacity),
      keyword(style.visibility,['visible','hidden','collapse']),
      keyword(style.overflowX,overflow),keyword(style.overflowY,overflow),z,
      keyword(style.pointerEvents,['none','auto'])];
  }
  function matched(el) {
    if (el.hasAttribute('style') || document.styleSheets.length !== 1) return;
    try {
      const sheet = document.styleSheets[0];
      if (sheet.disabled || sheet.ownerNode !== document.querySelector('head > style')) return;
      let count=0,groups=0,bits=0,inactive=0;
      function collect(rules,depth,enabled) {
        if (!rules.length || depth>4) return false;
        for (const rule of rules) {
          if (rule instanceof CSSMediaRule) {
            if (++groups>32 || !collect(rule.cssRules,depth+1,enabled && matchMedia(rule.conditionText).matches)) return false;
          } else {
            if (!(rule instanceof CSSStyleRule) || rule.cssRules?.length || count>=32) return false;
            if (!enabled) inactive|=1<<count;
            else if (el.matches(rule.selectorText)) bits|=1<<count;
            count++;
          }
        }
        return true;
      }
      if (!collect(sheet.cssRules,0,true)) return;
      return groups?[count,bits>>>0,inactive>>>0]:[count,bits>>>0];
    } catch { return; }
  }
  function capture() {
    pending = 0;
    const rows = [];
    const stack = [[root,0]];
    while (stack.length) {
      const [el,parent] = stack.pop();
      const tag = el.nodeType === 3 ? '#text' : el.localName;
      if (rows.length === 256 || !allowed.has(tag)) return post(JSON.stringify([++frame]));
      if (!ids.has(el)) ids.set(el,++identity.serial);
      const id = ids.get(el);
      const style = tag === '#text' ? null : getComputedStyle(el);
      let layout = null;
      if (style && el.getClientRects().length) {
        const rect = el.getBoundingClientRect();
        layout = [[rect.x,rect.y,rect.width,rect.height],null,null,color(style.backgroundColor)];
      }
      const row = [id,parent,tag,el.disabled===true,layout];
      const marker = el.getAttribute?.('data-spinon-source');
      if (/^[1-9]\d{0,14}$/.test(marker) && Number(marker) < 2**48) row.push(Number(marker));
      if (style) {
        if (row.length === 5) row.push(null);
        const data = details(style,layout);
        const rules = picked && el.contains(picked) && matched(el);
        const codes = keywords.map(([name,choices])=>{
          const index = choices.indexOf(style.getPropertyValue(name));
          return index < 0 ? null : index;
        });
        const weight = Number(style.fontWeight);
        codes.push(weight>=1 && weight<=1000 ? weight : null);
        data.push(rules || null,codes);
        row.push(data);
      }
      rows.push(row);
      for (let child=el.lastChild;child;child=child.previousSibling) {
        if (child.nodeType===8) continue;
        if (stack.length+rows.length>=256) return post(JSON.stringify([++frame]));
        stack.push([child,id]);
      }
    }
    const packet = [++frame,[innerWidth,innerHeight],[scrollX,scrollY],rows];
    if (picked && root.contains(picked) && ids.has(picked)) packet.push(ids.get(picked));
    else picked = undefined;
    let body = JSON.stringify(packet);
    if (body.length > 65536) {
      for (const row of rows) if (row.length === 7) row[6].length = row[6][12] === null ? 12 : 13;
      body = JSON.stringify(packet);
    }
    if (body.length > 65536) {
      for (const row of rows) if (row.length === 7) row.length = row[5] === null ? 5 : 6;
      body = JSON.stringify(packet);
    }
    post(body.length <= 65536 ? body : JSON.stringify([frame]));
  }
  const update = () => { if (!pending) pending = requestAnimationFrame(capture); };
  identity.pick = el => { picked = el; update(); };
  const mutations = new MutationObserver(update);
  mutations.observe(root,{childList:true,subtree:true,attributes:true,characterData:true});
  const sizes = new ResizeObserver(update);
  sizes.observe(root);
  const events = ['scroll','resize','input','load'];
  for (const type of events) addEventListener(type,update,true);
  update();
  return () => {
    delete identity.pick;
    mutations.disconnect();
    sizes.disconnect();
    cancelAnimationFrame(pending);
    for (const type of events) removeEventListener(type,update,true);
  };
}
