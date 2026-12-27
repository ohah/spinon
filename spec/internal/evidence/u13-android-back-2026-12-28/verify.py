"""해당 앱의 접근성 트리에서 이동 순서와 실제 뒤로 가기 대상의 상태를 확인한다."""
from pathlib import Path
import json

root=Path(__file__).parent
forward=[['initial','처음 목록'],['pushed','상세 42'],['replaced','상세 43']]
back=[['returned','처음 목록'],['again','상세 42'],['button','처음 목록']]


def load(path):
    return json.loads(path.read_text())


for case in ('vite','rspack','unmarked','disabled','duplicate'):
    folder=root/case
    result=load(folder/'result.json')
    history=case in ('vite','rspack')
    assert result['mode']==('history' if history else case)
    assert result['bundler']==(case if history else 'vite')
    assert result['foreground'] is False
    assert result['steps']==forward+(back if history else [])
    for stage,title in result['steps']:
        tree=load(folder/(stage+'.json'))
        assert (folder/(stage+'.png')).read_bytes().startswith(b'\x89PNG')
        assert [n['label'] for n in tree if n['role']=='android.widget.TextView']==[title]
        actions=[(n['label'],n['enabled']) for n in tree if n['role']=='android.widget.Button']
        if title=='처음 목록':
            assert actions==[('상세 열기',True)]
        else:
            expected=[('상세 교체',True)] if title=='상세 42' else []
            expected.append(('목록으로',case!='disabled'))
            if case=='duplicate':
                expected.append(('다른 버튼',True))
            assert actions==expected
    print(case,'이동과 대상 확인')
