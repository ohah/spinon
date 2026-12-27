"""별도 프로세스에서 실제 파일을 열어 분석 보고서와 비교한다."""
import hashlib
import json
import sys
from pathlib import Path

root = Path(sys.argv[1])
report = json.loads((root / 'analysis.json').read_bytes())
manifest = json.loads((root / 'manifest.json').read_bytes())
assert report['platform'] == manifest['target']['platform']
assert report['mode'] == 'production' and report['schemaVersion'] == 1
actual = {}
for item in manifest['resources']:
    name = item['id']
    path = root / 'objects' / item['objectId'][7:]
    data = path.read_bytes()
    assert 'sha256:' + hashlib.sha256(data).hexdigest() == item['objectId']
    actual[name] = ('javascript', data)
for path in (root / 'maps').iterdir():
    data = path.read_bytes()
    assert json.loads(data)['file'] in actual
    actual['maps/' + path.name] = ('sourceMap', data)
assert len(report['files']) == len(actual) == 2 * len(manifest['chunks'])
for item in report['files']:
    kind, data = actual.pop(item['name'])
    assert item['kind'] == kind and item['bytes'] == len(data)
    assert item['sha256'] == hashlib.sha256(data).hexdigest()
assert not actual
assert sum(item['bytes'] for item in report['files']) == report['bytes']
for kind, totals in report['totals'].items():
    sizes = [item['bytes'] for item in report['files'] if item['kind'] == kind]
    assert totals == {'count': len(sizes), 'bytes': sum(sizes)}
assert set(report['stages']) == {'bundleMs', 'writeMs'}
assert all(0 <= ms < float('inf') for ms in report['stages'].values())
assert report['totals']['javascript']['count'] >= 2
print(report['bundler'], report['platform'], report['totals']['javascript'],
      report['totals']['sourceMap'], report['bytes'])
