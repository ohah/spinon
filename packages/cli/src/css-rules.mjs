import postcss from 'postcss';

// 선언의 원문·선택자는 개발 서버에만 둔다. 같은 우선순위의 단순 선택자 목록만 받는다.
function specificity(selector) {
  if (selector === '*') return 0;
  if (/^[a-zA-Z][a-zA-Z0-9_-]*$/.test(selector)) return 1;
  if (/^\.[a-zA-Z_][a-zA-Z0-9_-]*$/.test(selector)) return 2;
  if (/^#[a-zA-Z_][a-zA-Z0-9_-]*$/.test(selector)) return 3;
  return -1;
}

const properties = new Map([
  ['color', [/^#[\da-f]{6}$/i, (style,value) => style.color?.every((c,i)=>
    Math.abs(c-(i===3 ? 1 : parseInt(value.slice(1+i*2,3+i*2),16)/255)) < 0.00001)]],
  ['font-size', [/^\d+(?:\.\d+)?px$/, (style,value) => style.fontSize===parseFloat(value)]],
  ['opacity', [/^(?:0(?:\.\d+)?|1(?:\.0+)?)$/, (style,value) =>
    style.opacity!=null && Math.abs(style.opacity-Number(value))<0.00001]],
  ['box-sizing', [/^(?:content-box|border-box)$/, (style,value) => style.boxSizing===value]],
  ['display', [/^(?:inline|block|inline-block|grid|flex|none)$/, (style,value) => style.display===value]],
  ['position', [/^(?:static|fixed|relative|absolute|sticky)$/, (style,value) => style.position===value]],
  ['pointer-events', [/^(?:auto|none)$/, (style,value) => style.pointerEvents===value]],
]);

export function ruleTable(css) {
  if (!css || css.length>65536 || css.includes('\\')) return null;
  try {
    const rules = postcss.parse(css).nodes.filter(n=>n.type!=='comment');
    if (!rules.length || rules.length>32) return null;
    const entries = [];
    const blocked = new Set();
    for (const [index,rule] of rules.entries()) {
      if (rule.type!=='rule') return null;
      const weights = rule.selectors.map(specificity);
      if (!weights.length || weights.some(w=>w<0 || w!==weights[0])) return null;
      for (const decl of rule.nodes) {
        if (decl.type==='comment') continue;
        if (decl.type!=='decl') return null;
        const property = decl.prop.toLowerCase();
        if (property==='all' || property.startsWith('animation') || property.startsWith('transition')) return null;
        if (property==='font') blocked.add('font-size');
        if (!properties.has(property)) continue;
        if (!properties.get(property)[0].test(decl.value)) blocked.add(property);
        const {line,column} = decl.source.start;
        entries.push({index,weight:weights[0],property,value:decl.value,important:!!decl.important,line,column});
        if (entries.length>128) return null;
      }
    }
    return {count:rules.length,entries:entries.filter(e=>!blocked.has(e.property))};
  } catch {
    // CSS 진단이 실패해도 앱의 원래 스타일 처리와 빌드를 계속한다.
    return null;
  }
}

export function explainRules(table, match, node) {
  if (!table || !match || !node.computed || match[0]!==table.count) return;
  const applies = entry => (match[1] & (1<<entry.index)) !== 0;
  const winners = new Map();
  for (const entry of table.entries) {
    if (!applies(entry)) continue;
    const old = winners.get(entry.property);
    if (!old || (old.important===entry.important ? entry.weight>=old.weight : entry.important)) {
      winners.set(entry.property,entry);
    }
  }
  const result = [];
  for (const entry of table.entries) {
    const {property,line,column,important} = entry;
    const winner = winners.get(property);
    if (!winner || !properties.get(property)[1](node.computed,winner.value)) continue;
    const status = !applies(entry) ? 'unmatched' : entry===winner ? 'winner' : 'overridden';
    const record = {file:'App.css',line,column,property,important,status};
    if (status==='overridden') record.reason = winner.important!==important ? 'importance'
      : winner.weight!==entry.weight ? 'specificity' : 'order';
    result.push(record);
  }
  if (result.length) return result;
}
