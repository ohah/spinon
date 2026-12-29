import keywords from './inspect-keywords.json' with {type:'json'};
import {decodeScheduler} from './inspect-scheduler.mjs';
import {applyControls} from './inspect-controls.mjs';

const roles = new Map([
  ['main','main'], ['div','generic'], ['span','generic'], ['p','paragraph'], ['#text','text'],
  ['input','textbox'], ['button','button'], ['a','link'], ['img','img'], ['ul','list'], ['li','listitem'],
]);
const tuple = (value, count) => Array.isArray(value) && value.length === count;
const vector = (value, count) => tuple(value,count) && value.every(Number.isFinite);
const natural = n => Number.isSafeInteger(n) && n >= 0;

// 진단 파일의 문자열을 그대로 퍼뜨리지 않는다. 알려진 태그와 숫자만 새 객체에 옮긴다.
export function parseDocumentTree(raw, pid) {
  if (!raw || Buffer.byteLength(raw) > 65536) return null;
  let packet;
  try { packet = JSON.parse(raw); }
  catch { return null; }
  if (!tuple(packet,4)) return null;
  const [owner,frame,submitUs,tree] = packet;
  if (!natural(owner) || !owner || String(owner)!==pid || !natural(frame) || !frame ||
      !natural(submitUs) || !Array.isArray(tree) || tree.length<6 || tree.length>11) return null;
  const [document,render,scale,viewport,scroll,rows] = tree;
  if (!natural(document) || !natural(render) || !Number.isFinite(scale) || scale <= 0 ||
      !vector(viewport,2) || viewport.some(n=>n<=0) || !vector(scroll,2) ||
      !Array.isArray(rows) || rows.length < 1 || rows.length > 256) return null;
  const nodes = decodeNodes(rows,false);
  if (!nodes) return null;
  const result = {pid,source:'gpu-submit',frame,submitUs,document,render,scale,viewport,scroll,nodes};
  // 이전 미리보기에는 이 값이 없다. CLI 빌드 세대나 보고 번호로 대체하지 않는다.
  if (tree.length >= 8) {
    const revisions = tree[7];
    if (!tuple(revisions,6) || !revisions.every(natural)) return null;
    const [generation,style,environment,intrinsicSize,scrollRevision,sequence] = revisions;
    result.sceneKey = {generation,document,render,style,environment,intrinsicSize,scroll:scrollRevision,sequence};
  }
  if (tree.length>=9&&!applyControls(nodes,tree[8])) return null;
  if (tree.length>=10) {
    result.scheduler=decodeScheduler(tree[9]);
    if (!result.scheduler) return null;
  }
  if (tree.length===11) {
    // 장면에는 main 밖의 셸도 포함된다. 조사한 노드와 기하가 있는 행은 각각의 하한이다.
    if (!tuple(tree[10],3) || !tree[10].every(natural)) return null;
    const [documentNodes,renderBoxes,images]=tree[10];
    if (documentNodes<rows.length || renderBoxes<rows.filter(row=>row[4]!==null).length) return null;
    result.sceneSize={documentNodes,renderBoxes,images};
  }
  return scene(result,tree[6]);
}

function scene(tree, selected) {
  if (!tree.nodes) return null;
  if (selected === undefined || selected === 0) return tree;
  if (!natural(selected) || !tree.nodes.some(n=>n.node === selected && n.tag !== '#text')) return null;
  return {...tree,selected};
}

const overflow = ['visible','hidden','clip','scroll','auto'];
const allowed = (value, choices) => value === null || choices.includes(value);
const rgba = color => vector(color,4) && color.every(c=>c>=0 && c<=1);

function validStyleCodes(codes) {
  if (!tuple(codes,keywords.length+1)) return false;
  const weight = codes.at(-1);
  return (weight === null || (Number.isFinite(weight) && weight>=1 && weight<=1000)) &&
    keywords.every(([,values],i)=>codes[i] === null || (natural(codes[i]) && codes[i]<values.length));
}

