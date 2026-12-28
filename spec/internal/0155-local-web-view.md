# 0155 · 로컬 안내문용 WebView

2026-12-29 · `0.1.0-draft` · D01 일부 · [사전 판정](../../plan/d01-local-web.md) · [앱 예제](../../packages/cli/examples/local-page/App.jsx) · [관찰 자료](evidence/d01-local-page-2026-12-29/README.md)

React 문서 앱에서 Vite와 Rspack으로 빌드하는 내부 컴포넌트다. [첫 HTML 범위](../0003-web-surface.md#첫-공식-릴리스의-html-범위)는 그대로다. 앱의 일반 태그를 처리하는 기존 GPU 렌더러는 유지한다.

```jsx
import {LocalWebView} from '@spinon/react/local-web-view'

export default function Notice(){
  return <div>
    <LocalWebView title="도서관 공지" text="오늘은 오후 6시에 문을 닫습니다." height={144}/>
  </div>
}
```

## 입력

[LocalWebView](../../packages/react/src/local-web-view.mjs)는 제목과 본문을 일반 문자열로 받는다. title은 최대 96, text는 최대 4,096 UTF-16 코드 단위다. 빈 문자열, 공백뿐인 값, 짝이 없는 서로게이트, 탭과 줄바꿈(LF)을 제외한 ASCII 제어 문자를 거절한다. 임의 HTML, 주소, onClick, children 등 추가 속성과 잘못된 문자열에는 TypeError가 발생한다. 높이 height는 기본 144이며 96~1,024 사이의 CSS px 정수로 받는다. 범위 밖이면 RangeError다. 모바일 렌더러는 한 화면에 둘 이상을 요청하면 변경 묶음을 보내기 전에 TypeError를 던진다.

고정 높이 안에서 긴 글은 잘릴 수 있다. 읽기 전용 안내문 하나가 완전히 보이고 다른 컨트롤과 겹치지 않게 배치한다. 스크롤 영역의 부분 노출, 변환, 투명도와 겹침 순서, 확대·텍스트 선택·내부 터치, 로딩 실패의 일반 복구는 이 실험의 대상에서 제외한다. 외부 주소 열기, 페이지 사이 이동, 쿠키 공유와 앱 메시지 연결을 제공하지 않는다.

## 플랫폼과 수명

- 웹에서는 sandbox 권한을 비운 iframe을 만든다. title로 이름을 주고 srcDoc의 제목·본문 문자 자리에 이스케이프한 값을 넣는다. 모바일의 프로세스 수명과 페이지 저장 방식은 적용하지 않는다.
- 모바일은 문서의 자식 없는 div로 배치 영역을 잡는다. 내부 속성 data-spinon-local-page에 두 문자열의 배열을 저장한다. [컨트롤 생성부](../../crates/spinon-ffi/src/runtime_gpu/ffi/controls/local_page.rs)는 제출된 장면에서 문서와 좌표를 읽어 두 값을 다시 검사하고 각각 텍스트로 이스케이프한 HTML을 만든다. 잘못된 입력, 자식이 있는 영역, 변환되거나 잘린 상자는 일반 안내문으로 내보내지 않는다. 개발 조사 패킷은 안내문의 HTML을 전달하지 않는다.
- [Android](../../packages/cli/native/SpinonLocalPage.java)는 WebView의 네트워크·파일·콘텐츠 접근과 JavaScript를 끈다. 공급자를 열지 못하면 오류 안내를 사용한다. [Activity](../../packages/cli/native/SpinonActivity.java)가 표시 중인 항목만 UI 스레드에서 갱신한다. 화면이 멈추면 숨기고, 표면 소멸 때는 OS가 창 표시 변경을 모두 전달한 뒤 표면이 여전히 없을 때 제거한다. 교체·삭제·종료 시 부모에서 분리하고 destroy를 호출한다.
- [iOS](../../packages/cli/native/local_page.h)는 비영구 저장소와 콘텐츠 JavaScript 비활성 설정으로 WKWebView를 생성한다. 로컬 빈 페이지를 제외한 이동은 거절한다. [호스트](../../packages/cli/native/ios.mm)는 앱이 비활성 상태일 때 가리고 창이 분리되면 로딩을 멈추고 뷰와 대리자를 해제한다.
- 두 모바일은 노드와 내용이 같으면 기존 뷰를 유지한다. 제목과 본문은 하나의 정적 접근성 이름으로 제공한다. 내부 브라우저의 하위 항목을 별도로 읽지 않는다. 화면 읽기 프로그램의 실제 발화 순서와 실기기 메모리 회수 시점은 미검증이다.
