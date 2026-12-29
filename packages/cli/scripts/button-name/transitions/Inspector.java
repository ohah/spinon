package dev.spinon.record.inspect;

import android.app.Instrumentation;
import android.app.UiAutomation;
import android.os.Bundle;
import android.os.SystemClock;
import android.view.accessibility.AccessibilityEvent;
import android.view.accessibility.AccessibilityNodeInfo;
import java.util.ArrayList;
import java.util.Objects;
import org.json.JSONArray;
import org.json.JSONObject;

// 전용 AVD에서 버튼 이름 앱의 단계와 이름을 같은 순회에서 읽는다.
public final class Inspector extends Instrumentation {
    private static final String[] NAMES = {"Continue", null, null, "Fallback", "Space", "", "Named"};
    private String target;
    private final ArrayList<long[]> changes = new ArrayList<>();
    private final JSONArray stages = new JSONArray();
    private UiAutomation automation;
    private long origin;

    @Override public void onCreate(Bundle args) {
        super.onCreate(args);
        target = args.getString("target");
        start();
    }

    private static void require(boolean ok, String why) {
        if (!ok) throw new AssertionError(why);
    }

    private final class Sample {
        private int stage = -1;
        private boolean title;
        private AccessibilityNodeInfo button;
        private final long begin = SystemClock.uptimeMillis() - origin;
        private final long end;

        Sample() {
            visit(automation.getRootInActiveWindow());
            end = SystemClock.uptimeMillis() - origin;
        }

        private void visit(AccessibilityNodeInfo n) {
            if (n == null || !target.equals(n.getPackageName()) || !n.isVisibleToUser()) return;
            String label = label(n);
            if ("버튼 이름".equals(label)) title = true;
            for (int i = 0; i < NAMES.length; i++) {
                if (("단계 " + i + " 호출 " + (i == 0 ? 0 : 1)).equals(label)) {
                    require(stage < 0, "중복 단계");
                    stage = i;
                }
            }
            if ("android.widget.Button".contentEquals(n.getClassName())) {
                require(button == null && n.isEnabled() && n.isClickable(), "버튼 개수 또는 활성 상태");
                button = n;
            }
            for (int i = 0; i < n.getChildCount(); i++) visit(n.getChild(i));
        }

        private String label(AccessibilityNodeInfo node) {
            CharSequence desc = node.getContentDescription();
            if (desc == null) desc = node.getText();
            return desc == null ? "" : desc.toString();
        }

        String name() { return button == null ? null : label(button); }

        JSONArray values(int expected) {
            require(title && stage == expected, "조회 중 단계 변경");
            return new JSONArray().put(begin).put(end).put(stage)
                    .put(button == null ? JSONObject.NULL : name());
        }
    }

    private Sample first(int stage) {
        long until = SystemClock.uptimeMillis() + 7000;
        do {
            Sample s = new Sample();
            if (s.title && s.stage == stage) return s;
            SystemClock.sleep(20);
        } while (SystemClock.uptimeMillis() < until);
        throw new AssertionError("단계 미도착 " + stage);
    }

    private void inspect() {
        AccessibilityNodeInfo saved = null;
        for (int i = 0; i < NAMES.length; i++) {
            JSONArray row = new JSONArray();
            stages.put(row);
            row.put(first(i).values(i));
            row.put(new Sample().values(i));
            require(automation.clearCache(), "캐시 초기화");
            row.put(new Sample().values(i));
            SystemClock.sleep(250);
            Sample stable = new Sample();
            row.put(stable.values(i));
            require(Objects.equals(stable.name(), NAMES[i]), "안정화 후 이름");
            if (i == 0) {
                saved = stable.button;
                require(saved.performAction(AccessibilityNodeInfo.ACTION_CLICK), "실행");
                row.put(true);
            } else if (i <= 2) {
                boolean activated = saved.performAction(AccessibilityNodeInfo.ACTION_CLICK);
                row.put(activated);
                require(!activated, "숨기거나 제거한 버튼이 재실행됨");
            }
        }
    }

    @Override public void onStart() {
        Bundle result = new Bundle();
        origin = SystemClock.uptimeMillis();
        automation = getUiAutomation();
        automation.setOnAccessibilityEventListener(event -> {
            if (event.getEventType() != AccessibilityEvent.TYPE_WINDOW_CONTENT_CHANGED ||
                    !target.equals(event.getPackageName())) return;
            synchronized (changes) {
                if (changes.size() <= 128)
                    changes.add(new long[]{SystemClock.uptimeMillis() - origin, event.getContentChangeTypes()});
            }
        });
        try {
            inspect();
            JSONArray events = new JSONArray();
            synchronized (changes) {
                require(changes.size() <= 128, "이벤트 상한");
                for (long[] pair : changes) events.put(new JSONArray().put(pair[0]).put(pair[1]));
            }
            result.putString("observation", new JSONArray().put(stages).put(events).toString());
        } catch (RuntimeException | AssertionError error) {
            result.putString("failure", stages + " " + error.getMessage());
        } finally {
            automation.setOnAccessibilityEventListener(null);
        }
        finish(result.containsKey("failure") ? 1 : 0, result);
    }
}
