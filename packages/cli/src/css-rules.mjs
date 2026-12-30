import postcss from 'postcss';

// 실제 일치는 브라우저와 Stylo가 결정한다. 이쪽은 지원하는 문법에서만
// 명시도를 구한다. 토큰 한도를 128개로 두므로 세 자리 사이의 올림이 없다.
export function specificity(selector) {
  if (!selector || selector.length>4096 || /[^\t\n\r\f -~]/.test(selector)) return null;
  let index=0,tokens=0;
  const take=re=>{
    re.lastIndex=index;
    const result=re.exec(selector);
    if (!result) return null;
    index=re.lastIndex;
    return result[0];
  };
  const space=()=>take(/[ \t\n\r\f]+/y);
  function position(name,depth) {
    space();
    // 일치는 엔진이 판정한다. 계수와 상수는 각각 여섯 자리까지 허용한다.
    const expression=take(/(?:odd|even|[+-]?[0-9]{0,6}n(?:[ \t\n\r\f]*[+-][ \t\n\r\f]*[0-9]{1,6})?|[+-]?[0-9]{1,6})/iy);
    if (!expression) return null;
    const gap=space();
    if (take(/\)/y)) return 256;
    if (!gap || !/child\($/i.test(name) || !take(/of/iy) || !space()) return null;
    const inner=list(depth+1);
    return inner!==null && take(/\)/y) ? 256+inner : null;
  }
  function compound(depth) {
    const type=take(/(?:[a-zA-Z][a-zA-Z0-9_-]*|\*)/y);
    const start=index;
    let weight=0;
    if (type) {
      tokens++;
      if (type!=='*') weight=1;
    }
    while (tokens<=128) {
      if (take(/#[a-zA-Z_][a-zA-Z0-9_-]*/y)) weight+=65536;
      else if (take(/\.[a-zA-Z_][a-zA-Z0-9_-]*/y) ||
        take(/\[[a-zA-Z_][a-zA-Z0-9_-]*(?:=(?:"[a-zA-Z0-9_-]*"|'[a-zA-Z0-9_-]*'|[a-zA-Z_][a-zA-Z0-9_-]*))?\]/y) ||
        take(/:(?:(?:first|last|only)-(?:child|of-type)|active|disabled|enabled|read-only|read-write|placeholder-shown|focus(?:-visible|-within)?|empty|root)(?![a-zA-Z0-9_-])/iy)) {
        weight+=256;
      } else {
        const nth=take(/:nth-(?:last-)?(?:child|of-type)\(/iy);
        if (nth) {
          const value=position(nth,depth);
          if (value===null) return null;
          weight+=value;
        } else {
          const fn=take(/:(?:where|is|not)\(/y);
          if (!fn) break;
          const inner=list(depth+1);
          if (inner===null || !take(/\)/y)) return null;
          if (fn!==':where(') weight+=inner;
        }
      }
      tokens++;
    }
    return tokens>128 || (!type && start===index) ? null : weight;
  }
  function complex(depth) {
    space();
    let sum=0;
    for (;;) {
      const weight=compound(depth);
      if (weight===null) return null;
      sum+=weight;
      const gap=space();
      if (index===selector.length || ',)'.includes(selector[index])) return sum;
      if (take(/[>+~]/y)) space();
      else if (!gap) return null;
    }
  }
  function list(depth) {
    if (depth>4) return null;
    let max=null;
    do {
      const value=complex(depth);
      // 최상위 목록은 어느 항목이 맞았는지 비트 하나로 구분할 수 없다.
      if (value===null || (!depth && max!==null && value!==max)) return null;
      max=Math.max(max??0,value);
    } while (take(/,/y));
    return max;
  }
  const result=list(0);
  return index===selector.length ? result : null;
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
    const rules=[];
    let groups=0,conditional=0;
    function flatten(nodes,depth) {
      if (!nodes || depth>4) return false;
      const before=rules.length;
      for (const item of nodes) {
        if (item.type==='comment') continue;
        if (item.type==='atrule') {
          if (item.name.toLowerCase()!=='media' || ++groups>32 ||
              !/^\(\s*(?:min|max)-(?:width|height)\s*:\s*[0-9]{1,6}px\s*\)$/i.test(item.params) ||
              !flatten(item.nodes,depth+1)) return false;
        } else {
          if (rules.length>=32 || item.type!=='rule') return false;
          if (depth) conditional|=1<<rules.length;
          rules.push(item);
        }
      }
      return rules.length>before;
    }
    if (!flatten(postcss.parse(css).nodes,0)) return null;
    const entries = [];
    const blocked = new Set();
    for (const [index,rule] of rules.entries()) {
      if (rule.type!=='rule') return null;
      const weight=specificity(rule.raws.selector?.raw ?? rule.selector);
      if (weight===null) return null;
      for (const decl of rule.nodes) {
        if (decl.type==='comment') continue;
        if (decl.type!=='decl') return null;
        const property = decl.prop.toLowerCase();
        if (property==='all' || property.startsWith('animation') || property.startsWith('transition')) return null;
        if (property==='font') blocked.add('font-size');
        if (!properties.has(property)) continue;
        if (!properties.get(property)[0].test(decl.value)) blocked.add(property);
        const {line,column} = decl.source.start;
        entries.push({index,weight,property,value:decl.value,important:!!decl.important,line,column});
        if (entries.length>128) return null;
      }
    }
    return {count:rules.length,conditional:conditional>>>0,entries:entries.filter(e=>!blocked.has(e.property))};
  } catch {
    // CSS 진단이 실패해도 앱의 원래 스타일 처리와 빌드를 계속한다.
    return null;
  }
}

function sameRules(table,match) {
  return table && match && table.count===match[0] && match.length===(table.conditional?3:2) &&
    !(match[2] & ~table.conditional) && !(match[2] & match[1]);
}

const applies=(match,entry)=>(match[1] & (1<<entry.index)) !== 0;

function winningEntries(table,match) {
  const winners = new Map();
  for (const entry of table.entries) {
    if (!applies(match,entry)) continue;
    const old = winners.get(entry.property);
    if (!old || (old.important===entry.important ? entry.weight>=old.weight : entry.important)) {
      winners.set(entry.property,entry);
    }
  }
  return winners;
}

export function explainRules(table, match, node) {
  if (!sameRules(table,match) || !node.computed) return;
  const winners=winningEntries(table,match);
  const result = [];
  for (const entry of table.entries) {
    const {property,line,column,important} = entry;
    const winner = winners.get(property);
    if (!winner || !properties.get(property)[1](node.computed,winner.value)) continue;
    const status = match[2] & (1<<entry.index) ? 'inactive' : !applies(match,entry) ? 'unmatched' : entry===winner ? 'winner' : 'overridden';
    const record = {file:'App.css',line,column,property,important,status};
    if (status==='overridden') record.reason = winner.important!==important ? 'importance'
      : winner.weight!==entry.weight ? 'specificity' : 'order';
    result.push(record);
  }
  if (result.length) return result;
}

// 이 경로에는 UA가 독립적인 글꼴이나 색을 지정할 수 있는 폼·링크를 포함하지 않는다.
const textContainers=new Set(['div','span','p','ul','li','main']);
export function inheritedRules(table,selected,nodes) {
  if (!table || !selected?.ruleMatch) return;
  const byId=new Map(nodes.map(n=>[n.node,n]));
  const pending=new Set(['color','font-size']);
  const path=[];
  const inherited=[];
  for (let node=selected;node && pending.size && path.length<nodes.length;node=byId.get(node.parent)) {
    if (!textContainers.has(node.tag) || !node.computed || !sameRules(table,node.ruleMatch) ||
        node.ruleMatch[2]!==selected.ruleMatch[2]) break;
    path.push(node);
    const winners=winningEntries(table,node.ruleMatch);
    for (const property of pending) {
      const entry=winners.get(property);
      if (!entry) continue;
      // 첫 지정값이 불확실해도 그 위 조상의 같은 값을 출처로 추정하지 않는다.
      pending.delete(property);
      if (node===selected || !path.every(n=>properties.get(property)[1](n.computed,entry.value))) continue;
      const {line,column,important}=entry;
      inherited.push({file:'App.css',property,line,column,important,from:node.node,depth:path.length-1});
    }
  }
  if (inherited.length) return inherited;
}
