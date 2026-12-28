import {apiVersion,getModule,modules,type ModuleKind} from './generated/modules.mjs';
import {call} from './generated/native.mjs';

const action: ModuleKind='camera';
const permission: 'camera'=getModule(action,apiVersion).permission;
const mode: 'signal'=getModule('network',apiVersion).cancel;
const result: Promise<string>=call(getModule('extension',apiVersion).methods[0],'73');
// @ts-expect-error 생성한 설정에는 파일 선택이 없다.
getModule('file',apiVersion);
// @ts-expect-error 실행 환경의 API 번호가 다르다.
getModule('extension','0.0.0');
// @ts-expect-error 등록한 메서드는 읽기 전용이다.
modules.extension.methods[0]='format';
// @ts-expect-error 선언하지 않은 사용자 메서드다.
call('open','73');
