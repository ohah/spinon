package dev.spinon.counter;

import android.app.Activity;
import android.content.res.Configuration;
import android.os.Bundle;
import android.os.Handler;
import android.os.HandlerThread;
import android.view.MotionEvent;
import android.view.View;
import android.view.inputmethod.InputMethodManager;
import android.widget.EditText;
import android.text.Editable;
import android.text.TextWatcher;
import android.text.InputType;
import android.text.TextUtils;
import android.view.inputmethod.BaseInputConnection;
import java.util.HashMap;
import java.util.HashSet;
import org.json.JSONArray;
import org.json.JSONObject;
import org.json.JSONException;
import android.view.Surface;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.view.ViewConfiguration;
import android.view.WindowInsets;
import android.widget.FrameLayout;
import java.util.concurrent.CountDownLatch;

public final class SpinonActivity extends Activity implements SurfaceHolder.Callback {
    static { System.loadLibrary("counter"); }
    private static native long create(String directory);
    private static native boolean attach(long ptr, Surface surface, int width, int height, float scale, boolean dark);
    private static native void detach(long ptr);
    private static native boolean tap(long ptr, float x, float y);
    private static native void destroy(long ptr);
    private static native byte[] controls(long ptr);
    private static native boolean edit(long ptr, long node, String text);
    private static native boolean drag(long ptr, float x, float y, int dx, int dy, boolean start);

