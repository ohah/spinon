"""고정한 예제·검사기 해시, 실제 화면, 접근성 의미와 단계 전이를 다시 대조한다."""
from hashlib import sha256
from pathlib import Path
import json

base = Path(__file__).parent
project = Path('packages/cli/examples/record')
expected = [
    ('initial','기록 없음','',False,False), ('typed','입력 73','73',True,False),
    ('saved','저장 1회','73',False,True), ('repeated','저장 1회','73',False,True),
    ('reset','기록 없음','',False,False)
]


def digest(file):
    return sha256(file.read_bytes()).hexdigest()


for platform in ['web','android','ios']:
    for bundler in ['vite','rspack']:
        folder = base / f'{platform}-{bundler}'
        result = json.loads((folder/'result.json').read_text())
        assert result['scenario']=='SC-HTML-001' and result['version']=='0.1.0-draft'
        assert result['mode']=='production' and result['renderer']=='document'
        assert result['platform']==platform and result['bundler']==bundler
        for name, fingerprint in result['hashes'].items():
            # Android 링크가 아직 버튼으로 노출된 최초 실행의 검사기를 함께 고정한다.
            source = base/'check-record.mjs.txt' if name=='../../scripts/check-record.mjs' else project/name
            assert digest(source)==fingerprint
        assert len(result['frames'])==5
        for frame,(stage,status,code,enabled,saved) in zip(result['frames'],expected):
            assert (frame['stage'],frame['status'],frame['code'],frame['enabled'],frame['saved'])==(stage,status,code,enabled,saved)
            assert digest(folder/f'{stage}.png')==frame['screen']
            assert digest(folder/f'{stage}.json')==frame['tree']
            nodes = json.loads((folder/f'{stage}.json').read_text())
            def find(label,tag):
                node, = [n for n in nodes if n['label']==label and n.get('tag',tag)==tag and n.get('role')!='AXApplication']
                return node
            find('스피논','img')
            find('출석 기록','p')
            find(status,'p')
            link = find('다시 쓰기','a')
            field = find('번호','input')
            assert field['value']==code or not code and field['value'] in ['번호',None]
            button = find('저장','button')
            assert button['enabled']==enabled
            scale = result['device']['scale'] if platform=='android' else 1
            for key,size in [('width',264),('height',52)]:
                assert abs(button['frame'][key]/scale-size)<=1
            assert any(n['label']=='참가자 73' and n.get('tag','p')=='p' for n in nodes)==saved
            if platform=='web':
                assert find('저장','span')['parent']=='button'
                assert any(n['tag']=='li' and n['parent']=='ul' for n in nodes)==saved
                assert 'link "다시 쓰기"' in (folder/f'{stage}.png.txt').read_text()
            else:
                assert link['role']==('AXLink' if platform=='ios' else 'android.widget.Button')
        print(platform,bundler,'5단계 대조')
