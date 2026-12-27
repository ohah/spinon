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
      !natural(submitUs) || (!tuple(tree,6) && !tuple(tree,7))) return null;
  const [document,render,scale,viewport,scroll,rows] = tree;
  if (!natural(document) || !natural(render) || !Number.isFinite(scale) || scale <= 0 ||
      !vector(viewport,2) || viewport.some(n=>n<=0) || !vector(scroll,2) ||
      !Array.isArray(rows) || rows.length < 1 || rows.length > 256) return null;
  const nodes = decodeNodes(rows,false);
  return scene({pid,source:'gpu-submit',frame,submitUs,document,render,scale,viewport,scroll,nodes},tree[6]);
}

function scene(tree, selected) {
  if (!tree.nodes) return null;
  if (selected === undefined || selected === 0) return tree;
  if (!natural(selected) || !tree.nodes.some(n=>n.node === selected && n.tag !== '#text')) return null;
  return {...tree,selected};
}

function decodeNodes(rows, web) {
  const seen = new Set();
  const nodes = [];
  for (const row of rows) {
    if (!tuple(row,5) && !(tuple(row,6) && natural(row[5]) && row[5] > 0 && row[5] < 2**48)) return null;
    const [node,parent,tag,disabled,layout] = row;
    if (!natural(node) || !node || seen.has(node) || !roles.has(tag) || typeof disabled !== 'boolean') return null;
    if (!seen.size ? parent !== 0 || tag !== 'main' : !seen.has(parent) || tag === 'main') return null;
    const entry = {node,parent,tag,role:roles.get(tag),disabled,bounds:null};
    if (row.length === 6) entry.sourceKey = row[5];
    if (layout !== null) {
      if (!tuple(layout,4)) return null;
      const [bounds,paintOrder,hitTestOrder,background] = layout;
      if (!vector(bounds,4) || bounds[2]<0 || bounds[3]<0) return null;
      if (web ? paintOrder !== null || hitTestOrder !== null : !natural(paintOrder) || !natural(hitTestOrder)) return null;
      if (background !== null && (!vector(background,4) || background.some(c=>c<0 || c>1))) return null;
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
