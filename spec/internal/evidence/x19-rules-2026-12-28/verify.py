"""선택자와 실제 선언 위치를 CLI·MCP 결과에 대조한다."""
import json
from pathlib import Path

base = Path(__file__).parent
for platform in ['android','ios','web']:
    for tool in ['vite','rspack']:
        folder = base / f'{platform}-{tool}'
        raw = (folder / 'observations.json').read_text()
        for value in ['#0088aa', '#226644', '.title', '.output', 'ruleMatch', 'Studio', '/Users/', '/private/']:
            assert value not in raw
        report = json.loads(raw)
        revision = 0
        for stage in ['before','first','reload','second']:
            d = report[stage]
            assert d['tree'] == d['mcp'] and d['item'] == d['selected']
            scene = d['tree']['data']
            assert scene['platform'] == platform and scene['revision'] > revision
            assert scene['generation'] == (1 if stage in ['before','first'] else 2)
            revision = scene['revision']
            if stage in ['before','reload']:
                assert d['item']['error']['code'] == 'STALE'
                assert all('declarations' not in node for node in scene['nodes'])
                continue
            assert d['stale'] == d['outdated'] and d['stale']['error']['code'] == 'STALE'
            node, = d['item']['data']['nodes']
            assert node in scene['nodes'] and node['node'] == scene['selected']
            assert node['location'] == dict(file='App.jsx',line=7,column=5)
            assert sum('declarations' in n for n in scene['nodes']) == 1
            phase = 'before' if stage=='first' else 'after'
            css = (base/f'{phase}.css').read_text().splitlines()
            oracle = json.loads((base/f'{tool}-{stage}.json').read_text())
            assert oracle['matches'] == [False, False, True, True, True, True, False]
            rgb = [0,136,170] if stage=='first' else [34,102,68]
            assert oracle['color'] == 'rgb(' + ', '.join(map(str,rgb)) + ')'
            assert oracle['fontSize'] == '28px' and node['computed']['fontSize'] == 28
            assert [round(c*255) for c in node['computed']['color']] == rgb+[255]
            declarations = node['declarations']
            assert len(declarations) == 10
            for prop in ['color','font-size']:
                selected = [d for d in declarations if d['property']==prop]
                assert [d['line'] for d in selected] == [3,4,5,6,7]
                important = prop=='color' and stage=='first'
                for entry in selected:
                    line = entry['line']
                    assert entry['column'] == css[line-1].index(prop+':')+1
                    assert entry['file']=='App.css' and entry['important']==(important and line==6)
                    winner = 6 if important else 5
                    status = 'winner' if line==winner else 'unmatched' if line==7 else 'overridden'
                    assert entry['status']==status
                    if status=='overridden':
                        reason = 'importance' if important else 'order' if line==4 else 'specificity'
                        assert entry['reason']==reason
        print(platform,tool,'10개 선언 × 2세대 대조')
