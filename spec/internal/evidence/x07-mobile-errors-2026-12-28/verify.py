"""실행 로그의 원본 위치와 접근성 영역에서 실제 읽은 오류를 대조한다."""
import json
import xml.etree.ElementTree as ET
from pathlib import Path

root = Path(__file__).parent
for device in ['a','i']:
    raw = (root / f'm{device}.jsonl').read_text()
    assert 'PRIVATE_SENTINEL' not in raw
    events = [json.loads(line)['data'] for line in raw.splitlines()]
    errors = [e for e in events if e['type'] in ('build-error','runtime-error')]
    assert [(e['code'],e.get('file'),e.get('line'),e.get('column')) for e in errors] == [
        ('BUILD','App.jsx',16,24), ('PROJECT',None,None,None), ('RUNTIME','App.jsx',4,9)]
    assert any(e.get('generation')==4 and e['type']=='document-frame' for e in events)
    for stage, expected in [('build','빌드 오류  ·  App.jsx:16:24'),('style','스타일 오류  ·  App.css'),
                            ('clear',None),('exception','실행 오류  ·  App.jsx:4:9'),('recovered',None)]:
        if device == 'a':
            nodes = ET.parse(root / f'a-{stage}.xml').iter('node')
            labels = [n.get('text','')+' '+n.get('content-desc','') for n in nodes]
        else:
            labels = [n['AXLabel'] or '' for n in json.loads((root/f'i-{stage}.json').read_text())]
        messages = [text for text in labels if '오류' in text]
        if expected:
            assert len(messages)==1 and expected in messages[0]
        else:
            assert not messages
        if stage in ('build','style','clear'):
            assert '4217' in str(labels)
        if stage == 'recovered':
            assert 'Recovered' in str(labels)
        assert 'PRIVATE_SENTINEL' not in str(labels)
    print(device, 'ok')
