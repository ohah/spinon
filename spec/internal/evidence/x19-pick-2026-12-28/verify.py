"""실제 화면과 CLI·MCP 응답을 원본 시작 태그에 대조한다."""
import json
from pathlib import Path

base = Path(__file__).parent
project = Path('packages/cli/examples/components')
actions = {
    'button': ('parts/Counter.tsx', 8, 'button'),
    'again': ('parts/Counter.tsx', 8, 'button'),
    'input': ('App.jsx', 8, 'input'),
    'p': ('App.jsx', 7, 'p'),
}
for platform in ['web', 'android', 'ios']:
    for tool in ['vite', 'rspack']:
        folder = base / f'{platform}-{tool}'
        raw = (folder / 'observations.json').read_text()
        for private in ['Studio', 'Guest', 'Name', 'data-spinon-source', 'sourceKey', '/Users/', '/private/']:
            assert private not in raw
        data = json.loads(raw)
        assert [row[2] for row in data['oracle']] == ['button', 'input', 'p']
        revision = 0
        for stage in ['before', *actions, 'reload']:
            event = data[stage]
            assert event['tree'] == event['mcp'] and event['item'] == event['selected']
            scene = event['tree']['data']
            assert scene['platform'] == platform and scene['revision'] > revision
            assert scene['generation'] == (2 if stage == 'reload' else 1)
            revision = scene['revision']
            if stage not in actions:
                assert 'selected' not in scene and event['item']['error']['code'] == 'STALE'
                continue
            file, line, tag = actions[stage]
            assert (project / file).read_text().splitlines()[line-1].startswith('    <' + tag)
            node, = event['selected']['data']['nodes']
            assert node['tag'] == tag and node in scene['nodes'] and node['node'] == scene['selected']
            assert node['location'] == dict(file=file, line=line, column=5)
            assert event['stale'] == event['outdated'] and event['stale']['error']['code'] == 'STALE'
            assert (folder / f'{stage}.png').read_bytes() == (folder / 'before.png').read_bytes()
            if platform != 'web':
                for key in ['pid','document','render','submitUs']:
                    assert scene[key] == data['before']['tree']['data'][key]
        assert (folder / 'before.png').read_bytes() != (folder / 'reload.png').read_bytes()
        print(platform, tool, '4회 선택, 화면 유지, 세대 교체 확인')
