const c125Nodes = Object.create(null);

function c125Node(parent, id, style, tagName = 'div', includeMarker = true) {
  if (c125Nodes[id]) throw new Error('C12.5 fixture node ID가 중복되었습니다: ' + id);
  const element = document.createElement(tagName);
  element.setAttribute('id', id);
  if (includeMarker) element.setAttribute('data-c12-5-node', '');
  element.setAttribute('style', 'box-sizing:border-box;' + style);
  parent.appendChild(element);
  if (includeMarker) c125Nodes[id] = element;
  return element;
}

const html = c125Node(
  document,
  'html-root',
  'display:block;width:360px;height:260px;margin:0;overflow:hidden',
  'html',
  false,
);
const body = c125Node(
  html,
  'body-root',
  'display:block;width:360px;height:260px;margin:0;overflow:hidden',
  'body',
  false,
);

const outer = c125Node(
  body,
  'outer',
  'position:absolute;left:16px;top:16px;width:328px;height:228px;overflow:auto;border:2px solid #111;padding:8px',
);
const outerContent = c125Node(
  outer,
  'outer-content',
  'position:relative;width:288px;height:560px',
);
c125Node(outerContent, 'before-inner', 'height:48px;background-color:#ddd');
const inner = c125Node(
  outerContent,
  'inner',
  'width:260px;height:148px;overflow:auto;border:2px solid #333;padding:6px',
);
const innerContent = c125Node(
  inner,
  'inner-content',
  'position:relative;width:224px;height:360px',
);
c125Node(innerContent, 'before-section', 'height:36px;background-color:#bbb');
const section = c125Node(
  innerContent,
  'section',
  'position:relative;width:224px;height:176px;background-color:#f5f5f5',
);
c125Node(
  section,
  'sticky',
  'position:sticky;top:8px;right:auto;bottom:auto;left:auto;width:180px;height:28px;background-color:#db3344',
);
c125Node(innerContent, 'section-after', 'height:132px;background-color:#cde');
c125Node(innerContent, 'inner-tail', 'height:148px;background-color:#edf');
c125Node(outerContent, 'outer-tail', 'height:240px;background-color:#def');

globalThis.spinonC125Nodes = c125Nodes;
globalThis.spinonC125SetParentContentEdge = function () {
  c125Nodes.section.setAttribute(
    'style',
    'box-sizing:border-box;position:relative;width:224px;height:176px;padding-bottom:12px;border-bottom:2px solid #333;background-color:#f5f5f5',
  );
  return { parent: 'section', paddingBottom: 12, borderBottom: 2 };
};
globalThis.spinonC125AddDescendants = function () {
  const child = c125Node(c125Nodes.sticky, 'child',
    'width:96px;height:20px;overflow:clip;background-color:#249b75');
  c125Node(child, 'grandchild',
    'position:relative;left:12px;top:4px;width:56px;height:22px;background-color:#3355dd');
  c125Node(c125Nodes.sticky, 'sibling', 'width:108px;height:8px;background-color:#ffb833');
  return { nodeCount: Object.keys(c125Nodes).length };
};
globalThis.spinonC125AddStickySibling = function () {
  const second = c125Node(c125Nodes.section, 'second',
    'position:sticky;top:16px;width:112px;height:24px;overflow:clip;background-color:#7024be');
  c125Node(second, 'second-child',
    'position:relative;left:12px;top:8px;width:48px;height:18px;background-color:#12aa88');
  return { nodeCount: Object.keys(c125Nodes).length };
};
globalThis.spinonC125SetBottom = function () {
  const setStyle = (id, style) => c125Nodes[id].setAttribute('style', 'box-sizing:border-box;' + style);
  setStyle('inner-content', 'position:relative;width:224px;height:448px');
  setStyle('before-section', 'height:124px;background-color:#bbb');
  setStyle('section',
    'position:relative;width:224px;height:176px;padding-top:10px;border-top:2px solid #333;padding-bottom:12px;border-bottom:2px solid #333;background-color:#f5f5f5');
  setStyle('sticky', 'position:sticky;top:auto;bottom:8px;width:180px;height:28px;background-color:#db3344');
  const spacer = c125Node(c125Nodes.section, 'spacer', 'height:100px;background-color:#cbb');
  c125Nodes.section.insertBefore(spacer, c125Nodes.sticky);
  return { nodeCount: Object.keys(c125Nodes).length };
};
globalThis.spinonC125SetNested = function () {
  const setStyle = (id, style) => c125Nodes[id].setAttribute('style', 'box-sizing:border-box;' + style);
  html.setAttribute('style', 'box-sizing:border-box;display:block;width:360px;height:260px;margin:0;overflow:hidden;background-color:#000');
  setStyle('sticky', 'position:sticky;top:8px;width:130px;height:80px;overflow:clip;background-color:#db3344');
  setStyle('child', 'position:sticky;top:28px;width:156px;height:26px;overflow:clip;background-color:#249b75');
  setStyle('grandchild', 'position:relative;left:96px;top:6px;width:56px;height:30px;background-color:#3355dd');
  setStyle('sibling', 'width:120px;height:14px;background-color:#ffb833');
  return { nodeCount: Object.keys(c125Nodes).length };
};

