"""원본 문자열로 계산한 열을 여섯 조합의 CLI·MCP 선택 전후 기록과 대조한다."""
import json
from pathlib import Path
from hashlib import sha256

base = Path(__file__).parent


def location(file, token):
    source = (base/Path(file).name).read_text()
    assert source.count(token)==1
    prefix = source[:source.index(token)].split('\n')
    return dict(file=file,line=len(prefix),column=1+len(prefix[-1].encode('utf-16-le'))//2)


expected = [
    location('App.jsx','<div'), location('App.jsx','<p '), location('App.jsx','<input'),
    location('parts/Counter.js',"R.createElement('div'"),
    location('parts/Label.ts',"show('p'"), location('parts/Counter.js',"R.createElement('button'"),
]
for platform in ('web','android','ios'):
    for tool in ('vite','rspack'):
        folder = base/(platform+'-'+tool)
        hashes = (folder/'screens.txt').read_text().splitlines()
        assert len(hashes)==3
        for stage, digest in zip(('before','p','button'),hashes):
            shot = 'p.png' if stage=='p' and folder.name=='android-rspack' else 'screen.png'
            assert sha256((folder/shot).read_bytes()).hexdigest()==digest
            data = json.loads((folder/f'{platform}-{stage}.data').read_text())
            assert data['tree']==data['mcp'] and data['item']==data['selected']
            tree = data['tree']['data']
            assert tree['platform']==platform and [n['location'] for n in tree['nodes'] if 'location' in n]==expected
            if stage=='before':
                assert data['item']['error']['code']=='STALE'
                continue
            assert data['stale']==data['outdated'] and data['stale']['error']['code']=='STALE'
            selected, = data['item']['data']['nodes']
            assert selected['node']==tree['selected'] and selected['tag']==stage
            assert selected['location']==expected[-1 if stage=='button' else -2]
        print(folder.name, '세 트리와 두 선택 대조')
