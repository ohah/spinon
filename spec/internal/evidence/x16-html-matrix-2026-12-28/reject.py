"""보관된 결과를 복사한 뒤 각 복사본에서 한 가지 잘못된 상태를 만들어 재검사한다."""
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

base=Path(__file__).parent
cmd=['node','packages/cli/scripts/check-html.mjs']
subprocess.run([*cmd,base,'--verify'],check=True)
for name in ('missing','source','step','screen','tree','snapshot','report'):
    with tempfile.TemporaryDirectory() as temp:
        dest=Path(temp)/'matrix'
        shutil.copytree(base,dest)
        folder=dest/'android-vite'
        path=folder/'result.json'
        result=json.loads(path.read_text())
        if name=='missing':
            path.unlink()
        if name=='source':
            result['hashes']['App.jsx']='0'*64
        if name=='step':
            result['frames'][3]['enabled']=True
        if name in ('source','step'):
            path.write_text(json.dumps(result))
        if name=='screen':
            (folder/'initial.png').write_bytes((folder/'saved.png').read_bytes())
        if name=='tree':
            (folder/'typed.json').write_bytes((folder/'reset.json').read_bytes())
        if name=='snapshot':
            (dest/'web-vite'/'saved.png.txt').write_text('문단')
        if name=='report':
            m=dest/'matrix.json'
            value=json.loads(m.read_text())
            value['results'].pop()
            m.write_text(json.dumps(value))
        check=subprocess.run([*cmd,dest,'--verify'],capture_output=True,text=True)
        assert check.returncode!=0 and ('AssertionError' in check.stderr or 'ENOENT' in check.stderr),name
        print(name,'거부')