globalThis.spinonC125SetScroller = function () {
  globalThis.spinonC125SetNested();
  c125Nodes.child.setAttribute('style', 'box-sizing:border-box;width:144px;height:50px;overflow:auto;border:2px solid #773399;padding:4px;background-color:#249b75');
  c125Nodes.grandchild.setAttribute('style', 'box-sizing:border-box;position:relative;left:18px;top:14px;width:176px;height:86px;background-color:#3355dd');
  return { nodeCount: Object.keys(c125Nodes).length };
};

globalThis.spinonC125SetInner = function () {
  globalThis.spinonC125SetScroller();
  const pin = c125Node(c125Nodes.grandchild, 'pin',
    'position:sticky;top:6px;width:128px;height:20px;overflow:clip;background-color:#7024be');
  c125Node(pin, 'mark',
    'position:relative;left:14px;top:8px;width:84px;height:16px;background-color:#12aa88');
  c125Node(c125Nodes.child, 'tail', 'width:100px;height:54px;background-color:#9c5410');
  return { nodeCount: Object.keys(c125Nodes).length };
};

globalThis.spinonC125SetMulti = () => c125SetEdges('top:8px;bottom:12px;left:8px;right:8px;');
globalThis.spinonC125SetPercent = () => c125SetEdges('top:25%;bottom:50%;left:25%;right:25%;');
globalThis.spinonC125SetNegative = () => c125SetEdges('top:-12px;bottom:-12px;left:-25%;right:-18px;');

globalThis.spinonC125SetEdges = () => c125SetEdges(
  'top:8px;bottom:12px;left:8px;right:8px;',
  'width:120px;height:48px;padding:4px 6px 10px 8px;border:2px solid #6234b6;border-width:2px 4px 4px 2px;');

function c125SetEdges(insets, box = 'width:100px;height:28px;') {
  c125SetHorizontal(true);
  c125Nodes['inner-content'].setAttribute('style',
    'box-sizing:border-box;position:relative;width:600px;height:428px');
  c125Nodes.section.setAttribute('style',
    'box-sizing:border-box;position:relative;width:380px;height:244px;margin-left:88px;' +
    'padding:4px 12px 12px 10px;border:2px solid #333;background-color:#f5f5f5');
  c125Nodes.sticky.setAttribute('style',
    'box-sizing:border-box;position:sticky;' + insets +
    'margin-left:auto;margin-right:auto;' + box + 'background-color:#db3344');
  const spacer = c125Node(c125Nodes.section, 'spacer', 'height:100px;background-color:#cbb');
  c125Nodes.section.insertBefore(spacer, c125Nodes.sticky);
  return { nodeCount: Object.keys(c125Nodes).length };
}

function c125SetHorizontal(right) {
  const setStyle = (id, style) => c125Nodes[id].setAttribute('style', 'box-sizing:border-box;' + style);
  html.setAttribute('style', 'box-sizing:border-box;display:block;width:360px;height:260px;margin:0;overflow:hidden;' +
    (right ? 'background-color:#000' : ''));
  setStyle('inner', 'width:260px;height:148px;overflow:auto;border:2px solid #333;padding:' +
    (right ? '6px 9px 6px 3px' : '6px'));
  setStyle('outer-content', 'position:relative;width:540px;height:560px');
  setStyle('inner-content', 'position:relative;width:600px;height:360px');
  setStyle('section',
    'position:relative;width:300px;height:176px;margin-left:' + (right ? '200px' : '48px') + ';padding-left:10px;border-left:2px solid #333;padding-right:12px;border-right:2px solid #333;background-color:#f5f5f5');
  setStyle('sticky', 'position:sticky;' + (right ? 'right:8px;margin-left:auto;' : 'left:8px;') +
    'width:100px;height:28px;background-color:#db3344');
  setStyle('child', 'width:72px;height:20px;overflow:clip;background-color:#249b75');
  setStyle('grandchild', 'position:relative;left:42px;top:4px;width:50px;height:22px;background-color:#3355dd');
  setStyle('sibling', 'width:88px;height:8px;background-color:#ffb833');
  return { nodeCount: Object.keys(c125Nodes).length };
}
globalThis.spinonC125SetLeft = () => c125SetHorizontal(false);
globalThis.spinonC125SetRight = () => c125SetHorizontal(true);
({ nodeCount: Object.keys(c125Nodes).length, stickyId: c125Nodes.sticky.id });
