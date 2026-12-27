package dev.spinon.counter;

import android.app.Activity;
import android.content.res.Configuration;
import android.os.Bundle;
import android.os.Handler;
import android.os.HandlerThread;
import android.view.MotionEvent;
import android.view.Surface;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.view.ViewConfiguration;
import android.view.WindowInsets;
import android.widget.FrameLayout;
import java.util.concurrent.CountDownLatch;

public final class SpinonActivity extends Activity implements SurfaceHolder.Callback {
    static { System.loadLibrary("counter"); }
    private static native long create();
    private static native boolean attach(long ptr, Surface surface, int width, int height, float scale, boolean dark);
    private static native void detach(long ptr);
    private static native boolean tap(long ptr, float x, float y);
    private static native void destroy(long ptr);

    private final HandlerThread thread = new HandlerThread("SpinonRender");
    private Handler render;
    private SurfaceHolder holder;
    private long host;
    private long epoch;
    private boolean ready, tracking;
    private float x, y;

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        thread.start();
        render = new Handler(thread.getLooper());
        render.post(() -> host = create());
        FrameLayout frame = new FrameLayout(this);
        frame.setOnApplyWindowInsetsListener((v, insets) -> {
            var edges = insets.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
            v.setPadding(edges.left, edges.top, edges.right, edges.bottom);
            return insets;
        });
        SurfaceView surface = new SurfaceView(this);
        holder = surface.getHolder();
        holder.addCallback(this);
        int slop = ViewConfiguration.get(this).getScaledTouchSlop();
        surface.setOnTouchListener((view, e) -> {
            if (e.getActionMasked() == MotionEvent.ACTION_DOWN) {
                x = e.getX();
                y = e.getY();
                tracking = ready;
                return tracking;
            }
            if (e.getPointerCount() != 1 || e.getActionMasked() == MotionEvent.ACTION_CANCEL ||
                    Math.hypot(e.getX() - x, e.getY() - y) > slop) tracking = false;
            if (tracking && e.getActionMasked() == MotionEvent.ACTION_UP) {
                long token = invalidateFrame();
                float px = e.getX(), py = e.getY();
                render.post(() -> complete(token, tap(host, px, py)));
            }
            return true;
        });
        frame.addView(surface);
        setContentView(frame);
    }

    private long invalidateFrame() {
        ready = tracking = false;
        return ++epoch;
    }

    private void complete(long token, boolean ok) {
        runOnUiThread(() -> {
            if (epoch == token) ready = ok;
        });
    }

    @Override public void surfaceCreated(SurfaceHolder holder) {}

    @Override public void surfaceChanged(SurfaceHolder holder, int format, int width, int height) {
        long token = invalidateFrame();
        float scale = getResources().getDisplayMetrics().density;
        boolean dark = (getResources().getConfiguration().uiMode & Configuration.UI_MODE_NIGHT_MASK)
                == Configuration.UI_MODE_NIGHT_YES;
        Surface surface = holder.getSurface();
        render.post(() -> complete(token, attach(host, surface, width, height, scale, dark)));
    }

    @Override public void surfaceDestroyed(SurfaceHolder holder) {
        invalidateFrame();
        // 콜백 반환 뒤에는 렌더 큐가 이 표면을 사용하지 않도록 한다.
        CountDownLatch done = new CountDownLatch(1);
        render.post(() -> {
            try { detach(host); } finally { done.countDown(); }
        });
        boolean interrupted = false;
        for (;;) {
            try { done.await(); break; }
            catch (InterruptedException ignored) { interrupted = true; }
        }
        if (interrupted) Thread.currentThread().interrupt();
    }

    @Override protected void onPause() {
        tracking = false;
        super.onPause();
    }

    @Override protected void onDestroy() {
        invalidateFrame();
        // 창이 늦게 분리돼도 종료한 큐로 SurfaceHolder 콜백을 보내지 않는다.
        holder.removeCallback(this);
        if (holder.getSurface().isValid()) surfaceDestroyed(holder);
        render.post(() -> destroy(host));
        thread.quitSafely();
        super.onDestroy();
    }
}
