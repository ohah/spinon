"""별도 가상 기기에서 수집한 접근성 트리와 상태 전이를 비교한다."""
import json
from pathlib import Path
import xml.etree.ElementTree as etree

root = Path(__file__).parent


def android(step):
    return [(x.get('content-desc'), x.get('text') or None, x.get('enabled') == 'true')
            for x in etree.parse(root / f'a-{step}.xml').iter('node')
            if x.get('content-desc')]


def ios(step):
    items = json.loads((root / f'i-{step}.json').read_text())
    return [(x['AXLabel'], x['AXValue'], x['enabled']) for x in items if x['type'] != 'Application']


def field_and_output(tree, value):
    assert ('Name', value, True) in tree and (value, None, True) in tree, tree


for key, text in zip('gksrmf', ['ㅎ', '하', '한', '한ㄱ', '한그', '한글']):
    field_and_output(ios('step-' + key), text)
field_and_output(android('hangul-tree'), '한글')
field_and_output(ios('erase'), '한그')
field_and_output(ios('done'), 'Done')
for tree in [ios('scroll'), android('tree2')]:
    assert ('Done', None, True) in tree and not any(t[0] == 'Name' for t in tree)

for step in ['feed', 'filter', 'detail', 'back', 'reset', 'empty-edit']:
    tree = android(step)
    assert tree == ios(step), step
    assert tree[0] == ('스피논', None, True)
    if step == 'detail':
        assert not any(t[0] == '제목 검색' for t in tree)
        assert tree[-1] == ('목록으로', None, True)
        continue
    active = step in ('filter', 'back')
    assert ('초기화', None, active) in tree
    assert ('제목 검색', '한글' if active else '제목 검색', True) in tree
    assert ('노트 1개' if active else '노트 3개', None, True) in tree
    assert len(tree) == (7 if active else 11)
    assert ('한글이 한 글자가 되기까지', None, True) in tree

for rotated, normal in [('landscape', 'filter'), ('landscape-detail', 'detail'),
                        ('returned', 'detail'), ('rotated-back', 'back'), ('rotated-reset', 'reset')]:
    assert android(rotated) == android(normal), rotated
print('한글 조합, 스크롤, 검색·상세·복귀와 Android 회전 후 트리 대조 통과')
