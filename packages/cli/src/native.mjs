import { stageNativeModule } from './native-module.mjs';
import { parseDocumentTree } from './tree.mjs';
import { join, resolve } from 'node:path';
import { mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync, copyFileSync, cpSync, existsSync, lstatSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { createHash, randomBytes } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { setTimeout as sleep } from 'node:timers/promises';
import { demand, Diagnostic, root, run, adb, simctl, ndk, host, targets, v8, networkOrigin,validStorageId,validLinkScheme,externalLinks,validatePlatformActions } from './common.mjs';

export function nativeBuild(platform, code, directory, dev, shell, pick=false, origin, graphTarget, storageId, linkScheme, external, ota, platformEvents=false, nativeModule, platformActions, inspector=false) {
  demand(!inspector || (inspector === true && dev === true && shell !== undefined && !graphTarget && !ota),
    'USAGE','Inspector에는 개발용 단일 문서 앱이 필요합니다.');
  validatePlatformActions(platformActions,shell!==undefined && !ota);
  demand(!nativeModule || (shell!==undefined && !ota),'PROJECT','네이티브 모듈을 사용할 수 없는 앱입니다.');
  const network = networkOrigin(origin);
  demand(!network || shell !== undefined, 'PROJECT','전송 호스트에는 문서가 필요합니다.');
  const document = shell !== undefined;
  // 가중 순환 실험은 개발 문서 앱에만 연결한다.
  const weighted = document && dev && process.env.SPINON_CLI_WEIGHTED_TASKS === '1';
  const target = resolve(process.env.CARGO_TARGET_DIR || join(root,'target'));
  const id = 'dev.spinon.preview.p' + randomBytes(8).toString('hex');
  const allowed=externalLinks(external);
  demand(typeof platformEvents==='boolean' && (!platformEvents || (document && !ota)),
    'PROJECT','화면 상태를 사용할 수 없는 앱입니다.');
  demand(!allowed || document,'PROJECT','외부 링크에는 문서 앱이 필요합니다.');
  if (linkScheme!==undefined) demand(document && validLinkScheme(linkScheme),'PROJECT','수신 스킴을 확인하세요.');
  if (storageId!==undefined) demand(document && validStorageId(storageId),'PROJECT','설정 저장소 ID를 확인하세요.');
  const env = {...process.env, SPINON_V8_DIR:v8, SPINON_ENABLE_S05_COUNTER_APP_FIXTURE_TEST:document ? '0' : '1',
    SPINON_CLI_INSPECTOR:inspector ? '1' : '0',
    SPINON_ENABLE_S08_IOS_CANCEL_FIXTURE_TEST:
      platform==='ios' && document && dev && !pick && !graphTarget && !ota &&
      process.env.SPINON_CLI_FRAME_PROBE==='1' && process.env.SPINON_ENABLE_S08_IOS_CANCEL_FIXTURE_TEST==='1' ? '1' : '0',
    SPINON_ENABLE_S08_ANDROID_CANCEL_FIXTURE_TEST:
      platform==='android' && document && dev && !pick && !graphTarget && !ota &&
      process.env.SPINON_CLI_FRAME_PROBE==='1' && process.env.SPINON_ENABLE_S08_ANDROID_CANCEL_FIXTURE_TEST==='1' ? '1' : '0',
    SPINON_CLI_PREVIEW:dev ? '1' : '0', SPINON_CLI_PLATFORM:platform, SPINON_CLI_ID:id,
    SPINON_CLI_FILE:platformActions?.file ? '1' : '0',
    SPINON_CLI_HAPTIC:platformActions?.selection ? '1' : '0',
    SPINON_CLI_CAMERA:platformActions?.cameraReason ?? '',
    SPINON_CLI_PLATFORM_EVENTS:platformEvents ? '1' : '0',
    SPINON_CLI_EXTERNAL:allowed ? '1' : '0',
    SPINON_CLI_SCHEME:linkScheme ?? '',
    SPINON_CLI_SETTINGS:storageId ? '1' : '0',
    SPINON_CLI_NETWORK:network ? '1' : '0',
    SPINON_CLI_OTA:ota ? '1' : '0',
    SPINON_CLI_EMBED:graphTarget ? '1' : '0',
    CARGO_TARGET_DIR:target, CARGO_PROFILE_RELEASE_PANIC:'abort', IPHONEOS_DEPLOYMENT_TARGET:'18.0',
    CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER:join(ndk,'aarch64-linux-android29-clang'),
    CC_aarch64_linux_android:join(ndk,'aarch64-linux-android29-clang'),
    CXX_aarch64_linux_android:join(ndk,'aarch64-linux-android29-clang++'),
    AR_aarch64_linux_android:join(ndk,'llvm-ar')};
  const work = mkdtempSync(join(tmpdir(),'spinon-native-'));
  const raw = join(work,'native');
  const app = (document ? 'Spinon' : 'Counter') + (platform === 'ios' ? '.app' : '.apk');
  try {
    // 컴파일러 원시 문자열의 종료 구분자가 앱 본문에 있어도 혼동하지 않는다.
    const token = 'S' + randomBytes(7).toString('hex');
    demand(!code.includes(')' + token + '"') && !code.includes('\0') && Buffer.byteLength(code) <= 8388608,
      'BUILD','앱 번들 크기 또는 문자열을 확인하세요. 한도는 8 MiB입니다.');
    demand(!graphTarget || (document && !graphTarget.includes(')' + token + '"') &&
      !graphTarget.includes('\0') && Buffer.byteLength(graphTarget)<=32768),
      'BUILD','내장 그래프 대상이 올바르지 않습니다.');
    if (ota) demand(!dev && graphTarget && !network && !storageId && !linkScheme && !allowed &&
      !ota.includes(')' + token + '"') && !ota.includes('\0') && Buffer.byteLength(ota)<=32768,
      'BUILD','서명 앱 설정을 확인하세요.');
    env.SPINON_CLI_EXTENSION = nativeModule ? stageNativeModule(work,platform,nativeModule) : '';
    env.SPINON_CLI_RENDERER = join(work,'renderer.inc');
    const literal = (name,value) => 'static constexpr char '+name+'[] = R"'+token+'('+value+')'+token+'";\n';
    if (document) demand(!shell.includes(')' + token + '"') && !shell.includes('\0'),'BUILD','앱 문서 문자열을 확인하세요.');
    const destinations = allowed
      ? 'static constexpr const char *kExternalLinks[] = {'+allowed.map(v=>JSON.stringify(v)).join(',')+'};\n'
      : '';
    writeFileSync(env.SPINON_CLI_RENDERER, destinations + (ota ? literal('kOtaPolicy',ota) : '') + literal('kRenderer',code) + (linkScheme ? literal('kLinkScheme',linkScheme) : '') + (storageId ? literal('kStorageId',storageId) : '') + (graphTarget ? literal('kGraphTarget',graphTarget) : '') + (network ? literal('kNetworkOrigin',network) : '') + (document ? literal('kShell',shell) : '') +
      (document && dev && !pick && !graphTarget && !ota && process.env.SPINON_CLI_FRAME_PROBE === '1'
        ? '#define SPINON_CLI_FRAME_PROBE 1\n' : '') +
      (document && dev ? 'static constexpr bool kPick = '+(pick === true)+';\n' : ''));
    const commands = [
      ['cargo',['build','--locked','--release','--target',targets[platform],'-p','spinon-ffi','--features',document ? (dev ? 'cli-document-preview' : 'c04-runtime-gpu') + (weighted ? ',weighted-app-scheduler' : '') + (network ? ',network-host' : '') + (storageId ? ',settings-host' : '') + (ota ? ',ota-preview' : graphTarget ? ',embedded-graph' : '') : 's05-counter-app-fixture-test']],
      ['bash',[join(host,'build.sh'),raw,target,...(document ? ['document'] : [])]],
    ];
    for (const [cmd,args] of commands) {
      const result = run(cmd,args,{cwd:root,env,timeout:1200000});
      if (!result.ok) {
        const reason = result.stderr.split('\n').find(line => /error|failed|not found/i.test(line));
        throw new Diagnostic('BUILD','네이티브 빌드에 실패했습니다. doctor로 환경을 확인하세요.',
          {platform,stage:cmd,reason:reason?.replaceAll(root,'').replaceAll(work,'').slice(0,180) || result.error});
      }
    }
    cpSync(join(raw,app),join(directory,app),{recursive:true});
    if (!document) copyFileSync(join(raw,'check'),join(directory,'check'));
    writeFileSync(join(directory,'preview.json'),JSON.stringify({id,app,dev})+'\n');
    return {app,id};
  } finally {
    rmSync(work,{recursive:true,force:true});
  }
}

// 하나의 원자적 파일 교체로 셸과 JS를 함께 교체한다. 길이는 UTF-8 바이트 단위다.
export function documentPreview(shell, code, target) {
  const valid = (v, max) => typeof v === 'string' && v.length && v.isWellFormed() &&
    !v.includes('\0') && Buffer.byteLength(v) <= max;
  demand(valid(shell,1048576) && valid(code,8388608),'BUILD','개발 문서와 JS의 길이·문자열을 확인하세요.');
  const graph=target!==undefined;
  demand(!graph || valid(target,32768),'BUILD','개발 그래프 대상이 잘못됐습니다.');
  const header = Buffer.alloc(graph?16:12);
  header.write(graph?'SPG1':'SPN1');
  header.writeUInt32BE(Buffer.byteLength(shell),4);
  header.writeUInt32BE(Buffer.byteLength(code),8);
  if (graph) header.writeUInt32BE(Buffer.byteLength(target),12);
  return Buffer.concat([header,Buffer.from(shell),Buffer.from(code),...(graph?[Buffer.from(target)]:[])]);
}

// 원본 파일 이름과 확인된 위치만 보낸다. 예외 메시지와 절대 경로는 사용하지 않는다.
export function issueFile(code,file) {
  if (code==='PROJECT') return 'App.css';
  if (typeof file!=='string' || file.length>240 || /[\\:\p{C}]/u.test(file) ||
      file.split('/').some(part=>!part || part==='.' || part==='..')) return null;
  const name=file.split('/').at(-1);
  return /^[\p{L}\p{M}\p{N}._ -]{1,64}\.(?:[cm]?[jt]sx?|vue|svelte)$/u.test(name) ? name : null;
}

export function issueText(issue) {
  if (!issue) return '';
  const {code} = issue;
  const {file,line,column} = issue.details ?? issue;
  const title = code === 'PROJECT' ? '스타일 오류' : code === 'RUNTIME' ? '실행 오류' : '빌드 오류';
  const name=issueFile(code,file);
  const position = [line,column].every(n=>Number.isSafeInteger(n) && n>=1 && n<=99999999);
  const location = name && position ? name+':'+line+':'+column : name;
  return title+(location ? '  ·  '+location : '')+'\n수정한 파일을 저장하면 다시 시도합니다.';
}

export function stylePacket(css,pid,ticket) {
  demand(typeof css === 'string' && css.isWellFormed() && Buffer.byteLength(css)<=1048576 &&
    !/<\/style|\0/i.test(css) && [pid,ticket].every(n=>Number.isInteger(n) && n>0 && n<=0xffffffff),
    'BUILD','개발 스타일의 내용과 대상 번호를 확인하세요.');
  return updatePacket('SPC1',css,pid,ticket);
}

export function refreshPacket(script,pid,ticket) {
  demand(typeof script === 'string' && script.length && script.isWellFormed() &&
    !script.includes('\0') && Buffer.byteLength(script) <= 8388608 &&
    [pid,ticket].every(n=>Number.isInteger(n) && n>0 && n<=0xffffffff),
    'BUILD','개발 JS의 내용과 대상 번호를 확인하세요.');
  return updatePacket('SPJ1',script,pid,ticket);
}

function updatePacket(magic,body,pid,ticket) {
  const header = Buffer.alloc(16);
  header.write(magic);
  header.writeUInt32BE(pid,4);
  header.writeUInt32BE(ticket,8);
  header.writeUInt32BE(Buffer.byteLength(body),12);
  return Buffer.concat([header,Buffer.from(body)]);
}

function command(bin,args,input) {
  const result = run(bin,args,{input,timeout:45000});
  demand(result.ok,'DEVICE','개발 앱과 통신할 수 없습니다. 기기와 실행 상태를 확인하세요.',
    {operation:args[0] === '-s' ? args[2] : args[0], status:result.error});
  return result.out;
}

// 회전 중 제출이 무효화되면 검사한 파일도 열기 전에 사라진다.
// 열기에 성공한 경우에는 파일이 나중에 사라져도 읽기 실패를 그대로 돌려준다.
export const androidTreeRead = 'if test -f files/trace.txt.tree; then ' +
  '{ head -c 65537; exit $?; } <files/trace.txt.tree || test ! -e files/trace.txt.tree; fi';

export function preview(device, directory, packageInfo, inspectorPath) {
  const ios = device.platform === 'ios';
  const {id,app} = packageInfo;
  const isDocument = app === (ios ? 'Spinon.app' : 'Spinon.apk');
  demand(/^dev\.spinon\.preview\.p[a-f0-9]{16}$/.test(id),'DEVICE','개발 앱 식별자가 잘못됐습니다.');
  const sim = (action,...args) => command('xcrun',[...simctl,action,device.id,...args]);
  const android = (...args) => command(adb,['-s',device.id,...args]);
  const shell = (...args) => android('shell',...args);
  const inside = script => shell("run-as " + id + " sh -c '" + script + "'");
  let installed = false, docs, pid, seen = 0, ticket = 0;
  function write(name, contents) {
    if (ios) {
      writeFileSync(join(docs,name+'.tmp'),contents);
      renameSync(join(docs,name+'.tmp'),join(docs,name));
    } else {
      // exec-in은 수신 프로세스의 쓰기 완료를 보장하지 않는다. 종료와 내용 모두 확인한다.
      const tmp = 'files/'+name+'.tmp';
      command(adb,['-s',device.id,'shell','-T', "run-as "+id+" sh -c 'cat > "+tmp+"'"],contents);
      const expected = createHash('sha256').update(contents).digest('hex');
      demand(inside('sha256sum '+tmp).split(' ')[0] === expected, 'DEVICE',
        'Android에 복사한 파일이 일치하지 않습니다. 기존 파일을 유지합니다.');
      inside('mv '+tmp+' files/'+name);
    }
  }
  function trace() {
    if (!ios) return inside('if test -e files/trace.txt; then cat files/trace.txt; fi');
    const file = join(docs,'trace.txt');
    return existsSync(file) ? readFileSync(file,'utf8').trim() : '';
  }
  function documentTree() {
    if (!ios) {
      const current = shell('pidof',id);
      demand(current === pid,'STALE','앱 프로세스가 교체됐습니다.');
      return inside(androidTreeRead);
    }
    try { process.kill(Number(pid),0); }
    catch { throw new Diagnostic('STALE','앱 프로세스가 종료됐습니다.'); }
    const path = join(docs,'trace.txt.tree');
    try {
      const file = lstatSync(path);
      if (!file.isFile() || file.size > 65536) return '';
      return readFileSync(path,'utf8');
    } catch (error) {
      if (error.code === 'ENOENT') return '';
      throw error;
    }
  }
  async function submit(kind,body,signal) {
    if (!isDocument || !pid) return false;
    const request = ++ticket;
    try {
      if (kind === 'style') write('trace.txt.css',stylePacket(body,Number(pid),request));
      else write('trace.txt.js',refreshPacket(body,Number(pid),request));
      const prefix = pid+' '+kind+' '+request+' ';
      const deadline = performance.now()+3500;
      while (!signal.aborted && performance.now() < deadline) {
        await sleep(100);
        const line = trace().split('\n').find(s=>s.startsWith(prefix));
        if (line) return line === prefix+'submitted';
      }
    } catch (error) {
      if (!(error instanceof Diagnostic) && !error.code) throw error;
    }
    return false;
  }
  function launch() {
    seen = 0;
    if (ios && inspectorPath) write('trace.txt.socket',inspectorPath);
    if (ios) pid = sim('launch',id).split(' ').at(-1);
    else {
      shell('am','start','-W','-n',id+'/dev.spinon.counter.'+(isDocument ? 'SpinonActivity' : 'CounterActivity'));
      pid = shell('pidof',id);
    }
    demand(/^\d+$/.test(pid),'RUNTIME','앱 프로세스가 시작되지 않았습니다.');
  }
  return {
    install(initial) {
      const found = ios ? sim('listapps').includes(id) : shell('pm','list','packages',id);
      demand(!found,'DEVICE','같은 식별자의 앱이 있습니다. 기존 앱을 유지합니다.');
      if (ios) sim('install',join(directory,app));
      else demand(android('install',join(directory,app)).includes('Success'),'DEVICE','개발 APK 설치 실패');
      installed = true;
      if (ios) docs = join(sim('get_app_container',id,'data'),'Documents');
      if (initial) {
        // 앱이 한 번도 실행되지 않았으면 아직 전용 폴더가 없을 수 있다.
        if (ios) mkdirSync(docs,{recursive:true,mode:0o700});
        else inside('mkdir -p files');
        write('document.bin',documentPreview(initial.shell,initial.code));
      }
      launch();
    },
    inspectorReady() {
      if (ios) return !!inspectorPath && lstatSync(inspectorPath,{throwIfNoEntry:false})?.isSocket();
      return inside('if test -S files/trace.txt.cdp && command -v nc >/dev/null; then echo ready; fi') === 'ready';
    },
    diagnostic(issue) {
      if (isDocument && pid) write('trace.txt.issue',pid+'\n'+issueText(issue));
    },
    style(css,signal) { return submit('style',css,signal); },
    update(script,signal) { return submit('refresh',script,signal); },
    restart(code, documentShell, target) {
      demand(Buffer.byteLength(code) <= 8388608 && !code.includes('\0'),'BUILD','지원하지 않는 번들 크기나 문자열입니다.');
      if (isDocument) write('document.bin',documentPreview(documentShell,code,target));
      else write('preview.js',code);
      if (ios) {
        if (pid) run('xcrun',[...simctl,'terminate',device.id,id]);
        for (const name of ['trace.txt','trace.txt.tree','trace.txt.css','trace.txt.js','trace.txt.issue','proof']) rmSync(join(docs,name),{force:true});
      } else {
        shell('am','force-stop',id);
        inside('rm -f files/trace.txt files/trace.txt.tree files/trace.txt.css files/trace.txt.js files/trace.txt.issue files/proof files/trace.txt.cdp');
      }
      launch();
    },
    async refresh(last, signal, invalidate, runtime) {
      const lines = trace().split('\n').filter(Boolean);
      demand(lines.every(line => line.startsWith(pid+' ')),'STALE','앱 프로세스가 교체됐습니다.');
      const prefix = pid+' diagnostic ';
      for (const line of lines.slice(seen)) {
        if (line.startsWith(prefix)) runtime.report(line.slice(prefix.length));
      }
      seen = lines.length;
      if (runtime.failed) return null;
      if (isDocument) {
        if (lines.includes(pid+' document failed')) {
          runtime.report('exception 0 0 0');
          return null;
        }
        if (!lines.includes(pid+' document submitted')) return null;
        const tree = parseDocumentTree(documentTree(),pid);
        if (!tree) {
          invalidate();
          return {pid,source:'gpu-submit',frame:last?.frame};
        }
        if (last?.pid === pid && tree.frame <= last.frame) {
          if (tree.frame < last.frame) invalidate();
          return null;
        }
        return tree;
      }
      demand(!lines.some(line => /^\d+ (surface|tap|confirm) -/.test(line)),
        'RUNTIME','앱 실행이 실패했습니다. 버튼의 숫자와 처리기를 확인하세요.');
      const row = lines.findLast(line => line.startsWith(pid+' frame '));
      if (!row || lines.findLastIndex(line => line.endsWith(' pause')) > lines.lastIndexOf(row)) {
        invalidate();
        return null;
      }
      const [surface,frame,document,render,node,sequence,value,width,height] = row.split(' ').slice(2).map(Number);
      demand([surface,frame,document,render,node,sequence,value,width,height].every(Number.isSafeInteger),
        'RUNTIME','프레임 형식을 확인하세요.');
      if (last?.pid === pid && last.frame === frame) return null;
      invalidate();
      const png = join(directory,'screen.png');
      try {
        if (ios) sim('io','screenshot','--type=png',png);
        else {
          const shot = spawnSync(adb,['-s',device.id,'exec-out','screencap','-p'],{maxBuffer:32*1024*1024,timeout:15000});
          demand(shot.status === 0,'DEVICE','Android 화면을 읽을 수 없습니다.');
          writeFileSync(png,shot.stdout,{mode:0o600});
        }
        const check = run(join(directory,'check'),[png,...[width,height,value,surface,frame].map(String)]);
        if (!check.ok || signal.aborted) return null;
      } finally { rmSync(png,{force:true}); }
      const receipt = pid+' confirm 0 '+surface+' '+frame;
      if (!lines.includes(receipt)) write('proof',surface+' '+frame+'\n');
      for (let i=0; i<24 && !signal.aborted; ++i) {
        const current = trace().split('\n');
        if (current.findLast(line=>line.startsWith(pid+' frame ')) !== row) return null;
        if (current.includes(receipt)) return {pid,surface,frame,document,render,node,sequence,value,width,height};
        await sleep(90);
      }
      return null;
    },
    stop() {
      if (installed) {
        if (ios) sim('uninstall',id);
        else demand(android('uninstall',id).includes('Success'),'DEVICE','개발 앱 제거 실패',{id});
        installed = false;
      }
    },
  };
}
