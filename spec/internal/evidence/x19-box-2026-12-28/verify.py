"""별도 프로세스에서 얻은 Chrome 결과와 CLI·MCP 보고를 재검사한다."""
from pathlib import Path
import json
import re

base = Path(__file__).parent


def read(file):
    return json.loads((base / file).read_text())


def close(actual, expected, tolerance=0.02):
    assert len(actual) == len(expected)
    assert all(abs(x-y) <= tolerance for x, y in zip(actual, expected)), (actual, expected)


for platform, scale in [('web', 1), ('android', 2.625), ('ios', 3)]:
    for tool in ['vite', 'rspack']:
        report = read(f'{platform}-{tool}/observations.json')
        generation = 1
        revision = 0
        for stage in ['before', 'first', 'reload', 'second']:
            d = report[stage]
            assert d['tree'] == d['mcp'] and d['item'] == d['selected']
            scene = d['tree']['data']
            if stage == 'reload':
                generation += 1
            assert scene['generation'] == generation and scene['revision'] > revision
            assert scene.get('scale', 1) == scale and scene['platform'] == platform
            revision = scene['revision']
            if stage in ['before', 'reload']:
                assert d['item']['error']['code'] == 'STALE' and 'selected' not in scene
                continue
            assert d['stale'] == d['outdated'] and d['stale']['error']['code'] == 'STALE'
            phase = 'before' if stage == 'first' else 'after'
            oracle = read(f'oracle-{phase}-{scale}.json')
            assert oracle['scale'] == scale
            node, = d['item']['data']['nodes']
            assert node['node'] == scene['selected'] and node in scene['nodes']
            assert node['location'] == dict(file='App.jsx', line=7, column=5)
            box = node['boxModel']
            for key in ['borderSize', 'border', 'margin', 'padding']:
                close(box[key], oracle[key])
            close([n / scale for n in node['bounds'][2:]], oracle['borderSize'])
            expected = [260, 50] if stage == 'first' else [230, 42]
            delta = 2 * ((2 if stage == 'first' else 3) - oracle['border'][0])
            close(box['contentSize'], [n + delta for n in expected])
            style = node['computed']
            for key in ['display', 'boxSizing', 'position', 'fontSize']:
                assert style[key] == oracle[key]
            close(style['color'], [int(x)/255 for x in re.findall(r'\d+', oracle['color'])]+[1], 1/255)
            print(platform, tool, phase, box['contentSize'])

assert read('emulation.json')['border'] == '2px'
assert read('initial-android.json')['boxModel']['border'][0] < 2
large = read('large.json')['data']
assert len(large['nodes']) == 256 and all('computed' not in x for x in large['nodes'])
assert any(x['node'] == large['selected'] and 'location' in x for x in large['nodes'])
assert read('extra.json')['error']['code'] == 'STALE'
