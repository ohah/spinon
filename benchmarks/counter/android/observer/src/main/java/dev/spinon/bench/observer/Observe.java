package dev.spinon.bench.observer;

import android.accessibilityservice.AccessibilityServiceInfo;
import android.app.Instrumentation;
import android.app.UiAutomation;
import android.graphics.Rect;
import android.os.Bundle;
import android.os.SystemClock;
import android.view.accessibility.AccessibilityManager;
import android.view.accessibility.AccessibilityNodeInfo;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

// 별도 AVD에서 시험 앱의 접근성 트리만 관찰한다. 설정 저장소에는 쓰지 않는다.
public final class Observe extends Instrumentation {
    private String target, action;
    private boolean launch;
    private AccessibilityNodeInfo button;
    private final JSONArray nodes = new JSONArray();

    @Override public void onCreate(Bundle args) {
        super.onCreate(args);
        target = args.getString("target", "");
        action = args.getString("action", "");
        launch = "yes".equals(args.getString("launch"));
        start();
    }

    private void read(AccessibilityNodeInfo node) throws JSONException {
        if (node == null || !target.contentEquals(node.getPackageName())) return;
        CharSequence label = node.getContentDescription();
        if (label == null) label = node.getText();
        if (label != null && label.length() > 0 && node.isVisibleToUser()) {
            Rect rect = new Rect();
            node.getBoundsInScreen(rect);
            boolean click = node.getActionList().contains(AccessibilityNodeInfo.AccessibilityAction.ACTION_CLICK);
            nodes.put(new JSONObject()
                .put("label", label.toString()).put("role", String.valueOf(node.getClassName()))
                .put("enabled", node.isEnabled()).put("click", click)
                .put("frame", new JSONObject().put("x", rect.left).put("y", rect.top)
                    .put("width", rect.width()).put("height", rect.height())));
            if (action.contentEquals(label) && click && node.isEnabled()
                    && "android.widget.Button".contentEquals(node.getClassName())) {
                if (button != null) throw new IllegalStateException("버튼 중복");
                button = node;
            }
        }
        for (int i = 0; i < node.getChildCount(); i++) read(node.getChild(i));
    }

    @Override public void onStart() {
        Bundle result = new Bundle();
        int status = 1;
        try {
            if (!android.os.Build.HARDWARE.startsWith("ranchu")
                    || !target.matches("dev\\.spinon\\.(bench\\.(fabric|views|lynx)|preview\\.p[0-9a-f]{16})")
                    || !action.matches("Add|Remove|")) throw new IllegalArgumentException("잘못된 대상");
            UiAutomation ui = getUiAutomation();
            AccessibilityServiceInfo info = ui.getServiceInfo();
            info.flags &= ~AccessibilityServiceInfo.FLAG_INCLUDE_NOT_IMPORTANT_VIEWS;
            info.flags |= AccessibilityServiceInfo.FLAG_REQUEST_TOUCH_EXPLORATION_MODE;
            ui.setServiceInfo(info);
            AccessibilityManager manager = getContext().getSystemService(AccessibilityManager.class);
            for (int n = 0; n < 40 && !manager.isTouchExplorationEnabled(); n++) SystemClock.sleep(50);
            if (launch) {
                if (!manager.isTouchExplorationEnabled()) throw new IllegalStateException("탐색 비활성");
                String activity = target.startsWith("dev.spinon.bench.")
                    ? ".MainActivity" : "dev.spinon.counter.SpinonActivity";
                String command = "am start -W -n " + target + "/" + activity;
                try (var response = new android.os.ParcelFileDescriptor.AutoCloseInputStream(
                        ui.executeShellCommand(command))) {
                    while (response.read() != -1) { }
                }
                for (int n = 0; n < 60; n++) {
                    ui.clearCache();
                    AccessibilityNodeInfo root = ui.getRootInActiveWindow();
                    if (root != null && target.contentEquals(root.getPackageName())
                            && !root.findAccessibilityNodeInfosByText("Add").isEmpty()) break;
                    SystemClock.sleep(150);
                }
            }
            SystemClock.sleep(400);
            ui.clearCache();
            read(ui.getRootInActiveWindow());
            boolean active = manager.isTouchExplorationEnabled();
            boolean applied = !action.isEmpty() && active && button != null
                    && button.performAction(AccessibilityNodeInfo.ACTION_CLICK);
            result.putString("screen", new JSONObject().put("exploration", active)
                .put("nodes", nodes).put("applied", applied).toString());
            status = 0;
        } catch (Exception error) {
            result.putString("failure", error.toString());
        } finally {
            finish(status, result);
        }
    }
}
