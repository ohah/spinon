"""실제 기기 입력 직전의 제목, 이전 항목, 후보 제스처와 그 다음 화면을 대조한다."""
import json
from pathlib import Path

root=Path(__file__).parent
for case in ('vite','rspack','before','unmarked','disabled','duplicate','scroll'):
    folder=root/case
    result=json.loads((folder/'result.json').read_text())
    assert result['mode']==('history' if case in ('vite','rspack') else case)
    assert result['bundler']==('rspack' if case=='rspack' else 'vite')
    assert result['device']['viewport']==[402,874]
    sequence=['root','initial','pushed','replaced','center','outside','short']
    if case=='scroll':
        sequence+=['scrolled','top']
    if case in ('vite','rspack','scroll'):
        sequence+=['returned','again','button']
    else:
        sequence+=['ignored']
    assert [step[0] for step in result['steps']]==sequence
    for stage,heading,action in result['steps']:
        screen=folder/(stage+'.png')
        assert screen.read_bytes().startswith(b'\x89PNG')
        nodes=json.loads((folder/(stage+'.json')).read_text())
        expected='상세 43'
        if stage in ('root','initial','returned','button'):
            expected='처음 목록'
        if stage in ('pushed','again'):
            expected='상세 42'
        if stage=='scrolled':
            expected='상세 끝'
        assert heading==expected and [n['label'] for n in nodes if n['role']=='AXStaticText']==[heading]
        if isinstance(action,str):
            assert any(n['role']=='AXButton' and n['label']==action and n['enabled'] for n in nodes)
        if stage in ('root','top') or stage=='short' and case!='scroll':
            assert action==[2,466,282,466]
        if stage=='replaced':
            assert action==[130,466,370,466]
        if stage=='center':
            assert action==[18,466,282,466]
        if stage=='outside':
            assert action==[2,466,68,466]
        if stage=='short' and case=='scroll':
            assert action==[2,726,2,162]
    print(case,len(sequence),'단계 대조')
assert json.loads((root/'before/result.json').read_text())['files']==json.loads((root/'vite/result.json').read_text())['files']
