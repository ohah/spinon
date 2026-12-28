export function find(parent, id) {
  if (parent.nodeType === 1 && parent.getAttribute('id') === id) return parent;
  for (let c = parent.firstChild; c; c = c.nextSibling) {
    const found = find(c,id);
    if (found) return found;
  }
}

export function read(el) {
  if (el.nodeType === 3) return el.nodeValue;
  const attrs = {};
  for (const name of ['alt','class','disabled','href','id','src','type','value']) {
    const value = name === 'value' && el.localName === 'input' && typeof el.value === 'string'
      ? el.value : el.getAttribute(name);
    if (value !== null) attrs[name] = value;
  }
  const children = [];
  for (let c = el.firstChild; c; c = c.nextSibling) {
    if (c.nodeType !== 8 && !(c.nodeType === 3 && !c.nodeValue)) children.push(read(c));
  }
  return [el.nodeName,attrs,children];
}
