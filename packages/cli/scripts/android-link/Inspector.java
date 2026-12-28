package dev.spinon.record.inspect;

import android.app.Instrumentation;
import android.os.Bundle;
import android.os.SystemClock;
import android.text.Spanned;
import android.text.style.ClickableSpan;
import android.view.accessibility.AccessibilityNodeInfo;

// 검사 패키지와 출석 기록 앱은 프로세스를 공유하지 않는다.
public final class Inspector extends Instrumentation {
    private String target;
    private boolean lists, titles, resetTitles, buttonName;
    private final StringBuilder trace = new StringBuilder();

    @Override public void onCreate(Bundle arguments) {
        super.onCreate(arguments);
        target = arguments.getString("target");
        lists = "true".equals(arguments.getString("lists"));
        titles = "title".equals(arguments.getString("lists"));
        resetTitles = "reset".equals(arguments.getString("lists"));
        buttonName = "button".equals(arguments.getString("lists"));
        start();
    }

    private static void require(boolean ok, String detail) {
        if (!ok) throw new AssertionError(detail);
    }

    private AccessibilityNodeInfo find(AccessibilityNodeInfo node, String name) {
        if (node == null || !node.isVisibleToUser() || !target.equals(node.getPackageName())) return null;
        if (name.equals(node.getContentDescription()) || name.contentEquals(
                node.getText() == null ? "" : node.getText())) return node;
        for (int i=0; i<node.getChildCount(); i++) {
            AccessibilityNodeInfo child = find(node.getChild(i),name);
            if (child != null) return child;
        }
        return null;
    }

    private AccessibilityNodeInfo await(String name) {
        for (int i=0; i<60; i++) {
            AccessibilityNodeInfo root = getUiAutomation().getRootInActiveWindow();
            if (find(root,"출석 기록") != null) {
                AccessibilityNodeInfo result = find(root,name);
                if (result != null) {
                    trace.append(name).append("=").append(result.getClassName()).append(" ");
                    return result;
                }
            }
            SystemClock.sleep(100);
        }
        throw new AssertionError("대상을 찾지 못함 " + name);
    }

    private int count(AccessibilityNodeInfo node, String label) {
        if (node == null || !node.isVisibleToUser() || !target.equals(node.getPackageName())) return 0;
        int found = label == null ? (node.getCollectionInfo()==null ? 0 : 1)
            : (label.equals(node.getContentDescription()) || label.equals(node.getText()) ? 1 : 0);
        for (int i=0; i<node.getChildCount(); i++) found += count(node.getChild(i),label);
        return found;
    }

    private void checkList(boolean saved) {
        AccessibilityNodeInfo root = getUiAutomation().getRootInActiveWindow();
        require(find(root,"출석 기록") != null,"검사 창");
        require(count(root,null)==(saved ? 1 : 0),"목록 개수");
        require(count(root,"참가자 73")==(saved ? 1 : 0),"참가자 중복");
        if (!saved) {
            trace.append("목록 없음 ");
            return;
        }
        AccessibilityNodeInfo row = find(root,"참가자 73");
        AccessibilityNodeInfo parent = row.getParent();
        require(parent!=null && "android.widget.ListView".contentEquals(parent.getClassName()),"목록 부모");
        AccessibilityNodeInfo.CollectionInfo collection = parent.getCollectionInfo();
        require(collection!=null && collection.getRowCount()==1 && collection.getColumnCount()==1,"목록 크기");
        AccessibilityNodeInfo.CollectionItemInfo item = row.getCollectionItemInfo();
        require(item!=null && item.getRowIndex()==0 && item.getRowSpan()==1 &&
            item.getColumnIndex()==0 && item.getColumnSpan()==1,"행 번호");
        trace.append("ListView[1×1] row=0 ");
    }

    private int heads,panes;
    private void titleTree(AccessibilityNodeInfo node, String label) {
        if (node==null || !target.equals(node.getPackageName())) return;
        if (node.isHeading()) {
            require(label.contentEquals(node.getContentDescription()), "제목 갱신 누락");
            heads++;
        }
        if (node.getPaneTitle()!=null) {
            require(label.contentEquals(node.getPaneTitle()),"화면 이름 갱신 누락");
            panes++;
        }
        for (int i=0;i<node.getChildCount();i++) titleTree(node.getChild(i),label);
    }

    private void title(String label,String button) {
        title(label,label,button);
    }

    private void title(String stage,String label,String button) {
        int expected = label==null ? 0 : 1;
        for (int i=0;i<50;i++) {
            AccessibilityNodeInfo root=getUiAutomation().getRootInActiveWindow();
            if (find(root,stage)!=null) {
                heads=panes=0;
                titleTree(root,label==null ? "" : label);
                if (heads==expected && panes==expected) {
                    trace.append(stage).append(" heading=").append(heads).append(" paneTitle=").append(panes).append(" ");
                    if (button!=null) {
                        AccessibilityNodeInfo action=find(root,button);
                        require(action!=null && action.performAction(AccessibilityNodeInfo.ACTION_CLICK),"제목 화면 이동");
                    }
                    return;
                }
            }
            SystemClock.sleep(120);
        }
        throw new AssertionError(label+" heading="+heads+" paneTitle="+panes);
    }

