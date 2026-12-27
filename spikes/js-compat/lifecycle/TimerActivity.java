package dev.spinon.j02;

import android.app.Activity;
import android.os.Bundle;
import android.util.Log;
import android.widget.TextView;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

public final class TimerActivity extends Activity {
    static { System.loadLibrary("lifecycle"); }
    private static native String step(boolean active);
    private static final ExecutorService worker = Executors.newSingleThreadExecutor();

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        TextView title = new TextView(this);
        title.setText("스피논 타이머 전환 시험");
        setContentView(title);
    }

    @Override protected void onResume() {
        super.onResume();
        worker.execute(() -> Log.i("SpinonTimer", "onResume " + step(true)));
    }

    @Override protected void onPause() {
        worker.execute(() -> Log.i("SpinonTimer", "onPause " + step(false)));
        super.onPause();
    }
}
