package dev.spinon.record.inspect;

import android.app.Instrumentation;
import android.graphics.Rect;
import android.os.Bundle;
import android.os.SystemClock;
import android.view.InputDevice;
import android.view.MotionEvent;
import android.view.accessibility.AccessibilityNodeInfo;

// 앱 바깥의 UiAutomation으로 접촉 시퀀스를 보내고 실제 접근성 트리에서 결과를 읽는다.
public final class Inspector extends Instrumentation {
    private final StringBuilder trace = new StringBuilder();
    private String target;
    private long start;
    private final Rect box = new Rect();

    @Override public void onCreate(Bundle args) {
        super.onCreate(args);
        target = args.getString("target");
        start();
    }

    private AccessibilityNodeInfo find(AccessibilityNodeInfo node, String label) {
        if (node == null || !target.contentEquals(node.getPackageName()) || !node.isVisibleToUser()) return null;
        if (label.equals(node.getContentDescription()) || label.equals(node.getText())) return node;
        for (int i=0; i<node.getChildCount(); i++) {
            AccessibilityNodeInfo result = find(node.getChild(i), label);
            if (result != null) return result;
        }
        return null;
    }

    private void check(String stage) {
        SystemClock.sleep(450);
        getUiAutomation().clearCache();
        AccessibilityNodeInfo root = getUiAutomation().getRootInActiveWindow();
        AccessibilityNodeInfo button = find(root, "처음");
        if (button == null || !button.isEnabled() || !"android.widget.Button".equals(button.getClassName()) ||
            find(root, "호출 0 0 0") == null || find(root, "대상 0") == null) throw new AssertionError(stage);
        Rect frame = new Rect();
        button.getBoundsInScreen(frame);
        if (frame.isEmpty() || (!box.isEmpty() && !frame.equals(box))) throw new AssertionError("위치");
        box.set(frame);
        trace.append(" ").append(stage).append("=0");
    }

    private void send(int action, int count, int dy) {
        SystemClock.sleep(24);
        if (action == MotionEvent.ACTION_DOWN) start = SystemClock.uptimeMillis();
        MotionEvent.PointerProperties[] props = new MotionEvent.PointerProperties[count];
        MotionEvent.PointerCoords[] points = new MotionEvent.PointerCoords[count];
        for (int i=0; i<count; i++) {
            props[i] = new MotionEvent.PointerProperties();
            props[i].id = i;
            props[i].toolType = MotionEvent.TOOL_TYPE_FINGER;
            points[i] = new MotionEvent.PointerCoords();
            points[i].x = box.centerX()+i*80;
            points[i].y = box.centerY()+dy;
            points[i].pressure = 1;
            points[i].size = 1;
        }
        MotionEvent e = MotionEvent.obtain(start,SystemClock.uptimeMillis(),action,count,props,points,
                0,0,1,1,0,0,InputDevice.SOURCE_TOUCHSCREEN,0);
        try {
            boolean delivered = getUiAutomation().injectInputEvent(e,true);
            trace.append(" ").append(action).append(delivered ? "+" : "-");
            // 취소 이후의 잘못된 입력은 OS에서 먼저 거부할 수도 있다.
            if (!delivered && (action == MotionEvent.ACTION_DOWN || count > 1 ||
                    action == MotionEvent.ACTION_CANCEL || dy != 0)) throw new AssertionError("입력");
        } finally { e.recycle(); }
    }

    @Override public void onStart() {
        Bundle result = new Bundle();
        try {
            for (int i=0; i<60 && find(getUiAutomation().getRootInActiveWindow(),"처음")==null; i++)
                SystemClock.sleep(200);
            check("시작");
            send(MotionEvent.ACTION_DOWN,1,0);
            send(MotionEvent.ACTION_MOVE,1,-box.height());
            send(MotionEvent.ACTION_CANCEL,1,-box.height());
            send(MotionEvent.ACTION_MOVE,1,0);
            send(MotionEvent.ACTION_UP,1,0);
            check("이동취소");
            send(MotionEvent.ACTION_DOWN,1,0);
            send(MotionEvent.ACTION_CANCEL,1,0);
            send(MotionEvent.ACTION_UP,1,0);
            check("직접취소");
            send(MotionEvent.ACTION_DOWN,1,0);
            send(MotionEvent.ACTION_POINTER_DOWN | (1<<MotionEvent.ACTION_POINTER_INDEX_SHIFT),2,0);
            send(MotionEvent.ACTION_POINTER_UP | (1<<MotionEvent.ACTION_POINTER_INDEX_SHIFT),2,0);
            send(MotionEvent.ACTION_UP,1,0);
            send(MotionEvent.ACTION_UP,1,0);
            check("다중접촉");
            result.putString("observation",trace.toString().trim());
            finish(0,result);
        } catch (Throwable t) {
            result.putString("failure",trace+" "+t);
            finish(1,result);
        }
    }
}
