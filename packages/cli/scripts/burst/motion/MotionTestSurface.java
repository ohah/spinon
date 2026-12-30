package dev.spinon.counter;

import android.content.Context;
import android.os.Process;
import android.view.MotionEvent;
import android.view.SurfaceView;
import android.view.ViewConfiguration;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;
import java.io.File;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.StandardCopyOption;
import java.util.function.Supplier;

// 전용 AVD 시험 앱만 이 표면을 쓴다. 등록된 Activity의 터치 리스너에 그대로 전달한다.
public final class MotionTestSurface extends SurfaceView {
    private final String[] cases;
    private final Supplier<long[]> state;
    private final int limit;
    private JSONArray events;
    private int index;
    private float x, y;

    public MotionTestSurface(Context context, boolean queue, Supplier<long[]> state) {
        super(context);
        cases = queue
                ? new String[]{"cancel", "multi", "queue-pan", "queue-cancel", "queue-multi", "fresh"}
                : new String[]{"inside", "edge", "across", "vertical", "diagonal", "middle", "later"};
        this.state = state;
        limit = ViewConfiguration.get(context).getScaledTouchSlop();
    }

    private boolean dispatch(MotionEvent e, boolean os) throws JSONException {
        JSONArray samples = new JSONArray();
        for (int n = 0; n < e.getHistorySize(); n++) {
            samples.put(new JSONArray().put(e.getHistoricalX(n) - x).put(e.getHistoricalY(n) - y));
        }
        samples.put(new JSONArray().put(e.getX() - x).put(e.getY() - y));
        JSONObject row = new JSONObject()
                .put("from", os ? "os" : "fixture")
                .put("action", e.getActionMasked())
                .put("index", e.getActionIndex())
                .put("pointers", e.getPointerCount())
                .put("cancelled", (e.getFlags() & MotionEvent.FLAG_CANCELED) != 0)
                .put("samples", samples)
                .put("before", new JSONArray(state.get()));
        boolean accepted = super.dispatchTouchEvent(e);
        events.put(row.put("handled", accepted).put("after", new JSONArray(state.get())));
        return accepted;
    }

    private void send(MotionEvent e) throws JSONException {
        try {
            dispatch(e, false);
        } finally {
            e.recycle();
        }
    }

    private void simple(MotionEvent source, int action) throws JSONException {
        MotionEvent e = MotionEvent.obtainNoHistory(source);
        e.setAction(action);
        send(e);
    }

    private void move(MotionEvent source, float dx, float dy, boolean middle) throws JSONException {
        MotionEvent e = MotionEvent.obtainNoHistory(source);
        e.setAction(MotionEvent.ACTION_MOVE);
        long time = source.getEventTime();
        if (middle) e.addBatch(time, x + 1, y, 1, 1, 0);
        e.addBatch(time, x + dx, y + dy, 1, 1, 0);
        if (middle) e.addBatch(time, x, y + 1, 1, 1, 0);
        e.addBatch(time, x, y, 1, 1, 0);
        send(e);
    }

    private void secondPointer(MotionEvent source, int action) throws JSONException {
        MotionEvent.PointerProperties[] ids = new MotionEvent.PointerProperties[2];
        MotionEvent.PointerCoords[] points = new MotionEvent.PointerCoords[2];
        for (int i = 0; i < 2; i++) {
            ids[i] = new MotionEvent.PointerProperties();
            source.getPointerProperties(0, ids[i]);
            if (i == 1) ids[i].id ^= 1;
            points[i] = new MotionEvent.PointerCoords();
            source.getPointerCoords(0, points[i]);
            points[i].x += i * limit;
        }
        send(MotionEvent.obtain(source.getDownTime(), source.getEventTime(),
                action | (1 << MotionEvent.ACTION_POINTER_INDEX_SHIFT), 2, ids, points,
                0, 0, 1, 1, source.getDeviceId(), 0, source.getSource(),
                action == MotionEvent.ACTION_POINTER_UP ? MotionEvent.FLAG_CANCELED : 0));
    }

    private void inject(MotionEvent e, String name) throws JSONException {
        switch (name) {
            case "inside" -> move(e, limit - 1, 0, false);
            case "edge" -> move(e, -limit, 0, false);
            case "across", "queue-pan" -> move(e, limit + 1, 0, false);
            case "vertical" -> move(e, 0, -limit - 1, false);
            case "diagonal" -> move(e, limit * .75f, limit * .75f, false);
            case "middle" -> move(e, -limit - 1, 0, true);
            case "later" -> {
                move(e, limit + 1, 0, false);
                move(e, 1, 0, false);
            }
            case "cancel", "queue-cancel" -> simple(e, MotionEvent.ACTION_CANCEL);
            case "multi", "queue-multi" -> {
                secondPointer(e, MotionEvent.ACTION_POINTER_DOWN);
                secondPointer(e, MotionEvent.ACTION_POINTER_UP);
            }
            case "fresh" -> {}
            default -> throw new IllegalStateException(name);
        }
    }

    @Override public boolean dispatchTouchEvent(MotionEvent e) {
        try {
            if (e.getActionMasked() == MotionEvent.ACTION_DOWN) {
                x = e.getX();
                y = e.getY();
                events = new JSONArray();
            }
            if (e.getActionMasked() != MotionEvent.ACTION_UP) return dispatch(e, true);
            String name = cases[index++];
            boolean queued = name.startsWith("queue-");
            if (!queued) inject(e, name);
            boolean handled = dispatch(e, true);
            if (queued) {
                // UI 큐에 제어권을 넘기기 전에 첫 탭 처리 중 두 번째 탭을 보류시키고 세 번째를 취소한다.
                simple(e, MotionEvent.ACTION_DOWN);
                simple(e, MotionEvent.ACTION_UP);
                simple(e, MotionEvent.ACTION_DOWN);
                inject(e, name);
                simple(e, MotionEvent.ACTION_UP);
            }
            if (name.equals("cancel") || name.equals("later") || name.equals("fresh")) {
                simple(e, MotionEvent.ACTION_UP);
            }
            JSONObject result = new JSONObject().put("pid", Integer.toString(Process.myPid()))
                    .put("step", index).put("name", name).put("limit", limit).put("events", events);
            File tmp = new File(getContext().getFilesDir(), "motion.tmp");
            File file = new File(getContext().getFilesDir(), "spinon-motion.json");
            Files.write(tmp.toPath(), result.toString().getBytes(StandardCharsets.UTF_8));
            Files.move(tmp.toPath(), file.toPath(), StandardCopyOption.ATOMIC_MOVE);
            return handled;
        } catch (IOException | JSONException error) {
            throw new IllegalStateException(error);
        }
    }
}