function decodeDetails(raw) {
  if (!tuple(raw,12) && !tuple(raw,13) && !tuple(raw,14)) return null;
  const [box,fontSize,color,display,boxSizing,position,opacity,visibility,overflowX,overflowY,zIndex,pointerEvents] = raw;
  if (!Number.isFinite(fontSize) || fontSize<0 || (color !== null && !rgba(color)) ||
      !allowed(display,['none','contents','block','inline','inline-block','flex','inline-flex','grid','inline-grid','list-item','flow-root']) ||
      !allowed(boxSizing,['border-box','content-box']) ||
      !allowed(position,['static','relative','absolute','fixed','sticky']) ||
      !(opacity === null || (Number.isFinite(opacity) && opacity>=0 && opacity<=1)) ||
      !allowed(visibility,['visible','hidden','collapse']) ||
      !allowed(overflowX,overflow) || !allowed(overflowY,overflow) ||
      !(allowed(zIndex,['auto']) || (Number.isInteger(zIndex) && zIndex>=-2147483648 && zIndex<=2147483647)) ||
      !allowed(pointerEvents,['none','auto'])) return null;
  const computed = {fontSize,color,display,boxSizing,position,opacity,visibility,overflowX,overflowY,zIndex,pointerEvents};
  if (box === null) return {computed,boxModel:null};
  if (!tuple(box,4)) return null;
  const [borderSize,margin,border,padding] = box;
  if (!vector(borderSize,2) || !vector(margin,4) || !vector(border,4) || !vector(padding,4) ||
      [...borderSize,...border,...padding].some(n=>n<0)) return null;
  const contentSize = [1,0].map((a,i)=>Math.max(0,borderSize[i]-border[a]-border[a+2]-padding[a]-padding[a+2]));
  return {computed,boxModel:{borderSize,margin,border,padding,contentSize}};
}

function decodeNodes(rows, web) {
  const seen = new Set();
  const nodes = [];
  for (const row of rows) {
    const hasDetails = tuple(row,7);
    if (!tuple(row,5) && !tuple(row,6) && !hasDetails) return null;
    if (row.length > 5 && !(hasDetails && row[5] === null) &&
        !(natural(row[5]) && row[5] > 0 && row[5] < 2**48)) return null;
    const [node,parent,tag,disabled,layout] = row;
    if (!natural(node) || !node || seen.has(node) || !roles.has(tag) || typeof disabled !== 'boolean') return null;
    if (!seen.size ? parent !== 0 || tag !== 'main' : !seen.has(parent) || tag === 'main') return null;
    const entry = {node,parent,tag,role:roles.get(tag),disabled,bounds:null};
    if (row[5] != null) entry.sourceKey = row[5];
    if (hasDetails) {
      const details = decodeDetails(row[6]);
      if (!details || tag === '#text') return null;
      Object.assign(entry,details);
      if (row[6].length === 14) {
        if (!validStyleCodes(row[6][13])) return null;
        entry.styleCodes = row[6][13];
      }
      if (row[6].length === 13 || (row[6].length === 14 && row[6][12] !== null)) {
        const match = row[6][12];
        if ((!tuple(match,2) && !tuple(match,3)) || !natural(match[0]) || !match[0] || match[0]>32 ||
            !natural(match[1]) || match[1]>=2**match[0] || (match.length===3 &&
              (!natural(match[2]) || match[2]>=2**match[0] || (match[1]&match[2])!==0))) return null;
        entry.ruleMatch = match;
      }
    }
    if (layout !== null) {
      if (!tuple(layout,4)) return null;
      const [bounds,paintOrder,hitTestOrder,background] = layout;
      if (!vector(bounds,4) || bounds[2]<0 || bounds[3]<0) return null;
      if (web ? paintOrder !== null || hitTestOrder !== null : !natural(paintOrder) || !natural(hitTestOrder)) return null;
      if (background !== null && !rgba(background)) return null;
      Object.assign(entry,{bounds,paintOrder,hitTestOrder,background});
    }
    seen.add(node);
    nodes.push(entry);
  }
  return nodes;
}

export function parseWebTree(packet) {
  if (!tuple(packet,4) && !tuple(packet,5)) return null;
  const [frame,viewport,scroll,rows] = packet;
  if (!natural(frame) || !frame || !vector(viewport,2) || viewport.some(n=>n<=0) ||
      !vector(scroll,2) || !Array.isArray(rows) || !rows.length || rows.length>256) return null;
  const nodes = decodeNodes(rows,true);
  return scene({source:'dom',frame,viewport,scroll,nodes},packet[4]);
}