    private AccessibilityNodeInfo button;
    private void buttons(AccessibilityNodeInfo node) {
        if (node==null || !node.isVisibleToUser() || !target.equals(node.getPackageName())) return;
        if ("android.widget.Button".contentEquals(node.getClassName())) {
            require(button==null,"중복 버튼");
            button=node;
        }
        for (int i=0;i<node.getChildCount();i++) buttons(node.getChild(i));
    }

    private String buttonName() {
        if (button==null) return null;
        CharSequence desc=button.getContentDescription();
        if (desc==null) desc=button.getText();
        require(button.isEnabled()&&button.isClickable(),"버튼 활성 상태");
        return desc==null?"":desc.toString();
    }

    private void checkButton() {
        String[] labels={"Continue",null,null,"Fallback","Space","","Named"};
        AccessibilityNodeInfo saved=null;
        for (int i=0;i<labels.length;i++) {
            String label="단계 "+i+" 호출 "+(i==0?0:1);
            boolean found=false;
            for (int j=0;j<90;j++) {
                AccessibilityNodeInfo root=getUiAutomation().getRootInActiveWindow();
                if (find(root,"버튼 이름")!=null && find(root,label)!=null) {
                    button=null;
                    buttons(root);
                    found=true;
                    break;
                }
                SystemClock.sleep(60);
            }
            require(found,label);
            // 단계 문구를 처음 받은 OS 트리와 고정 간격으로 다시 읽은 트리를 모두 남긴다.
            trace.append(label).append(" first=[").append(buttonName()).append("]");
            for (int delay:new int[]{250,250,0}) {
                SystemClock.sleep(delay);
                if (delay==0) require(getUiAutomation().clearCache(),"캐시 무효화");
                AccessibilityNodeInfo root=getUiAutomation().getRootInActiveWindow();
                require(find(root,label)!=null,"단계 변경");
                button=null;
                buttons(root);
                String name=buttonName();
                trace.append(" [").append(name).append("]");
                require(java.util.Objects.equals(labels[i],name),"버튼 이름");
            }
            trace.append(" ");
            if (i==0) {
                saved=button;
                require(saved.performAction(AccessibilityNodeInfo.ACTION_CLICK),"버튼 실행");
                trace.append("action=1 ");
            } else if (i==1||i==2) {
                require(!saved.performAction(AccessibilityNodeInfo.ACTION_CLICK),"제거 전 객체 재실행");
                trace.append("stale=0 ");
            }
        }
    }

    private void check() {
        require(target.matches("dev\\.spinon\\.preview\\.p[0-9a-f]{16}"),"앱 식별자");
        if (buttonName) { checkButton(); return; }
        if (resetTitles) {
            title("유효","화면 제목","다음");
            for (String stage : new String[]{"미지정","중복","공백"}) title(stage,null,"다음");
            title("복구","다음 제목",null);
            return;
        }
        if (titles) {
            title("처음 목록","상세 열기");
            title("상세 42","상세 교체");
            title("상세 43","목록으로");
            title("처음 목록",null);
            return;
        }
        await("기록 없음");
        if (lists) checkList(false);
        Bundle text = new Bundle();
        text.putCharSequence(AccessibilityNodeInfo.ACTION_ARGUMENT_SET_TEXT_CHARSEQUENCE,"73");
        require(await("번호").performAction(AccessibilityNodeInfo.ACTION_SET_TEXT,text),"입력 처리");
        await("입력 73");
        AccessibilityNodeInfo save = await("저장");
        require("android.widget.Button".contentEquals(save.getClassName()) && save.isEnabled(),"저장 상태");
        require(save.performAction(AccessibilityNodeInfo.ACTION_CLICK),"저장 처리");
        await("참가자 73");
        require(!await("저장").isEnabled(),"비활성 상태");
        if (lists) checkList(true);
        AccessibilityNodeInfo reset = await("다시 쓰기");
        require("android.widget.TextView".contentEquals(reset.getClassName()),"링크 역할");
        require(reset.getContentDescription()==null && reset.isEnabled() && reset.isClickable(),"링크 상태");
        require(reset.getText() instanceof Spanned,"링크 범위");
        Spanned label = (Spanned)reset.getText();
        ClickableSpan[] links = label.getSpans(0,label.length(),ClickableSpan.class);
        require(links.length==1 && label.getSpanStart(links[0])==0 &&
                label.getSpanEnd(links[0])==label.length(),"링크 범위의 수 또는 위치");
        trace.append(links[0].getClass().getName()).append("[0,").append(label.length()).append(") ");
        // 서비스가 받은 OS 범위를 실행한다. 원래 앱 View에 대한 참조는 없다.
        links[0].onClick(null);
        await("기록 없음");
        require(!await("저장").isEnabled(),"초기화 상태");
        if (lists) checkList(false);
    }

    @Override public void onStart() {
        Bundle result = new Bundle();
        try {
            check();
            result.putString("observation",trace.toString());
            finish(0,result);
        } catch (RuntimeException | AssertionError e) {
            result.putString("failure",trace+"거절 "+e.getMessage());
            finish(1,result);
        }
    }
}
