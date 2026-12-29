package dev.spinon.record.inspect;

import android.app.Instrumentation;
import android.graphics.Rect;
import android.os.Bundle;
import android.os.SystemClock;
import android.os.ParcelFileDescriptor;
import java.io.IOException;
import android.view.accessibility.AccessibilityNodeInfo;
import java.util.HashMap;

// 시험 앱이 처리하는 동안에도 UI 스레드에 다음 터치가 도착하도록 외부에서 보낸다.
public final class Inspector extends Instrumentation {
    private String target;
    private final HashMap<Character, Rect> boxes = new HashMap<>();
    private final StringBuilder trace = new StringBuilder();
    private String result;

    @Override public void onCreate(Bundle args) {
        super.onCreate(args);
        target = args.getString("target");
        start();
    }

    private void read(AccessibilityNodeInfo node) {
        if (node == null || !target.contentEquals(node.getPackageName()) || !node.isVisibleToUser()) return;
        String name = String.valueOf(node.getContentDescription());
        if (name.startsWith("결과 ")) result = name.substring(3);
        if ("android.widget.Button".equals(node.getClassName()) && node.isEnabled() && name.length()==1) {
            Rect rect = new Rect();
            node.getBoundsInScreen(rect);
            if (rect.isEmpty() || boxes.put(name.charAt(0),rect)!=null) throw new AssertionError(name);
        }
        for (int i=0;i<node.getChildCount();i++) read(node.getChild(i));
    }

    private void check(String expected) {
        // 첫 조회는 자동화 서비스가 막 연결돼 전경 창이 없을 수 있다.
        // 이후에는 정해진 시각에 한 번만 읽어 되돌아간 결과도 남긴다.
        boolean first = "시작".equals(expected);
        for (int i=0; i<(first?40:1); i++) {
            SystemClock.sleep(first?150:1200);
            getUiAutomation().clearCache();
            boxes.clear();
            result = null;
            read(getUiAutomation().getRootInActiveWindow());
            if (result!=null || !boxes.isEmpty()) break;
        }
        trace.append(" [").append(result).append("]");
        if (!expected.equals(result) || boxes.size()!=7) throw new AssertionError(expected);
    }

    private void event(String kind, Rect rect, int offset) throws IOException {
        String command = "input " + kind + " " + rect.centerX() + " " + (rect.centerY()+offset);
        try (var stream = new ParcelFileDescriptor.AutoCloseInputStream(getUiAutomation().executeShellCommand(command))) {
            if (stream.read()!=-1) throw new AssertionError(kind);
        }
    }

    private void send(String buttons, int cancel) throws IOException {
        trace.append(' ').append(buttons);
        long begin=SystemClock.uptimeMillis();
        for (char label : buttons.toCharArray()) event("tap",boxes.get(label),0);
        if (cancel!=0) {
            Rect rect=boxes.get('D');
            event("motionevent DOWN",rect,0);
            if (cancel==2) event("motionevent MOVE",rect,rect.height());
            event(cancel==1?"motionevent CANCEL":"motionevent UP",rect,cancel==1?0:rect.height());
        }
        long elapsed=SystemClock.uptimeMillis()-begin;
        trace.append('@').append(elapsed);
        if (elapsed>=240) throw new AssertionError("입력 시간");
    }

    @Override public void onStart() {
        Bundle output=new Bundle();
        try {
            check("시작");
            send("ABCDE",0);
            check("ABCD");
            send("AB",1);
            check("ABCDA");
            send("AB",2);
            check("ABCDAA");
            send("LB",0);
            check("ABCDAAL");
            send("RB",0);
            check("ABCDAALR");
            send("B",0);
            check("ABCDAALRB");
            // B, C, D의 기한이 모두 지나고 L의 핸들러가 끝나기 전에 E를 보낸다.
            long first = SystemClock.uptimeMillis();
            send("LBCD",0);
            long last = SystemClock.uptimeMillis();
            SystemClock.sleep(530);
            long next = SystemClock.uptimeMillis();
            send("E",0);
            long elapsed = SystemClock.uptimeMillis() - first;
            trace.append(" wait=").append(next-last).append(" total=").append(elapsed);
            if (next-last<=500 || elapsed>=800) throw new AssertionError("기한 비교 조건");
            check("ABCDAALRBLE");
            output.putString("observation",trace.toString().trim());
            finish(0,output);
        } catch(Throwable failure) {
            output.putString("failure",trace+" "+failure);
            finish(1,output);
        }
    }
}
