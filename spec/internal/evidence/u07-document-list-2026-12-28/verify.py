"""실행 결과의 행 위치와 잘린 접근성 사각형을 독립적으로 합산한다."""
import json
import re
import xml.etree.ElementTree as ET
from pathlib import Path

root = Path(__file__).parent


def rows(selected):
    top = 0
    for number in range(1, 10001):
        size = (72 if number % 2 else 96) + (48 if selected == number else 0)
        yield number, top, top + size
        top += size


for stage, web in json.loads((root / 'web.json').read_text()).items():
    selected = 70 if stage in ('selected', 'end', 'resize', 'return') else None
    intervals = list(rows(selected))
    visible = [i for i, a, b in intervals if a < web['y'] + web['height'] and b > web['y']]
    window = intervals[max(visible[0] - 3, 0):visible[-1] + 2]
    assert web['total'] == intervals[-1][-1]
    assert web['ids'] == [i for i, _, _ in window]
    assert web['ys'] == [a + 6 - web['y'] for _, a, _ in window]
    if stage == 'selected':
        assert web['selected'] == '선택한 항목 70'
    print(stage, web['n'], web['ids'][0], web['ids'][-1])

for device, dpi, inset, surface, expanded in [('a', 2.625, 128, 2209, 35), ('i', 3, 62, 2334, 28)]:
    for stage in ('start', 'fast', 'stop', 'selected', 'back', 'return'):
        # 중단한 Android 드래그는 종료 로그가 없다. 다음 탭에서 기록한 위치를 이전 트리와 대조한다.
        report = 'selected' if device == 'a' and stage == 'stop' else stage
        log = (root / f'{device}-{report}.log').read_text()
        scroll = int(re.search('page_scroll_px=0,([0-9]+)', log)[1])
        selected = expanded if stage in ('selected', 'back', 'return') else None
        if stage in ('start', 'return'):
            assert scroll == 0
        if stage == 'fast':
            assert scroll > (1760 if device == 'a' else 1806)
        if device == 'a':
            nodes = ET.parse(root / f'a-{stage}.xml').iter('node')
            actual = [(v.get('content-desc'), *map(int,re.findall('[0-9]+',v.get('bounds'))[1::2]))
                      for v in nodes if v.get('content-desc')]
        else:
            data = json.loads((root / f'i-{stage}.json').read_text())[1:]
            actual = [(v['AXLabel'],v['frame']['y'],v['frame']['y']+v['frame']['height']) for v in data]
        expected = []
        factor = 1 if device == 'a' else dpi
        for number, top, end in rows(selected):
            if top * dpi >= scroll + surface:
                break
            button_end = top + (66 if number % 2 else 90)
            controls = [(f'플레이리스트 {number}',top+6,button_end)]
            if number == selected:
                controls.append((f'선택한 항목 {number}',button_end,button_end+48))
            for label, a, b in controls:
                lo, hi = max(0, a*dpi-scroll), min(surface,b*dpi-scroll)
                if hi > lo:
                    expected.append((label,inset+lo/factor,inset+hi/factor))
        assert len(actual) == len(expected), (stage,actual,expected)
        for (name,a,b),(label,lo,hi) in zip(actual,expected):
            assert label == name and max(abs(a-lo),abs(b-hi))*factor <= 1, (stage,name,a,b,label,lo,hi)
        print(device, stage, scroll, len(actual))
