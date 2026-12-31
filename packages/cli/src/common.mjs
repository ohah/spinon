import { nativeModuleInfo } from './native-module.mjs';
import { spawnSync } from 'node:child_process';
import { readFileSync, existsSync, lstatSync, realpathSync } from 'node:fs';
import { resolve, join } from 'node:path';
import { homedir } from 'node:os';
import { fileURLToPath } from 'node:url';

export const version = '0.1.0';
export const root = fileURLToPath(new URL('../../../', import.meta.url));
export const host = join(root, 'spikes/js-compat/counter-app');
export const localWebView = join(root,'packages/react/src/local-web-view.mjs');
export const virtualList = join(root,'packages/react/src/virtual-list.mjs');
export const documentHost = join(root,'packages/react/src/document.mjs');
export const sdk = process.env.ANDROID_SDK_ROOT || process.env.ANDROID_HOME || join(homedir(), 'Library/Android/sdk');
export const adb = join(sdk, 'platform-tools/adb');
export const v8 = resolve(process.env.SPINON_V8_DIR || join(root, 'build/v8-source/v8'));
export const ndk = join(sdk, 'ndk', readFileSync(join(root,'tools/android-ndk-version.txt'),'utf8').trim(),
  'toolchains/llvm/prebuilt/darwin-x86_64/bin');
export const expectedV8 = readFileSync(join(root, 'tools/v8/v8-revision.txt'), 'utf8').trim();
export const targets = {android:'aarch64-linux-android', ios:'aarch64-apple-ios-sim'};
export const simctl = ['simctl', ...(process.env.SPINON_SIM_DEVICE_SET ? ['--set', process.env.SPINON_SIM_DEVICE_SET] : [])];

export class Diagnostic extends Error {
  constructor(code, message, details = {}) {
    super(message);
    this.code = code;
    this.details = details;
  }
}
export const exits = {USAGE:2, PROJECT:3, TOOLCHAIN:4, DEVICE:5, BUILD:6, RUNTIME:7, STALE:8, INTERNAL:1};
export function demand(valid, code, message, details) {
  if (!valid) throw new Diagnostic(code, message, details);
}

// 동기 실행과 스트림 검증기의 표준 출력에 같은 바이트 한도를 적용한다.
export const toolOutputLimit = 8*1024*1024;

export function run(bin, args, options = {}) {
  const result = spawnSync(bin, args, {
    encoding:'utf8', timeout:15000, maxBuffer:toolOutputLimit, ...options,
  });
  // 원문을 검증하는 호출자는 잘못된 바이트와 앞뒤 공백까지 직접 판정한다.
  const out = options.encoding === 'buffer' ? result.stdout ?? Buffer.alloc(0) : result.stdout?.trim() || '';
  return { ok:result.status === 0 && !result.error, out,
    error:result.error?.code || (result.signal ? 'INTERRUPTED' : result.status),
    stderr:result.stderr?.toString().trim() || '' };
}

export function project(path) {
  return projectInfo(path).directory;
}

export function networkOrigin(value) {
  if (value === undefined) return;
  let url;
  if (typeof value === 'string' && value.length <= 2048) {
    try { url = new URL(value); } catch {}
  }
  demand(url && url.origin === value && (url.protocol === 'https:' ||
    (url.protocol === 'http:' && url.hostname === '127.0.0.1' && url.port && url.port !== '0')),
    'PROJECT','networkOrigin에는 경로 없는 HTTPS 출처 또는 http://127.0.0.1과 포트를 지정하세요.');
  return value;
}

