"""프로세스, 노드, 스크롤과 실제 앱의 색상 및 웹 문서 표식을 검사한다."""
import json
from pathlib import Path

root = Path(__file__).parent


def read(name):
    return json.loads((root / (name+'.json')).read_text())


for platform in ['sa','si','sw']:
    stages = [read(f'{platform}-style{i}')['data'] for i in range(6)]
    assert [s['generation'] for s in stages]==[1,2,2,3,4,5]
    assert stages[0]['scroll']==stages[1]['scroll'] and stages[1]['scroll'][1]>0
    assert stages[2]['scroll']==[0,0]
    assert read(platform+'-style-error')['data']['generation']==2
    for s in stages[1:4]:
        assert [n['node'] for n in s['nodes']]==[n['node'] for n in stages[0]['nodes']]
    colors = [[tuple(round(c*255) for c in n['background']) for n in s['nodes'] if n['tag']=='button'] for s in stages]
    assert colors[0][1]==(18,66,63,255) and colors[1][1]==(148,48,80,255)
    assert colors[3][0]==(0,83,62,255)
    events = read(platform+'-events')
    assert any(e.get('code')=='PROJECT' for e in events)
    if platform!='sw':
        assert len({s['pid'] for s in stages[:4]})==1
        assert len({s['pid'] for s in stages[3:]})==3
        assert [e['type'] for e in events if e['type'].startswith('style-')]==['style-update','style-update','style-fallback']
    print(platform,stages[1]['scroll'],colors[1][1])

for i in range(6):
    marker, value, y, _ = json.loads(json.loads((root/f'sw-style{i}.txt').read_text()))
    assert marker==('kept' if i<4 else None)
    assert value==('97531' if i<4 else '')
for i, suffix in enumerate(['before','fff3d4','def6eb','eddefa']):
    data=read('sw2-'+suffix)['data']
    assert data['generation']==i+1 and data['scroll']==[0,338]
    assert [n['node'] for n in data['nodes']]==[n['node'] for n in read('sw2-before')['data']['nodes']]
for line in (root/'sw2-result').read_text().splitlines():
    assert json.loads(json.loads(line))[:3]==['kept','97531',338]
