"""빌드 도구를 부르지 않고 JSX 원문과 캡처한 조회 결과를 비교한다."""
from pathlib import Path
import json
import re

base = Path(__file__).parent
project = Path('packages/cli/examples/components')


def expected(moved):
    result = []
    for file in ['App.jsx', 'parts/Counter.tsx', 'parts/Label.jsx']:
        source = (project / file).read_text()
        if moved and file.endswith('Counter.tsx'):
            source = source.replace('    <button', '\n\n      <button').replace('>Add<', '>Step<')
        for line, text in enumerate(source.splitlines(), 1):
            for match in re.finditer(r'<(div|input|p|button)\b', text):
                column = 1 + len(text[:match.start()].encode('utf-16-le')) // 2
                result.append((file, line, column, match[1]))
    assert len(result) == 6
    return sorted(result)


for platform in ['web', 'ios', 'android']:
    for bundler in ['vite', 'rspack']:
        raw = (base / f'{platform}-{bundler}.json').read_text()
        for private in ['"97531"', 'Studio', 'data-spinon-source', 'sourceKey', '/private/', '/Users/']:
            assert private not in raw, private
        stages = json.loads(raw)
        previous = 0
        positions = []
        for stage in ['before', 'click', 'moved']:
            data = stages[stage]
            assert data['tree'] == data['mcp'] and data['item'] == data['selected']
            tree = data['tree']['data']
            assert tree['platform'] == platform and tree['revision'] > previous
            assert tree['generation'] == (2 if stage == 'moved' else 1)
            previous = tree['revision']
            found = []
            for node in tree['nodes']:
                if node['tag'] in ['main', '#text']:
                    assert 'location' not in node
                    continue
                where = node['location']
                found.append((where['file'], where['line'], where['column'], node['tag']))
                if node['tag'] == 'button':
                    assert data['selected']['data']['nodes'] == [node]
                    positions.append((where['line'], where['column']))
            assert sorted(found) == expected(stage == 'moved'), (platform, bundler, stage, found)
            if stage != 'before':
                assert data['outdated']['error']['code'] == data['stale']['error']['code'] == 'STALE'
        print(platform, bundler, 'button', positions)
