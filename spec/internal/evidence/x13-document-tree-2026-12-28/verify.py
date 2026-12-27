"""실제 앱의 개발 조사 결과와 OS 및 Chrome의 관찰값을 대조한다."""
import json
import re
import xml.etree.ElementTree as ET
from pathlib import Path

root = Path(__file__).parent


def read(name):
    return (root / name).read_text()


def controls(data):
    return [n for n in data['nodes'] if n['tag'] in ('button', 'input')]


for device in ('xa','xi','xw'):
    stages = ['initial','edited','scroll']
    scenes = [json.loads(read(f'{device}-{stage}.json'))['data'] for stage in stages]
    initial, edited, scroll = scenes
    assert initial['revision'] < edited['revision'] < scroll['revision']
    assert len(initial['nodes']) == 12
    ids = [(n['node'],n['parent']) for n in initial['nodes']]
    for scene in scenes:
        assert [(n['node'],n['parent']) for n in scene['nodes']] == ids
    assert scroll['scroll'][1] > 0
    for before, after in zip(controls(initial), controls(scroll)):
        assert before['bounds'][1] - after['bounds'][1] == scroll['scroll'][1]
    private = ['83625','Studio','Ready','Clear','Name']
    text = read(f'{device}.jsonl') + json.dumps(scenes)
    if device != 'xw':
        text += read(f'{device}-tree.txt')
    assert not any(value in text for value in private)
    assert 'CLI MCP STALE ok' in read(f'{device}-mcp.log')
    print(device, len(ids), scroll['scroll'])
    if device == 'xw':
        for name, scene in zip(stages,scenes):
            assert [n['bounds'] for n in controls(scene)] == json.loads(json.loads(read(f'xw-{name}.txt')))
        continue
    assert json.loads(read(f'{device}-stale.json'))['error']['code'] == 'STALE'
    assert json.loads(read(f'{device}-failed.json'))['error']['code'] == 'STALE'
    resumed = json.loads(read(f'{device}-recovered.json'))['data']
    assert resumed['generation']==3 and resumed['pid']!=initial['pid'] and resumed['revision']>scroll['revision']
    for name, scene in [('initial',initial),('scroll',scroll)]:
        if device == 'xa':
            items = ET.parse(root / f'xa-{name}.xml').iter('node')
            actual = [list(map(int,re.findall('[0-9]+',n.get('bounds')))) for n in items
                      if n.get('class') in ('android.widget.EditText','android.widget.Button')]
            inset, height = 128, 2209
        else:
            actual = []
            for n in json.loads(read(f'xi-{name}.ax')):
                if n['AXLabel'] not in ('Name','Clear','Done'):
                    continue
                rect = n['frame']
                x,y = rect['x'],rect['y']
                actual.append([3*x,3*y,3*(x+rect['width']),3*(y+rect['height'])])
            inset, height = 62*3, 2334
        expected = []
        for node in controls(scene):
            x,y,w,h = node['bounds']
            if y+h > 0 and y < height:
                expected.append([x,max(0,y)+inset,x+w,min(y+h,height)+inset])
        assert len(expected)==len(actual), (expected,actual)
        assert all(abs(a-b)<=1 for row,obs in zip(expected,actual) for a,b in zip(row,obs)), (expected,actual)
    prior = json.loads(read(f'{device}-beforeOld.json'))['data']
    assert json.loads(read(f'{device}-old.json'))['error']['code'] == 'STALE'
    latest = json.loads(read(f'{device}-afterOld.json'))['data']
    assert latest['pid']==prior['pid'] and latest['frame']>prior['frame']
    assert latest['revision']>prior['revision']
