"""저장소 루트에서 실행한다. 빌드가 저장한 원본을 독립적으로 대조한다."""
from base64 import b64encode
from hashlib import sha256
from json import loads
from pathlib import Path
import sys


def digest(data):
    return sha256(data).hexdigest()


def embed(name, kind, raw, emitted, content):
    assert raw.count(emitted) == 1
    return dict(owner=name, kind=kind, offset=raw.index(emitted), bytes=len(emitted),
                sha256=digest(emitted), contentBytes=len(content), contentSha256=digest(content))


root = Path(sys.argv[1])
png = Path('assets/spinon-icon-192.png').read_bytes()
css = Path('packages/cli/examples/feed/App.css').read_bytes()
url = b'data:image/png;base64,' + b64encode(png)
for bundler in ['vite', 'rspack']:
    for platform in ['web', 'android', 'ios']:
        name = bundler + '-' + platform
        directory = root / name
        report = loads((directory / 'analysis.json').read_bytes())
        assert report == loads((root / (name + '.json')).read_bytes())['data']
        assert report['platform'] == platform and report['bundler'] == bundler
        page = 'index.html' if platform == 'web' else 'shell.html'
        html = (directory / page).read_bytes()
        js = (directory / 'app.js').read_bytes()
        assert b'<style>' + css + b'</style>' in html
        expected = [embed(page, 'stylesheet', html, css, css), embed('app.js', 'image', js, url, png)]
        totals = {f['kind']: dict(count=1, bytes=f['bytes'], contentBytes=f['contentBytes']) for f in expected}
        assert report['embedded'] == dict(files=expected, totals=totals)
        assert {f['name'] for f in report['files']} == {page, 'app.js', 'app.js.map'}
        total = 0
        for entry in report['files']:
            raw = (directory / entry['name']).read_bytes()
            assert entry['sha256'] == digest(raw) and entry['bytes'] == len(raw)
            total += len(raw)
        assert report['bytes'] == total
        assert report['totals']['stylesheet']['bytes'] == report['totals']['image']['bytes'] == 0
        assert all(report['stages'][stage] >= 0 for stage in ['bundleMs', 'writeMs'])
        print(name, 'css', len(css), 'url', len(url), 'png', len(png), 'total', total)
