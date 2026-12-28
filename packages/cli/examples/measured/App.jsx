import {useState} from 'react';
import {VirtualList} from '@spinon/react/virtual-list';

const estimates = Array(10_000).fill(80);

export default function App() {
  const [selected, select] = useState(null);
  return <VirtualList measure heights={estimates} renderRow={i => {
    const expanded = selected === i;
    return <div className="row">
      <button className={(i % 2 ? 'long' : 'short') + (expanded ? ' active' : '')}
        onClick={() => select(expanded ? null : i)}>{'곡 ' + (i + 1)}</button>
      {expanded && <p>{'선택 ' + (i + 1)}</p>}
    </div>;
  }}/>;
}
