"""중첩 훅에 전달한 변경과 브라우저·OS 관찰 및 앱 프로세스를 대조한다."""
import json
from pathlib import Path

root = Path(__file__).parent
expected = {'before': '97531 / 1', 'inner': '97531 / 1', 'plus3': '97531 / 4',
            'outer': '97531 / 4', 'plus6': '97531 / 10', 'reset': 'Guest / 10'}


def check(platform, bundler):
    directory = root / f'{platform}-{bundler}'
    views = json.loads((directory / 'observations.json').read_text())
    events = [json.loads(row)['data'] for row in (directory / 'events.jsonl').read_text().splitlines()]
    assert events[0]['platform'] == platform and events[0]['bundler'] == bundler
    assert [e['generation'] for e in events if e['type'] == 'refresh-accepted'] == [2, 3]
    assert [e['generation'] for e in events if e['type'] == 'refresh-reset'] == [4]
    assert not any(e['type'] in ('build-error', 'runtime-error', 'refresh-fallback') for e in events)
    old = None
    for key, output in expected.items():
        sample = views[key]
        reset = key == 'reset'
        if platform == 'web':
            assert sample['initial'] != reset and sample['alert'] is None
            assert sample['output'] == output and sample['field'] == ('' if reset else '97531')
        else:
            values = [x.get('AXValue') or x.get('AXLabel') or x.get('text') or x.get('description')
                      for x in sample['nodes']]
            assert output in values and ('Name' if reset else '97531') in values
            pids = {line.split()[0] for line in sample['trace']}
            assert len(pids) == 1
            pid = pids.pop()
            old = old or pid
            assert (pid != old) == reset
    print(platform, bundler, '1 → 4 → 10', 'Guest / 10')


for target in ['web', 'android', 'ios']:
    for tool in ['vite', 'rspack']:
        check(target, tool)
