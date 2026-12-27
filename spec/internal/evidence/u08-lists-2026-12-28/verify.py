"""두 OS의 목록 관찰을 기존 단일 문단 기록 및 변경 후의 순서와 대조한다."""
import json
from pathlib import Path
from hashlib import sha256

root=Path(__file__).parent
example=Path('packages/cli/examples/record')


def load(file):
    return json.loads(file.read_text())


def digest(file):
    return sha256(file.read_bytes()).hexdigest()


for platform in ('android','ios'):
    ios=platform=='ios'
    role='AXGroup' if ios else 'android.widget.ListView'
    for tool in ('vite','rspack'):
        new=root/f'{platform}-{tool}'
        old=root.parent/('x16-html-2026-12-28/ios-'+tool if ios else 'u08-android-link-2026-12-28/'+tool)
        result=load(new/'result.json')
        initial=load(old/'result.json')
        assert result['platform']==platform and result['bundler']==tool and result['mode']=='production'
        assert result['files']==initial['files'] and len(result['frames'])==5
        for path,expected in result['hashes'].items():
            assert digest(example/path)==expected
        for current,before in zip(result['frames'],initial['frames']):
            for field in ['stage','status','code','enabled','saved']:
                assert current[field]==before[field]
            stage=current['stage']
            assert digest(new/(stage+'.json'))==current['tree']
            assert digest(new/(stage+'.png'))==current['screen']
            tree=load(new/(stage+'.json'))
            groups=[n for n in tree if n['role']==role]
            assert len(groups)==int(current['saved'])
            if groups:
                group,=groups
                tree.remove(group)
                if ios:
                    assert group['roleDescription']=='list'
                    assert group['rowAtCenter']['label']=='참가자 73'
                    assert group['rowAtCenter']['role']=='AXStaticText'
                    # 좌표로 관찰한 텍스트를 옛 문단과 대조한다.
                    tree.insert(next(i for i,n in enumerate(tree) if n['role']=='AXLink'),group['rowAtCenter'])
                else:
                    assert sum(n['label']=='참가자 73' for n in tree)==1
            assert tree==load(old/(stage+'.json')), (new,stage)
        if ios:
            group,=[n for n in load(new/'group.json')[0]['children'] if n['role']=='AXGroup']
            assert group['role_description']=='list' and not group['children']
        else:
            assert '거절 목록 개수' in (new/'before.txt').read_text()
            after=(new/'after.txt').read_text()
            assert after.count('목록 없음')==2 and 'ListView[1×1] row=0' in after
            assert 'INSTRUMENTATION_CODE: 0' in after
        print(platform,tool,'기존 문단과 5단계 대조')
    for i,expected in enumerate([['가람','나래'],['나래','가람'],[],['가람','나래']]):
        data=load(root/('rows-'+platform)/f'{i}.json')
        tree=data['tree']
        assert not any(n['label']=='화면 밖' for n in tree)
        assert sum(n['role']==role for n in tree)==int(bool(expected))
        assert sum(n['role'] in ['AXButton','android.widget.Button'] for n in tree)==1
        labels=[n['AXLabel'] for n in data['points']] if ios else [n['label'] for n in tree if n['label'] in ['가람','나래']]
        assert labels==expected
    print(platform,'순서 변경·제거·복원 대조')
