import { createElement as h, useLayoutEffect, useMemo, useRef, useState } from 'react';

// 행 경계의 단위는 CSS 픽셀이다. 레이아웃의 단정도 부동소수점에서도 정수 위치를 보존한다.
export function rowOffsets(heights) {
  if (!Array.isArray(heights)) throw new TypeError('행 높이 배열이 필요합니다');
  const offsets = [0];
  for (const height of heights) {
    const previous = offsets.at(-1);
    if (!Number.isSafeInteger(height) || height < 1 || previous + height > 16_777_215) {
      throw new RangeError('행 높이는 양의 정수이고 전체는 16,777,215px 이하여야 합니다');
    }
    offsets.push(previous + height);
  }
  return offsets;
}

// 끝이 화면 윗변을 넘는 첫 행부터 시작이 아랫변에 닿는 행 직전까지 포함한다.
export function visibleRows(offsets, top, height, overscan) {
  if (!Number.isSafeInteger(overscan) || overscan < 0) throw new RangeError('여유 행 수가 잘못됐습니다');
  const count = offsets.length - 1;
  const total = offsets[count];
  const y = Math.max(0, Math.min(top, total - height));
  const bound = (index, limit) => {
    let low = 0, high = count;
    while (low < high) {
      const mid = (low + high) >>> 1;
      if (offsets[mid + index] < limit || (index && offsets[mid + index] === limit)) low = mid + 1;
      else high = mid;
    }
    return low;
  };
  const start = Math.max(0, bound(1, y) - overscan);
  const end = Math.min(count, bound(0, y + height) + overscan);
  return {start, end, before: offsets[start], after: total - offsets[end]};
}

const indexKey = index => index;
const web = typeof window !== 'undefined' && typeof window.addEventListener === 'function';

export function VirtualList({heights, itemKey = indexKey, renderRow, overscan = 2}) {
  const offsets = useMemo(() => rowOffsets(heights), [heights]);
  const view = useRef({top: 0, height: 0});
  const [, refresh] = useState(0);
  const {top, height} = view.current;
  const {start, end, before, after} = visibleRows(offsets, top, height, overscan);
  const update = (top, height) => {
    view.current = {top, height};
    const next = visibleRows(offsets, top, height, overscan);
    if (next.start !== start || next.end !== end) refresh(value => value + 1);
  };
  useLayoutEffect(() => {
    if (!web) return;
    const sync = () => update(window.scrollY, window.innerHeight);
    sync();
    window.addEventListener('scroll', sync);
    window.addEventListener('resize', sync);
    return () => {
      window.removeEventListener('scroll', sync);
      window.removeEventListener('resize', sync);
    };
  }, [offsets, start, end, overscan]);

  const rows = [];
  const keys = new Set();
  for (let i = start; i < end; i++) {
    const key = String(itemKey(i));
    if (keys.has(key)) throw new TypeError('중복된 행 키입니다');
    keys.add(key);
    rows.push(h('div', {key, style: {height: heights[i]}}, renderRow(i)));
  }
  return h('div', web ? null : {onViewportChange: update},
    h('div', {style: {height: before}}), rows, h('div', {style: {height: after}}));
}
