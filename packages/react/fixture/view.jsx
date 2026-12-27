function Form({ updated, click }) {
  const keys = updated ? ['c', 'd', 'a'] : ['a', 'b', 'c'];
  return <div id="app" className={updated ? undefined : 'card'}>
    <button disabled={!updated} onClick={click}>확인</button>
    왼쪽<span className={updated ? 'new' : 'old'}>{updated ? '변경' : '처음'}</span>오른쪽
    <p>문단</p>
    <input type="text" value={updated ? '둘' : '하나'} disabled />
    <img src="/local.png" alt={updated ? undefined : '설명'} />
    <a href={updated ? '/next' : '/start'} onClick={updated ? undefined : click}>링크</a>
    <ul>{keys.map(key => <li id={key} key={key}>{key}</li>)}</ul>
  </div>;
}

function snapshot(node) {
  if (node.nodeType === 3) return node.nodeValue;
  const attrs = {};
  for (const key of ['alt', 'class', 'disabled', 'href', 'id', 'src', 'type', 'value']) {
    const value = node.getAttribute(key);
    if (value !== null) attrs[key] = value;
  }
  const children = [];
  for (let child = node.firstChild; child; child = child.nextSibling) children.push(snapshot(child));
  return [node.nodeName, attrs, children];
}

function find(node, id) {
  if (node.nodeType === 1 && node.getAttribute('id') === id) return node;
  for (let child = node.firstChild; child; child = child.nextSibling) {
    const match = find(child, id);
    if (match) return match;
  }
  return null;
}

export function exercise(render, first) {
  const calls = [];
  const click = () => calls.push('old');
  render(<Form updated={false} click={click} />);
  const trace = [snapshot(first())];
  const kept = find(first(), 'c');
  render(<Form updated click={click} />);
  if (!kept || find(first(), 'c') !== kept || find(first(), 'b')) throw Error('목록 동일성');
  trace.push(snapshot(first()));
  return {
    trace, calls,
    replace() { render(<Form updated click={() => calls.push('new')} />); },
    check() { if (calls.join() !== 'new') throw Error('클릭 처리기 교체 실패'); },
  };
}
