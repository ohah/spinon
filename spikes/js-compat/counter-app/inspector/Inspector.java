package dev.spinon.counter.inspect;

import android.app.Instrumentation;
import android.graphics.Rect;
import android.os.Bundle;
import android.os.SystemClock;
import android.view.accessibility.AccessibilityNodeInfo;
import java.util.ArrayList;

// 시험 앱과 프로세스를 공유하지 않고 OS의 활성 창에서 읽는다.
public final class Inspector extends Instrumentation {
    private String activate;
    private final ArrayList<AccessibilityNodeInfo> buttons = new ArrayList<>();

    @Override public void onCreate(Bundle arguments) {
        super.onCreate(arguments);
        activate = arguments.getString("activate");
        start();
    }

    private void collect(AccessibilityNodeInfo node) {
        if (node == null || !node.isVisibleToUser()) return;
        if ("android.widget.Button".contentEquals(node.getClassName())) buttons.add(node);
        for (int i = 0; i < node.getChildCount(); ++i) collect(node.getChild(i));
    }

    @Override public void onStart() {
        Bundle result = new Bundle();
        // 검사 프로세스가 연결되는 동안 활성 창 조회가 잠시 비어 있을 수 있다.
        AccessibilityNodeInfo root = null;
        int attempts = 0;
        while (attempts++ < 30) {
            root = getUiAutomation().getRootInActiveWindow();
            if (root != null && "dev.spinon.counter".equals(root.getPackageName())) break;
            SystemClock.sleep(80);
        }
        result.putInt("attempts", attempts);
        if (root == null || !"dev.spinon.counter".equals(root.getPackageName())) {
            result.putString("window", root == null ? "null" : root.getPackageName().toString());
            finish(1, result);
            return;
        }
        collect(root);
        String report = "buttons " + buttons.size();
        if (buttons.size() == 1) {
            AccessibilityNodeInfo b = buttons.get(0);
            Rect rect = new Rect();
            b.getBoundsInScreen(rect);
            report += " " + b.getContentDescription() + " " + rect.left + " " + rect.top
                    + " " + rect.width() + " " + rect.height() + " " + b.isEnabled() + " " + b.isClickable();
            if (activate != null && activate.equals(b.getContentDescription()) && b.isClickable() && b.isEnabled())
                report += " action=" + b.performAction(AccessibilityNodeInfo.ACTION_CLICK);
        }
        result.putString("tree", report);
        finish(0, result);
    }
}
