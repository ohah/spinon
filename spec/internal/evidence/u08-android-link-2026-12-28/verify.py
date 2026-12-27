"""최초 Android 관찰과 같은 상태에서 링크의 역할과 표시 값만 바뀌어야 한다."""
import json
from hashlib import sha256
from pathlib import Path

root = Path(__file__).parent
for tool in ('vite','rspack'):
    new = root/tool
    old = root.parent/'x16-html-2026-12-28'/('android-'+tool)
    result = json.loads((new/'result.json').read_text())
    reference = json.loads((old/'result.json').read_text())
    assert result['platform']=='android' and result['bundler']==tool
    assert result['mode']=='production' and result['files']==reference['files']
    assert len(result['frames'])==5
    for path, expected in result['hashes'].items():
        source = Path('packages/cli/examples/record')/path
        if path=='../../scripts/check-record.mjs':
            source = root/'check-record.mjs.txt'
        if path=='../../scripts/record-host.mjs':
            source = root.parent/'x16-html-2026-12-28'/'record-host.mjs.txt'
        assert sha256(source.read_bytes()).hexdigest()==expected
    for frame, initial in zip(result['frames'],reference['frames']):
        for key in ('stage','status','code','enabled','saved'):
            assert frame[key]==initial[key]
        stage = frame['stage']
        for suffix,key in (('.png','screen'),('.json','tree')):
            assert sha256((new/(stage+suffix)).read_bytes()).hexdigest()==frame[key]
        before = json.loads((old/(stage+'.json')).read_text())
        link, = [n for n in before if n['label']=='다시 쓰기']
        assert link['role']=='android.widget.Button' and link['value']==''
        link.update(role='android.widget.TextView',value='다시 쓰기')
        assert before==json.loads((new/(stage+'.json')).read_text())
    failure = (new/'before.txt').read_text()
    assert '다시 쓰기=android.widget.Button 거절 링크 역할' in failure and 'INSTRUMENTATION_CODE: 1' in failure
    passed = (new/'after.txt').read_text()
    assert '다시 쓰기=android.widget.TextView android.text.style.AccessibilityClickableSpan[0,5) 기록 없음=android.widget.TextView 저장=android.widget.Button' in passed
    assert 'INSTRUMENTATION_CODE: 0' in passed
    print(tool, '5단계, OS 텍스트 범위와 초기화')
