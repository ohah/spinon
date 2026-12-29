import { createHash, randomBytes } from 'node:crypto';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { mkdirSync, readdirSync, renameSync, rmSync, readFileSync, writeFileSync, lstatSync } from 'node:fs';
import { ruleTable, explainRules, inheritedRules } from './css-rules.mjs';
import { resolveLocations } from './source-locations.mjs';
import { demand } from './common.mjs';
import { resolvedStyle } from './inspect-style.mjs';

function storage(create=false) {
  const path = join(tmpdir(),'spinon-sessions-'+process.getuid());
  if (create) try { mkdirSync(path,{mode:0o700}); } catch (e) { if (e.code !== 'EEXIST') throw e; }
  const st = lstatSync(path,{throwIfNoEntry:false});
  if (!st && !create) return null;
  demand(st.isDirectory() && st.uid === process.getuid() && !(st.mode & 0o077),'STALE','세션 디렉터리 접근 권한을 확인하세요.');
  return path;
}

function projectKey(path) {
  return createHash('sha256').update(path).digest('hex');
}

export function publish(target, id, emit, directory=process.cwd(), pick=false) {
  let locations, rules;
  const session = randomBytes(12).toString('hex');
  const path = join(storage(true),session+'.json');
  const state = {session, project:projectKey(directory), owner:process.pid, ...target, app:id, revision:0, generation:0, events:[], builds:[], tree:null};
  const record = (type, data={}) => {
    const event = {time:new Date().toISOString(),type,generation:state.generation,revision:state.revision,...data};
    state.events = [...state.events.slice(-99),event];
    writeFileSync(path+'.tmp', JSON.stringify(state), {flag:'wx',mode:0o600});
    renameSync(path+'.tmp',path);
    emit({session,...target,app:id,generation:state.generation,...event});
  };
  return {
    record,
    get generation() { return state.generation; },
    build(report, table, css) {
      rules = pick ? ruleTable(css) : null;
      locations = table;
      state.generation++;
      state.tree = null;
      const {buildMs,files,execution,bundler='vite',diagnostics=[]} = report;
      const metric = {execution,bundler,generation:state.generation,finishedAt:report.finishedAt,buildMs,bytes:files[0].bytes,sha256:files[0].sha256};
      state.builds = [...state.builds.slice(-19),metric];
      record(state.generation === 1 ? 'built' : 'reloaded',metric);
      for (const issue of diagnostics) record('host-warning',issue);
    },
    invalidate() {
      if (!state.tree) return;
      state.tree = null;
      record('pending');
    },
    document(data) {
      if (!pick && data.selected !== undefined) {
        data = {...data};
        delete data.selected;
      }
      state.revision++;
      const resolved = resolveLocations(data.nodes,locations);
      const selected=resolved.find(node=>node.node===data.selected);
      if (selected) {
        const declarations=explainRules(rules,selected.ruleMatch,selected);
        if (declarations) selected.declarations=declarations;
        const inherited=inheritedRules(rules,selected,resolved);
        if (inherited) selected.inherited=inherited;
      }
      for (const node of resolved) delete node.ruleMatch;
      state.tree = {...data,nodes:resolved,revision:state.revision,generation:state.generation};
      // 노드 배열은 최신본 하나만 보관하고 로그에는 제출 요약만 남긴다.
      const {source,frame,submitUs,nodes,sceneKey} = data;
      record('document-frame',{source,frame,submitUs,count:nodes.length,...(sceneKey && {sceneKey})});
    },
    frame(data) {
      state.revision++;
      state.tree = {...data,revision:state.revision,generation:state.generation};
      record('frame',state.tree);
    },
    close() { rmSync(path,{force:true}); },
  };
}

// 원본 앱 문자열과 화면 캡처는 저장하지 않는다. 종료된 소유자의 파일은 조회 대상에서 제외한다.
function live() {
  const path = storage();
  if (!path) return [];
  return readdirSync(path).filter(file => /^[a-f0-9]{24}\.json$/.test(file)).flatMap(file => {
    try {
      const full = join(path,file);
      const stat = lstatSync(full);
      if (!stat.isFile() || stat.size > 256*1024 || stat.uid !== process.getuid()) return [];
      const s = JSON.parse(readFileSync(full,'utf8'));
      if (s.session+'.json' !== file || !Number.isSafeInteger(s.owner) || s.owner < 1) return [];
      process.kill(s.owner,0);
      return [s];
    } catch { return []; }
  });
}

export function query(command, options={}) {
  const key = options.project ? projectKey(options.project) : null;
  const sessions = live().filter(s => (!key || key === s.project) && (!options.platform || options.platform === s.platform) &&
    (!options.device || options.device === s.id) && (!options.session || options.session === s.session));
  const summary = ({session,platform,id,app,revision,generation}) => ({session,platform,id,app,revision,generation});
  if (command === 'sessions') return {sessions:sessions.map(summary)};
  demand(sessions.length === 1,'STALE','sessions에서 활성 세션 하나를 골라 --session으로 지정하세요.');
  const s = sessions[0];
  demand(!options.revision || String(s.revision) === options.revision,'STALE','이전 화면입니다. 최신 revision을 확인하세요.');
  if (command === 'logs') {
    const limit = Number(options.limit || 30);
    demand(Number.isInteger(limit) && limit > 0 && limit <= 100,'USAGE','limit은 1~100 정수입니다.');
    return {...summary(s),events:s.events.slice(-limit)};
  }
  if (command === 'profile') return {...summary(s),scope:s.builds.at(-1)?.bundler ?? 'vite',builds:s.builds};
  demand(s.tree && s.tree.generation === s.generation,'STALE','확인된 화면이 없습니다.');
  demand(!options.selected || s.tree.selected,'STALE','dev --pick에서 화면 요소를 먼저 선택하세요.');
  demand(!options.styles || options.node || options.selected,'USAGE','스타일은 한 요소만 조회할 수 있습니다.');
  if (s.tree.nodes) {
    const {nodes,...scene} = s.tree;
    const key = options.selected ? String(scene.selected) : options.node;
    const selected = key ? nodes.filter(n=>String(n.node)===key) : nodes;
    demand(selected.length,'STALE','현재 화면에 해당 노드가 없습니다.');
    const results = selected.map(node=>{
      const {styleCodes,...visible} = node;
      if (options.styles) visible.resolvedStyle = resolvedStyle(visible,styleCodes);
      return visible;
    });
    return {...summary(s),...scene,nodes:results};
  }
  demand(!options.node || String(s.tree.node) === options.node,'STALE','현재 화면에 해당 노드가 없습니다.');
  return {...summary(s),nodes:[options.styles?{...s.tree,resolvedStyle:null}:s.tree]};
}
