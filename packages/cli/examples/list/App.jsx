import { useMemo, useState } from 'react';
import { VirtualList } from '@spinon/react/virtual-list';

export default function App() {
  const [selected, select] = useState(null);
  const heights = useMemo(() => Array.from({length: 10_000}, (_, i) =>
    (i % 2 ? 96 : 72) + (selected === i ? 48 : 0)), [selected]);
  return <VirtualList heights={heights} renderRow={i => {
    const expanded = selected === i;
    return <div className="row">
      <button className={(i % 2 ? 'long' : 'short') + (expanded ? ' active' : '')}
        onClick={() => select(expanded ? null : i)}>플레이리스트 {i + 1}</button>
      {expanded && <p>선택한 항목 {i + 1}</p>}
    </div>;
  }} />;
}
