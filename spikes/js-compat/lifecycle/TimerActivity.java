package dev.spinon.j02;

import android.app.Activity;
import android.os.Bundle;
import android.util.Log;
import android.view.Choreographer;
import android.widget.TextView;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

public final class TimerActivity extends Activity {
    static { System.loadLibrary("lifecycle"); }
    private static native String step(boolean active);
    private static native int frame(long epoch, long id, long ageUs);
    private static native boolean verify(int index);
    private long epoch;
    private boolean active;
    private static final ExecutorService worker = Executors.newSingleThreadExecutor();

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        TextView title = new TextView(this);
        title.setText("스피논 타이머 전환 시험");
        setContentView(title);
    }

    @Override protected void onResume() {
        super.onResume();
        active = true;
        long current = ++epoch;
        worker.execute(() -> {
            String result = step(true);
            Log.i("SpinonTimer", "onResume " + result);
            if (result.startsWith("resumed-")) runOnUiThread(() -> schedule(current, 1));
        });
    }

    private void schedule(long current, int index) {
        if (!active || current != epoch) return;
        Choreographer.getInstance().postFrameCallback(time -> {
            if (!active || current != epoch) return;
            long age = Math.max(0L, System.nanoTime() - time) / 1000L;
            int status = frame(current, time, age);
            if (status == 1 || status == -5) {
                schedule(current, index);
                return;
            }
            worker.execute(() -> {
                boolean ok = status == 0 && verify(index);
                Log.i("SpinonTimer", "frame " + current + " " + index + " " + time + " " + age +
                        (ok ? " ok" : " failed"));
                if (ok && index == 1) runOnUiThread(() -> schedule(current, 2));
            });
        });
    }

    @Override protected void onPause() {
        active = false;
        worker.execute(() -> Log.i("SpinonTimer", "onPause " + step(false)));
        super.onPause();
    }
}
