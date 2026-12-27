"""같은 기록에서 뒤로 가기 버튼의 조건만 바꾼 대조군을 새 폴더에 만든다."""
import shutil,sys
from pathlib import Path
project=Path('packages/cli/examples/history')
button='<button data-spinon-back="true" onClick={() => router.back()}>목록으로</button>'
for name,replacement in [
    ('unmarked',button.replace(' data-spinon-back="true"','')),
    ('disabled',button.replace('<button ','<button disabled ')),
    ('duplicate','<div>'+button+button.replace('목록으로','다른 버튼')+'</div>'),
]:
    dest=Path(sys.argv[1])/name
    shutil.copytree(project,dest)
    app=dest/'App.jsx'
    s=app.read_text()
    assert s.count(button)==1
    app.write_text(s.replace(button,replacement))
