#!/usr/bin/env node
import { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js';
import { StdioServerTransport } from '@modelcontextprotocol/sdk/server/stdio.js';
import { z } from 'zod';
import { demand, Diagnostic, devices, diagnostics, exits, project, projectInfo, version } from './common.mjs';
import { query } from './session.mjs';

function respond(command, action) {
  const base = {schemaVersion:1,version,command};
  try {
    return {...base,ok:true,data:action()};
  } catch (e) {
    const {code,message,details} = e instanceof Diagnostic ? e :
      new Diagnostic('INTERNAL','개발 정보를 읽을 수 없습니다.');
    return {...base,ok:false,error:{code,message,details}};
  }
}

async function serve(directory) {
  const server = new McpServer({name:'spinon',version});
  const platform = z.enum(['web','ios','android']);
  const session = z.string().regex(/^[a-f0-9]{24}$/);
  const revision = z.string().regex(/^[1-9][0-9]{0,15}$/);
  const selection = {session,platform:platform.optional(),device:z.string().min(1).max(80).optional()};
  const scope = {project:directory};
  const summary = () => query('sessions',scope);
  const targets = p => p ? [p] : ['web','android','ios'];

  function resource(name, description, action) {
    server.registerResource(name,'spinon://local/'+name,{description,mimeType:'application/json'}, uri => ({
      contents:[{uri:uri.href,mimeType:'application/json',text:JSON.stringify(respond(name,action))}],
    }));
  }
  resource('project','현재 프로젝트의 설정 버전과 개발 대상',()=>{
    const {renderer} = projectInfo(directory);
    return {schemaVersion:1,entry:'App.jsx',platforms:targets(),host:renderer ?? 'numeric-button'};
  });
  resource('sessions','현재 프로젝트에서 실행 중인 세션',summary);
  resource('devices','로컬 브라우저와 가상 기기 목록',()=>({devices:targets().flatMap(devices)}));
  resource('builds','활성 세션별 최근 JS 빌드 정보',()=>({
    profiles:summary().sessions.map(s=>query('profile',{...scope,session:s.session})),
  }));

  function tool(name, command, description, shape, action) {
    server.registerTool(name,{
      description, inputSchema:z.strictObject(shape),
      annotations:{readOnlyHint:true,destructiveHint:false,idempotentHint:true,openWorldHint:false},
    },args=>{
      const packet = respond(command,()=>action(args));
      return {content:[{type:'text',text:JSON.stringify(packet)}],structuredContent:packet,isError:!packet.ok};
    });
  }
  tool('list_devices','devices','선택한 플랫폼의 로컬 대상 조회',{platform:platform.optional()},
    ({platform})=>({devices:targets(platform).flatMap(devices)}));
  tool('get_diagnostics','doctor','도구 설치 상태 조회',{platform:platform.optional()},({platform})=>{
    const results = targets(platform).map(diagnostics);
    demand(results.every(x=>x.ready),'TOOLCHAIN','누락된 도구를 확인하세요.',{results});
    return {results};
  });
  tool('list_sessions','sessions','프로젝트 내 활성 세션 조회',{platform:platform.optional()},
    args=>query('sessions',{...args,...scope}));
  for (const [name,command,description,extra] of [
    ['inspect_selected','inspect','선택 모드에서 누른 화면 요소와 선택적 CSS 값',{revision,styles:z.boolean().optional()}],
    ['inspect_tree','inspect','지정한 화면의 노드 목록',{revision}],
    ['inspect_node','inspect','지정한 화면의 단일 노드와 선택적 CSS 값',{revision,styles:z.boolean().optional(),node:z.string().regex(/^[1-9][0-9]{0,15}$/)}],
    ['get_logs','logs','세션의 최근 개발 이벤트',{limit:z.number().int().min(1).max(100).optional()}],
    ['get_profile','profile','세션의 최근 JS 빌드 시간과 크기',{}],
  ]) {
    tool(name,command,description,{...selection,...extra},args=>query(command,{...args,...scope,selected:name === 'inspect_selected'}));
  }
  await server.connect(new StdioServerTransport());
}

try {
  demand(process.argv.length === 3,'USAGE','프로젝트 경로 하나를 지정하세요.');
  await serve(project(process.argv[2]));
} catch (e) {
  process.stderr.write((e instanceof Diagnostic ? e.message : '로컬 MCP 서버를 열 수 없습니다.')+'\n');
  process.exitCode = exits[e.code] || 1;
}
