package dev.spinon.counter;

import android.content.Context;
import android.os.Process;
import android.view.MotionEvent;
import android.view.SurfaceView;

import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

import java.io.File;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.StandardCopyOption;

// 시험용 표면이다. 리스너는 원본 Activity가 등록한다.
public final class CancelTestSurface extends SurfaceView {
    private final JSONArray events = new JSONArray();
    private boolean repeated;

    public CancelTestSurface(Context context) {
        super(context);
        record("start");
    }

    private void record(String name) {
        if (events.length() > 32) return;
        events.put(events.length() == 32 ? "overflow" : name);
        File root = getContext().getFilesDir();
        File file = new File(root, "spinon-cancel.json");
        File tmp = new File(root, "spinon-cancel.tmp");
        try {
            JSONObject data = new JSONObject()
                    .put("pid", Integer.toString(Process.myPid()))
                    .put("events", events);
            Files.write(tmp.toPath(), data.toString().getBytes(StandardCharsets.UTF_8));
            Files.move(tmp.toPath(), file.toPath(), StandardCopyOption.ATOMIC_MOVE);
        } catch (IOException | JSONException error) {
            throw new IllegalStateException(error);
        }
    }

    // 취소나 종료에 쓰인 시각, 좌표와 포인터를 유지한다. OS 입력과 시험 입력은 분리한다.
    private void finishAgain(MotionEvent source, String label) {
        MotionEvent e = MotionEvent.obtain(source);
        try {
            e.setAction(MotionEvent.ACTION_UP);
            record(super.dispatchTouchEvent(e) ? label : "rejected");
        } finally {
            e.recycle();
        }
    }

    @Override public boolean dispatchTouchEvent(MotionEvent event) {
        boolean handled = super.dispatchTouchEvent(event);
        if (!handled) {
            record("rejected");
        } else switch (event.getActionMasked()) {
            case MotionEvent.ACTION_DOWN:
                record("down");
                break;
            case MotionEvent.ACTION_CANCEL:
                record("cancel");
                finishAgain(event, "late");
                finishAgain(event, "late");
                break;
            case MotionEvent.ACTION_UP:
                record("up");
                if (!repeated) {
                    repeated = true;
                    finishAgain(event, "duplicate");
                }
                break;
            default:
                record("unexpected");
        }
        return handled;
    }
}