export function externalLinks(values) {
  if (values===undefined) return;
  demand(Array.isArray(values) && values.length>0 && values.length<=32 &&
    new Set(values).size===values.length,'PROJECT','externalLinks에는 서로 다른 주소를 1~32개 지정하세요.');
  for (const value of values) {
    let url;
    if (typeof value==='string' && value.length<=2048 && /^[\x21-\x7e]+$/.test(value) &&
        !/[\\"]|%(?![\da-f]{2})|%(?:0[\da-f]|1[\da-f]|7f)/i.test(value)) {
      try {url=new URL(value);} catch {}
    }
    demand(url && !url.username && !url.password && url.href===value &&
      (url.protocol==='https:' || (url.protocol==='http:' && url.hostname==='127.0.0.1' && url.port && url.port!=='0')),
      'PROJECT','externalLinks에는 정규화한 HTTPS 주소 또는 시험용 127.0.0.1 HTTP 주소와 포트를 입력하세요.');
  }
  return values;
}

export const validLinkScheme=value=>typeof value==='string' && /^spinon-[a-z][a-z0-9-]{0,39}$/.test(value);
export const validStorageId=id=>typeof id==='string' && /^[a-z][a-z0-9_-]{0,63}$/.test(id);

export function validatePlatformActions(value,document) {
  if (value===undefined) return;
  demand(document && value!==null && typeof value==='object' && !Array.isArray(value) &&
    Object.keys(value).length && Object.keys(value).every(k=>k==='selection'||k==='cameraReason'||k==='file'),
    'PROJECT','platformActions는 문서 앱의 선택 촉각, 파일 선택과 카메라 사용 이유만 받습니다.');
  if (Object.hasOwn(value,'file')) demand(value.file===true,'PROJECT','파일을 선택하려면 true를 입력하세요.');
  if (Object.hasOwn(value,'selection')) demand(value.selection===true,'PROJECT','선택 촉각을 사용하려면 true를 입력하세요.');
  if (Object.hasOwn(value,'cameraReason')) {
    const reason=value.cameraReason;
    demand(typeof reason==='string' && reason.length && reason.trim()===reason && reason.isWellFormed() &&
      !/[\p{Cc}\p{Zl}\p{Zp}]/u.test(reason) && Buffer.byteLength(reason)<=256,
      'PROJECT','카메라 사용 이유는 256바이트 이내의 한 줄 설명으로 입력하세요.');
  }
}

// macOS에서 번들러가 쓰는 실제 폴더 이름을 얻는다. 서로 다른 파일 이름을 일괄 정규화하지 않는다.
export function projectRoot(path) {
  try { return process.platform==='darwin' ? realpathSync.native(path) : realpathSync(path); }
  catch { throw new Diagnostic('PROJECT','프로젝트 경로를 확인할 수 없습니다.'); }
}

function projectFeatures(root,config) {
  const entries=config?.featureEntries;
  if (entries===undefined) return;
  demand(config.renderer==='document' && config.framework===undefined && Array.isArray(entries) && entries.length<=1023,
    'PROJECT','featureEntries는 React 문서 앱의 기능 진입점 목록입니다.');
  const names=new Set(['main']),sources=new Set(['App.jsx']);
  for (const item of entries) {
    const {id,entrySourceKey:file}=item??{};
    demand(typeof id==='string' && id.length && id.trim()===id && id.isWellFormed() &&
      !/\p{Cc}/u.test(id) && Buffer.byteLength(id)<=4096 && !names.has(id) &&
      typeof file==='string' && file.isWellFormed() && !sources.has(file) && Object.keys(item).length===2,
      'PROJECT','기능의 id와 entrySourceKey를 중복 없이 지정하세요.');
    const parts=file.split('/');
    demand(/\.[cm]?[jt]sx?$/.test(file) && !/[\\?#:\p{Cc}]/u.test(file) &&
      parts.every(s=>s && s!=='.' && s!=='..' && s!=='node_modules'),
      'PROJECT','기능 소스는 프로젝트 안의 JS 또는 TS 상대 경로여야 합니다.',{feature:id,file});
    const path=join(root,file);
    let valid=false;
    try { valid=lstatSync(path).isFile() && realpathSync.native(path)===path; } catch {}
    demand(valid,'PROJECT','기능 소스의 실제 경로와 파일 이름을 확인하세요.',{feature:id,file});
    names.add(id);
    sources.add(file);
  }
  return entries.length ? entries : undefined;
}

export function projectInfo(input) {
  try {
    const directory = projectRoot(resolve(input ?? '.'));
    const path = join(directory, 'spinon.json');
    const stat = lstatSync(path);
    if (!stat.isFile() || stat.size > 65536) throw new Error();
    const config = JSON.parse(readFileSync(path,'utf8'));
    const origin = networkOrigin(config?.networkOrigin);
    const {storageId,linkScheme,platformEvents,platformActions,webButtonTaps}=config ?? {};
    if (webButtonTaps!==undefined) demand(config.renderer==='document' && ['same-button','browser'].includes(webButtonTaps),
      'PROJECT','webButtonTaps는 문서 앱에서 same-button 또는 browser로 지정하세요.');
    validatePlatformActions(platformActions,config?.renderer==='document');
    if (platformEvents!==undefined) demand(config.renderer==='document' && typeof platformEvents==='boolean',
      'PROJECT','platformEvents는 문서 앱의 불리언 설정입니다.');
    let nativeModule;
    if (config?.nativeModule!==undefined) {
      demand(config.renderer==='document','PROJECT','네이티브 모듈은 문서 앱의 설정입니다.');
      nativeModule=nativeModuleInfo(directory,config.nativeModule);
    }
    const external=externalLinks(config?.externalLinks);
    if (external) demand(config.renderer==='document','PROJECT','externalLinks는 문서 앱의 설정입니다.');
    if (linkScheme!==undefined) demand(config.renderer==='document' && validLinkScheme(linkScheme),
      'PROJECT','linkScheme은 문서 앱에서 spinon- 다음에 소문자로 시작하는 1~40자의 소문자·숫자·하이픈을 사용하세요.');
    if (storageId!==undefined) demand(config.renderer==='document' && validStorageId(storageId),
      'PROJECT','storageId는 문서 앱에서 영문 소문자로 시작하는 64자 이내의 소문자·숫자·밑줄·하이픈으로 지정하세요.');
    const featureEntries=projectFeatures(directory,config);
    const capabilities={...(featureEntries ? {featureEntries} : {}),...(webButtonTaps ? {webButtonTaps} : {}),...(platformActions ? {platformActions} : {}),...(nativeModule ? {nativeModule} : {}),...(platformEvents ? {platformEvents} : {}),...(external ? {external} : {}),...(linkScheme ? {linkScheme} : {}),...(origin ? {origin} : {}),...(storageId ? {storageId} : {})};
    if (origin && config.renderer !== 'document') throw new Diagnostic('PROJECT','networkOrigin은 문서 앱에서만 지원합니다.');
    if (config?.framework !== undefined) {
      const {framework,entry} = config;
      if (config.schemaVersion===1 && ['vue','svelte'].includes(framework) && config.renderer==='document'
          && entry==='App.'+framework && lstatSync(join(directory,entry)).isFile()) {
        return {directory,renderer:config.renderer,framework,...capabilities};
      }
      throw new Error();
    }
    const file = join(directory, 'App.jsx');
    if (config?.schemaVersion === 1 && config.entry === 'App.jsx' && lstatSync(file).isFile() &&
        (config.renderer === undefined || config.renderer === 'document') &&
        realpathSync(file) === file) return {directory,renderer:config.renderer,...capabilities};
  } catch (error) { if (error instanceof Diagnostic) throw error; }
  throw new Diagnostic('PROJECT', 'spinon.json 버전 1과 App.jsx 또는 문서 앱의 framework와 App.vue·App.svelte를 확인하세요.');
}

export function diagnostics(platform, { javascriptOnly = false } = {}) {
  const checks = [];
  const check = (id, ok, hint) => checks.push({id, ok:Boolean(ok), ...(ok ? {} : {hint})});
  check('node', Number(process.versions.node.split('.')[0]) >= 24, 'Node 24 이상을 사용하세요.');
  for (const name of ['react','react-dom','react-reconciler','react-refresh','magic-string','vite','@rspack/core','@babel/parser','@babel/traverse']) {
    const path = new URL('../node_modules/' + name + '/package.json', import.meta.url);
    const expected = JSON.parse(readFileSync(new URL('../package.json', import.meta.url))).dependencies[name];
    let found;
    try { found = JSON.parse(readFileSync(path)).version; } catch {}
    check(name, found === expected, '저장소에서 bun install --frozen-lockfile을 실행하세요.');
  }
  if (javascriptOnly) return {platform, ready:checks.every(c => c.ok), checks};
  if (platform !== 'web') {
    check('host', process.platform === 'darwin' && process.arch === 'arm64', 'Apple Silicon macOS에서 실행하세요.');
    check('cargo', run('cargo',['--version']).ok, 'Rust 도구를 설치하세요.');
    const rust = run('rustup',['target','list','--installed']);
    check('rust-target', rust.out.split('\n').includes(targets[platform]), 'rustup target add ' + targets[platform]);
    check('xcode', run('xcrun',['--sdk',platform === 'ios' ? 'iphonesimulator' : 'macosx','--show-sdk-path']).ok,
      'Xcode와 해당 SDK를 설치하세요.');
    check('v8-revision', run('git',['-C',v8,'rev-parse','HEAD']).out === expectedV8, 'SPINON_V8_DIR과 고정 리비전을 확인하세요.');
    const variant = platform === 'ios' ? 'boson-ios-sim' : 'boson-android-mac';
    check('v8', existsSync(join(v8, 'out', variant, 'obj/libv8_monolith.a')), variant+' V8을 빌드하세요.');
  }
  if (platform === 'android') {
    check('adb', existsSync(adb), 'Android SDK의 platform-tools를 설치하세요.');
    check('ndk', existsSync(join(ndk,'aarch64-linux-android29-clang')), '고정 NDK를 설치하세요.');
    check('llvm', existsSync(join(v8,'third_party/llvm-build/Release+Asserts/bin/clang++')), 'V8 LLVM을 준비하세요.');
    check('android-sdk', existsSync(join(sdk,'platforms/android-36/android.jar')) &&
      ['d8','apksigner','zipalign','aapt'].every(name => existsSync(join(sdk,'build-tools/36.0.0', name))),
      'Android SDK 36과 build-tools 36.0.0을 설치하세요.');
    check('jdk', run('javac',['-version']).ok && run('keytool',['-help']).ok, 'JDK 17과 PATH를 확인하세요.');
  }
  return {platform, ready:checks.every(c => c.ok), checks};
}

export function devices(platform) {
  if (platform === 'web') return [{id:'local', platform, state:'ready'}];
  const isIos = platform === 'ios';
  const r = isIos ? run('xcrun',[...simctl,'list','devices','available','--json']) : run(adb,['devices']);
  demand(r.ok, 'TOOLCHAIN', '기기 목록을 읽을 수 없습니다. doctor로 설치를 확인하세요.', {platform});
  if (isIos) {
    let table;
    try { table = JSON.parse(r.out).devices; } catch {}
    demand(table && typeof table === 'object','DEVICE','시뮬레이터 기기 목록을 해석하지 못했습니다.');
    return Object.entries(table).filter(([os]) => os.includes('.iOS-')).flatMap(([,items]) => items)
      .filter(d => d.isAvailable && /^[0-9a-f-]{36}$/i.test(d.udid))
      .map(d => ({platform,id:d.udid,state:d.state === 'Booted' ? 'ready' : d.state}));
  }
  return r.out.split(/\r?\n/).flatMap(line => {
    const m = /^(emulator-\d+)\s+(\S+)/.exec(line);
    return m ? [{platform,id:m[1],state:m[2] === 'device' ? 'ready' : m[2]}] : [];
  });
}

export function select(list, id) {
  const ready = list.filter(d => d.state === 'ready' && (!id || d.id === id));
  demand(ready.length === 1, 'DEVICE', 'devices에서 실행 중인 대상 하나를 확인하고 --device로 지정하세요.',
    {matches:ready.length});
  return ready[0];
}
