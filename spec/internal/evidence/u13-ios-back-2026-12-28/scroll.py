"""동일한 상세 화면 아래에 긴 영역과 끝 문단을 둔다."""
from pathlib import Path
import sys,shutil
target=Path(sys.argv[1])
shutil.copytree('packages/cli/examples/history',target)
app=target/'App.jsx'
marker='  </div>;'
source=app.read_text()
assert source.count(marker)==1
app.write_text(source.replace(marker,'''    {route.pathname === '/feed/43' && <div><div className="space"></div><p>상세 끝</p></div>}
'''+marker))
with (target/'App.css').open('a') as sheet:
    sheet.write('.space { height: 1010px; }\n')
