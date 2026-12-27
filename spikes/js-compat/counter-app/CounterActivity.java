package dev.spinon.counter;

import android.app.Activity;
import android.opengl.GLSurfaceView;
import android.os.Bundle;
import android.os.Handler;
import android.os.HandlerThread;
import android.view.MotionEvent;
import android.view.View;
import android.widget.Button;
import android.widget.FrameLayout;
import javax.microedition.khronos.egl.EGLConfig;
import javax.microedition.khronos.opengles.GL10;
import static android.opengl.GLES30.*;

public final class CounterActivity extends Activity implements GLSurfaceView.Renderer {
    static { System.loadLibrary("counter"); }
    private static native long create(String dir);
    private static native void destroy(long host);
    private static native int[] surface(long host, int width, int height);
    private static native void press(long host, int frame);
    private static native int[] tap(long host, int frame, float x, float y);
    private static native int[] check(long host);
    private static native int[] activate(long host, int frame);
    private static native void pauseSession(long host);

    private final HandlerThread thread = new HandlerThread("spinon-counter");
    private Handler worker;
    private long host;
    private GLSurfaceView view;
    private FrameLayout content;
    private View button;
    private boolean active;
    private int width, height, down;
    private volatile int epoch;
    private volatile int[] scene;
    private volatile int drawn;

    @Override public void onCreate(Bundle saved) {
        super.onCreate(saved);
        thread.start();
        worker = new Handler(thread.getLooper());
        worker.post(() -> host = create(getFilesDir().getAbsolutePath()));
        view = new GLSurfaceView(this);
        view.setEGLContextClientVersion(3);
        view.setEGLConfigChooser(8, 8, 8, 8, 0, 0);
        view.setRenderer(this);
        view.setRenderMode(GLSurfaceView.RENDERMODE_WHEN_DIRTY);
        view.setOnTouchListener((v, event) -> {
            if (!active) return false;
            switch (event.getActionMasked()) {
                case MotionEvent.ACTION_DOWN -> {
                    int id = down = drawn;
                    if (id != 0) worker.post(() -> press(host, id));
                }
                case MotionEvent.ACTION_POINTER_DOWN, MotionEvent.ACTION_CANCEL -> down = 0;
                case MotionEvent.ACTION_UP -> {
                    int id = down, token = epoch;
                    down = 0;
                    float x = event.getX(), y = event.getY();
                    if (id != 0 && id == drawn)
                        worker.post(() -> publish(token, tap(host, id, x, y)));
                }
            }
            return true;
        });
        content = new FrameLayout(this);
        content.addView(view);
        setContentView(content);
    }

    private void hideButton() {
        if (button != null) content.removeView(button);
        button = null;
    }

    // 픽셀은 GLES가 그린다. 투명한 의미 요소는 접근성 동작만 받으며 손가락은 아래로 보낸다.
    private void expose(int token, int[] data) {
        int id = data[0];
        if (!active || epoch != token || drawn != id) return;
        hideButton();
        button = new View(this) {
            @Override public CharSequence getAccessibilityClassName() { return Button.class.getName(); }
            @Override public boolean onTouchEvent(MotionEvent event) { return false; }
        };
        button.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_YES);
        button.setContentDescription(Integer.toString(data[5]));
        button.setOnClickListener(source -> {
            if (button != source || !active || epoch != token || drawn != id) return;
            worker.post(() -> publish(token, activate(host, id)));
        });
        FrameLayout.LayoutParams size = new FrameLayout.LayoutParams(data[3], data[4]);
        size.leftMargin = data[1];
        size.topMargin = data[2];
        content.addView(button, size);
    }

    private void publish(int token, int[] next) {
        if (next == null) return;
        view.post(() -> {
            if (!active || token != epoch) return;
            hideButton();
            scene = next;
            view.requestRender();
        });
    }

    private void resize(int w, int h) {
        if (!active || w == 0 || h == 0 || (width == w && height == h)) return;
        width = w;
        height = h;
        down = drawn = 0;
        hideButton();
        scene = null;
        int token = ++epoch;
        worker.post(() -> publish(token, surface(host, w, h)));
    }

    private final Runnable poll = new Runnable() {
        @Override public void run() {
            int token = epoch;
            worker.post(() -> {
                int[] data = check(host);
                if (data != null) view.post(() -> expose(token, data));
            });
            view.postDelayed(this, 100);
        }
    };

    @Override protected void onResume() {
        super.onResume();
        active = true;
        view.onResume();
        resize(view.getWidth(), view.getHeight());
        view.post(poll);
    }

    @Override protected void onPause() {
        active = false;
        ++epoch;
        view.removeCallbacks(poll);
        view.onPause();
        down = drawn = width = height = 0;
        hideButton();
        scene = null;
        worker.post(() -> pauseSession(host));
        super.onPause();
    }

    @Override protected void onDestroy() {
        worker.post(() -> destroy(host));
        thread.quitSafely();
        super.onDestroy();
    }

    @Override public void onSurfaceCreated(GL10 gl, EGLConfig config) {}

    @Override public void onSurfaceChanged(GL10 gl, int w, int h) {
        glViewport(0, 0, w, h);
        view.post(() -> resize(w, h));
    }

    @Override public void onDrawFrame(GL10 gl) {
        int[] data = scene;
        if (data == null) return;
        glEnable(GL_SCISSOR_TEST);
        for (int i = 3; i < data.length; i += 5) {
            glScissor(data[i], data[2] - data[i+1] - data[i+3], data[i+2], data[i+3]);
            int color = data[i+4];
            glClearColor((color >> 16) / 255f, ((color >> 8) & 255) / 255f, (color & 255) / 255f, 1);
            glClear(GL_COLOR_BUFFER_BIT);
        }
        glDisable(GL_SCISSOR_TEST);
        if (data == scene) drawn = data[0];
    }
}
