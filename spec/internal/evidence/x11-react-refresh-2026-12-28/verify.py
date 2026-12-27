"""고정 입력의 상태, 이벤트와 재시작 전후 프로세스를 대조한다."""
from pathlib import Path
import json

root = Path(__file__).parent
sequence = {
    'before': ('Studio', '97531', 'Clear'),
    'next': ('Orbit', '97531', 'Save'),
    'css': ('Orbit', '97531', 'Save'),
    'click': ('Orbit', 'Saved', 'Save'),
    'error': ('Orbit', 'Saved', 'Save'),
    'recover': ('Recovered', 'Saved', 'Save'),
    'bad': ('Fallback', 'Ready', 'Save'),
    'reset-start': ('Recovered', '97531', 'Save'),
    'reset': ('Reset', 'Ready', 'Save'),
    'iconA': ('Reset', 'Saved', 'Save'),
    'iconB': ('Reset', 'Saved', 'Save'),
    'fixed': ('Reset', 'Ready', 'Save'),
}


def check(platform, bundler):
    path = root / (platform + '-' + bundler)
    states = json.loads((path / 'observations.json').read_text())
    events = [json.loads(line)['data'] for line in (path / 'events.jsonl').read_text().splitlines()]
    assert events[0]['platform'] == platform and events[0]['bundler'] == bundler

    def at(name):
        return [x['generation'] for x in events if x['type'] == name]

    web = platform == 'web'
    assert at('refresh-accepted') == [2, 4, 6, 9]
    assert at('refresh-fallback') == ([5, 10] if web else [5, 10, 12])
    assert at('refresh-reset') == [7, 8, 11]
    assert at('style-available' if web else 'style-update') == [3]
    assert at('build-error') == [3] and at('runtime-error') == [10]
    for name, line, column in [('build-error', 1, 23), ('runtime-error', 6, 9)]:
        event = next(x for x in events if x['type'] == name)
        assert (event['file'], event['line'], event['column']) == ('App.jsx', line, column)
    for stage, (title, value, button) in sequence.items():
        sample = states[stage]
        if web:
            assert (sample['heading'], sample['output'], sample['button']) == (title, value, button)
            assert sample['field'] == ('' if value == 'Ready' else value)
            assert sample['initial'] == (stage not in ('bad', 'reset', 'fixed'))
            assert bool(sample['alert']) == (stage == 'error')
        else:
            if platform == 'ios':
                values = [item['AXValue'] or item['AXLabel'] for item in sample['nodes']]
            else:
                values = [item['text'] or item['description'] for item in sample['nodes']]
            assert title in values and value in values and button in values, (stage, values)
            if value != 'Ready':
                assert values.count(value) == 2, (stage, values)
            else:
                assert 'Name' in values
            assert ('빌드 오류' in str(values)) == (stage == 'error')
    assert 'App.jsx:1:23' in str(states['error'])
    if web:
        assert states['next']['color'] != states['css']['color']
        assert states['iconB']['version'] == states['iconA']['version'] + 1
    else:
        def pid(stage):
            pids = {line.split()[0] for line in states[stage]['trace']}
            assert len(pids) == 1
            return pids.pop()
        assert pid('next') == pid('css') == pid('click') == pid('recover')
        assert pid('recover') != pid('bad') == pid('reset-start') != pid('reset')
        assert pid('iconA') == pid('iconB') != pid('fixed') != pid('timeout')
        assert 'Timeout' in str(states['timeout'])
        assert 'App.jsx:6:9' in str(states['crash'])
        assert '실행 오류' not in str(states['fixed'])
        assert 'refresh 1 submitted' in str(states['next']['trace'])
    print(platform, bundler, 'accepted', at('refresh-accepted'), 'fallback', at('refresh-fallback'))


for target in ['ios', 'android', 'web']:
    for tool in ['vite', 'rspack']:
        check(target, tool)
