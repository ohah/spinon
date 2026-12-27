"""사용자 입력 전후 부모·자식의 표시 상태와 소스 위치를 대조한다."""
from pathlib import Path
import json

steps = {
    'before':  ('Studio', '97531 · 1', 'Add'),
    'label':   ('Studio', '97531 / 1', 'Add'),
    'counter': ('Studio', '97531 / 1', 'Step'),
    'clicked': ('Studio', '97531 / 4', 'Step'),
    'parent':  ('Orion', '97531 / 4', 'Step'),
    'reset':   ('Orion', 'Guest / 10', 'Step'),
    'fixed':   ('Orion', 'Guest / 10', 'Step'),
}


def check(platform, bundler):
    directory = Path(__file__).parent / f'{platform}-{bundler}'
    views = json.loads((directory / 'observations.json').read_text())
    events = [json.loads(row)['data'] for row in (directory / 'events.jsonl').read_text().splitlines()]
    assert events[0]['platform'] == platform and events[0]['bundler'] == bundler
    assert [e['generation'] for e in events if e['type'] == 'refresh-accepted'] == [2, 3, 4]
    assert [e['generation'] for e in events if e['type'] == 'refresh-fallback'] == [6]
    assert [e['generation'] for e in events if e['type'] == 'refresh-reset'] == [5, 7]
    assert [(e['file'], e['line'], e['column']) for e in events
            if e['type'] == 'runtime-error'] == [('parts/Counter.tsx', 6, 9)]
    pids = {}
    for stage, (title, result, button) in steps.items():
        view = views[stage]
        cold = stage in ('reset', 'fixed')
        if platform == 'web':
            assert view['initial'] != cold and view['alert'] is None
            assert (view['heading'], view['output'], view['button']) == (title, result, button)
            assert view['field'] == ('' if cold else '97531')
        else:
            values = [(n.get('AXValue') or n.get('AXLabel') or n.get('text') or n.get('description'))
                      for n in view['nodes']]
            assert all(v in values for v in (title, result, button, 'Name' if cold else '97531'))
            assert '실행 오류' not in str(values)
            ids = {row.split()[0] for row in view['trace']}
            assert len(ids) == 1
            pids[stage] = ids.pop()
    if pids:
        assert len({pids[k] for k in ('before', 'label', 'counter', 'clicked', 'parent')}) == 1
        assert pids['parent'] != pids['reset'] != pids['fixed']
        assert 'Counter.tsx:6:9' in str(views['crash'])
    print(platform, bundler, '1 → 1 → 4 → 10', 'parts/Counter.tsx:6:9')


for target in ['web', 'ios', 'android']:
    for tool in ['vite', 'rspack']:
        check(target, tool)