    private final HandlerThread thread = new HandlerThread("SpinonRender");
    private Handler render;
    private SurfaceHolder holder;
    private long host;
    private long epoch;
    private boolean ready, tracking, dragging, syncing;
    private FrameLayout frame;
    private final HashMap<Long,View> elements = new HashMap<>();
    private float x, y;

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        thread.start();
        render = new Handler(thread.getLooper());
        render.post(() -> host = create(getFilesDir().getAbsolutePath()));
        frame = new FrameLayout(this);
        frame.setFocusableInTouchMode(true);
        frame.setOnApplyWindowInsetsListener((v, insets) -> {
            var edges = insets.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
            v.setPadding(edges.left, edges.top, edges.right, edges.bottom);
            return insets;
        });
        SurfaceView surface = new SurfaceView(this);
        holder = surface.getHolder();
        holder.addCallback(this);
        int slop = ViewConfiguration.get(this).getScaledTouchSlop();
        surface.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
        surface.setOnTouchListener((view, e) -> {
            if (e.getActionMasked() == MotionEvent.ACTION_DOWN) {
                x = e.getX();
                y = e.getY();
                tracking = ready;
                dragging = false;
                return tracking;
            }
            if (e.getPointerCount() != 1 || e.getActionMasked() == MotionEvent.ACTION_CANCEL) tracking = false;
            if (!tracking) return true;
            float px = e.getX(), py = e.getY();
            if (dragging || Math.hypot(px - x, py - y) > slop) {
                int dx = Math.round(x - px), dy = Math.round(y - py);
                if (dx != 0 || dy != 0) {
                    boolean start = !dragging;
                    float fromX = x, fromY = y;
                    dragging = true;
                    x -= dx;
                    y -= dy;
                    long token = ++epoch;
                    ready = false;
                    render.post(() -> complete(token, drag(host, fromX, fromY, dx, dy, start)));
                }
            } else if (e.getActionMasked() == MotionEvent.ACTION_UP) {
                press(px, py);
            }
            if (e.getActionMasked() == MotionEvent.ACTION_UP) tracking = false;
            return true;
        });
        frame.addView(surface);
        setContentView(frame);
    }

    private long invalidateFrame() {
        ready = tracking = false;
        return ++epoch;
    }

    private void press(float px, float py) {
        if (!ready) return;
        if (getCurrentFocus() instanceof EditText) {
            frame.requestFocus();
            getSystemService(InputMethodManager.class).hideSoftInputFromWindow(frame.getWindowToken(), 0);
        }
        long token = invalidateFrame();
        render.post(() -> complete(token, tap(host, px, py)));
    }

    private void complete(long token, boolean ok) {
        byte[] data = ok ? controls(host) : null;
        runOnUiThread(() -> {
            if (epoch != token) return;
            ready = data != null;
            if (ready) {
                syncing = true;
                try { sync(new JSONArray(new String(data, java.nio.charset.StandardCharsets.UTF_8))); }
                catch (JSONException error) { ready = false; }
                finally { syncing = false; }
            }
            if (!ready) {
                for (View view : elements.values()) frame.removeView(view);
                elements.clear();
            }
        });
    }

    private EditText field(long node) {
        EditText view = new EditText(this);
        view.setSingleLine(true);
        view.setInputType(InputType.TYPE_CLASS_TEXT);
        view.setBackground(null);
        view.setTextColor(0xff172942);
        view.setHintTextColor(0xff657286);
        int inset = Math.round(10 * getResources().getDisplayMetrics().density);
        view.setPadding(inset, 0, inset, 0);
        view.addTextChangedListener(new TextWatcher() {
            public void beforeTextChanged(CharSequence s, int start, int count, int after) {}
            public void onTextChanged(CharSequence s, int start, int before, int count) {}
            public void afterTextChanged(Editable s) {
                if (syncing || elements.get(node) != view || !view.isEnabled() || !holder.getSurface().isValid()) return;
                long token = invalidateFrame();
                String text = s.toString();
                render.post(() -> complete(token, edit(host, node, text)));
            }
        });
        return view;
    }

    // 접근성 탐색은 네이티브 컨트롤을 사용하고 일반 터치는 SurfaceView에서 판정한다.
    private View semantic(String kind) {
        boolean button = kind.equals("button") || kind.equals("a");
        View view = new View(this) {
            @Override public boolean onTouchEvent(MotionEvent event) { return false; }
            @Override public CharSequence getAccessibilityClassName() {
                return button ? "android.widget.Button" :
                        kind.equals("img") ? "android.widget.ImageView" : "android.widget.TextView";
            }
        };
        view.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_YES);
        if (button) view.setOnClickListener(v -> {
            if (v.isEnabled() && v.getParent() == frame) {
                press(v.getX() - frame.getPaddingLeft() + v.getWidth()/2f,
                      v.getY() - frame.getPaddingTop() + v.getHeight()/2f);
            }
        });
        return view;
    }

    private void sync(JSONArray controls) throws JSONException {
        HashSet<Long> live = new HashSet<>();
        for (int i=0; i<controls.length(); i++) {
            JSONObject c = controls.getJSONObject(i);
            long node = c.getLong("id");
            String kind = c.getString("kind");
            live.add(node);
            View view = elements.get(node);
            if (view == null) {
                view = kind.equals("input") ? field(node) : semantic(kind);
                elements.put(node,view);
                frame.addView(view);
            }
            view.setEnabled(!c.getBoolean("disabled"));
            view.setContentDescription(c.getString("label"));
            if (view instanceof EditText editor) {
                editor.setHint(c.getString("placeholder"));
                String value = c.getString("value");
                if (!TextUtils.equals(value,editor.getText()) &&
                        BaseInputConnection.getComposingSpanStart(editor.getText()) < 0) {
                    int cursor = editor.getSelectionEnd();
                    editor.setText(value);
                    editor.setSelection(cursor < 0 ? value.length() : Math.min(cursor,value.length()));
                }
            }
            FrameLayout.LayoutParams bounds = new FrameLayout.LayoutParams(
                    (int)Math.round(c.getDouble("width")), (int)Math.round(c.getDouble("height")));
            bounds.leftMargin = (int)Math.round(c.getDouble("x"));
            bounds.topMargin = (int)Math.round(c.getDouble("y"));
            view.setLayoutParams(bounds);
        }
        elements.entrySet().removeIf(entry -> {
            if (live.contains(entry.getKey())) return false;
            frame.removeView(entry.getValue());
            return true;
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
