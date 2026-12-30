package dev.spinon.counter;

import android.app.Activity;
import android.content.Intent;
import android.content.res.Configuration;
import android.os.Bundle;
import android.os.Handler;
import android.os.HandlerThread;
import android.view.MotionEvent;
import android.view.Choreographer;
import android.view.VelocityTracker;
import android.os.SystemClock;
import android.view.View;
import android.view.accessibility.AccessibilityNodeInfo;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import android.view.inputmethod.InputConnectionWrapper;
import android.view.inputmethod.InputMethodManager;
import android.widget.EditText;
import android.widget.TextView;
import android.view.Gravity;
import android.graphics.Canvas;
import android.text.SpannableString;
import android.text.Spanned;
import android.text.Spannable;
import android.text.SpanWatcher;
import android.text.style.ClickableSpan;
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
import java.util.concurrent.atomic.AtomicBoolean;

public final class SpinonActivity extends Activity implements SurfaceHolder.Callback {
    static { System.loadLibrary("counter"); }
    private native long create(String directory);
    private static native boolean platformEvents();
    private static native int platformState(long ptr, boolean active, int top, int right, int bottom,
            int left, int keyboard, float scale);
    private static native int incoming(long ptr, String url, boolean launch);
    private static native void pauseTimers(long ptr, boolean paused);
    private static native int refreshDocument(long ptr);
    private static native void frameEpoch(long ptr, long epoch);
    private static native void framePulse(long ptr, long epoch, long stamp, long ageUs);
    private static native boolean attach(long ptr, Surface surface, int width, int height, float scale, boolean dark);
    private static native void detach(long ptr);
    private static native int actionAt(long ptr, float x, float y);
    private static native boolean replyFile(long ptr, int code, String name, String data);
    private static native boolean replyAction(long ptr, int kind, int status);
    private static native String external(long ptr, float x, float y);
    private static native boolean tap(long ptr, float x, float y, long from, long to, boolean touch);
    private static native void destroy(long ptr);
    private static native byte[] controls(long ptr, long revision);
    private static native boolean sameButton(long ptr, long from, long to, float x, float y);
    private static native boolean edit(long ptr, long node, String text, int anchor, int caret, boolean composing);
    private static native void observeSelection(long ptr, long sequence, long node, String text, int anchor, int caret, boolean focused);
    private static native boolean systemBack(long ptr, long sequence, long node);
    private static native boolean drag(long ptr, float x, float y, int dx, int dy, boolean start);

    private static native boolean preview();
    private static native boolean picking();
    private static native byte[] readIssue();
    private TextView notice;
    private static native int updateStyle(long ptr);
    private static native int coast(long ptr, double velocity, double from, double to);
    private VelocityTracker velocity;
    private boolean coasting, interrupted;
    private long coastStart;
    private double lastTime, speed;
    private final Runnable nextFrame = this::step;

    private final HandlerThread thread = new HandlerThread("SpinonRender");
    private Handler render;
    private SurfaceHolder holder;
    private long host;
    private long epoch;
    // 렌더 큐에서만 갱신한다. 입력은 메인 큐에서 실제로 인수한 결과의 순번을 사용한다.
    private long controlRevision;
    private boolean lastDrawSucceeded;
    private long shownRevision, downRevision, pressing;
    // 메인 큐에서만 접근한다. 실행 중인 한 건과 별도로 짧은 연타 세 건을 보관한다.
    private final SpinonPendingTaps waitingTaps = new SpinonPendingTaps();
    private boolean ready, tracking, passedSlop, dragging, syncing;
    private FrameLayout frame;
    private final HashMap<Long,View> elements = new HashMap<>();
    private float x, y;

    private int keyboardHeight;

    // 개발 앱에서 명시적으로 요청한 경우에만 UI 스레드에서 숫자만 읽는다.
    @Override public void dump(String prefix, java.io.FileDescriptor fd,
                               java.io.PrintWriter writer, String[] args) {
        if (args != null && args.length == 1 && "spinon-taps".equals(args[0]) && preview()) {
            writer.println(prefix + "spinon-taps " + android.os.Process.myPid() + " " +
                    waitingTaps.counters());
            return;
        }
        super.dump(prefix, fd, writer, args);
    }

    private void sendPlatform() {
        if (!platformEvents() || isDestroyed()) return;
        boolean active = resumed;
        float scale = getResources().getDisplayMetrics().density;
        int top = frame.getPaddingTop(), right = frame.getPaddingRight();
        int bottom = frame.getPaddingBottom(), left = frame.getPaddingLeft(), keyboard = keyboardHeight;
        long token = epoch;
        render.post(() -> {
            int result = platformState(host, active, top, right, bottom, left, keyboard, scale);
            if (result != 0) complete(token, result > 0, false);
        });
    }

    // 한 번에 도착한 이동이 시작점으로 돌아와도 중간에 경계를 넘었다면 탭을 취소한다.
    private boolean movedPastSlop(MotionEvent event, int slop) {
        if (Math.hypot(event.getX() - x, event.getY() - y) > slop) return true;
        if (event.getActionMasked() != MotionEvent.ACTION_MOVE) return false;
        for (int i = 0; i < event.getHistorySize(); i++) {
            if (Math.hypot(event.getHistoricalX(i) - x, event.getHistoricalY(i) - y) > slop) return true;
        }
        return false;
    }

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        thread.start();
        render = new Handler(thread.getLooper());
        render.post(() -> host = create(getFilesDir().getAbsolutePath()));
        incomingIntent(getIntent(), true);
        frame = new FrameLayout(this);
        frame.setFocusableInTouchMode(true);
        frame.setOnApplyWindowInsetsListener((v, insets) -> {
            var edges = insets.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
            v.setPadding(edges.left, edges.top, edges.right, edges.bottom);
            if (platformEvents()) {
                keyboardHeight = insets.isVisible(WindowInsets.Type.ime())
                        ? insets.getInsets(WindowInsets.Type.ime()).bottom : 0;
                sendPlatform();
            }
            return insets;
        });
        SurfaceView surface = new SurfaceView(this);
        holder = surface.getHolder();
        holder.addCallback(this);
        ViewConfiguration config = ViewConfiguration.get(this);
        int slop = config.getScaledTouchSlop();
        surface.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
        surface.setOnTouchListener((view, e) -> {
            if (e.getActionMasked() == MotionEvent.ACTION_DOWN) {
                x = e.getX();
                y = e.getY();
                interrupted = coasting;
                stopCoast();
                tracking = e.getPointerCount() == 1 &&
                        (ready || interrupted || (pressing != 0 && pressing == epoch));
                downRevision = shownRevision;
                if (velocity != null) velocity.recycle();
                velocity = tracking ? VelocityTracker.obtain() : null;
                if (tracking) velocity.addMovement(e);
                passedSlop = false;
                dragging = false;
                return tracking;
            }
            if (e.getPointerCount() != 1 || e.getActionMasked() == MotionEvent.ACTION_CANCEL) {
                waitingTaps.clear();
                tracking = false;
                if (velocity != null) velocity.recycle();
                velocity = null;
            }
            if (!tracking) return true;
            velocity.addMovement(e);
            if (!passedSlop) passedSlop = movedPastSlop(e, slop);
            if (passedSlop) {
                float px = e.getX(), py = e.getY();
                waitingTaps.clear();
                int dx = Math.round(x - px), dy = Math.round(y - py);
                if (dx != 0 || dy != 0) {
                    if (!dragging && !ready && !interrupted) {
                        tracking = false;
                        velocity.recycle();
                        velocity = null;
                        return true;
                    }
                    boolean start = !dragging;
                    float fromX = x, fromY = y;
                    dragging = true;
                    x -= dx;
                    y -= dy;
                    long token = ++epoch;
                    ready = false;
                    render.post(() -> complete(token, drag(host, fromX, fromY, dx, dy, start)));
                }
            } else if (!interrupted && e.getActionMasked() == MotionEvent.ACTION_UP) {
                // 손을 뗄 때 경계를 넘었더라도 시작점에서 다른 버튼으로 옮겨 가지 않는다.
                press(x, y, downRevision, true);
            }
            if (e.getActionMasked() == MotionEvent.ACTION_UP) {
                tracking = false;
                velocity.computeCurrentVelocity(1000, config.getScaledMaximumFlingVelocity());
                speed = -velocity.getYVelocity();
                velocity.recycle();
                velocity = null;
                if (!dragging) drainTaps();
                if (dragging && Math.abs(speed) >= config.getScaledMinimumFlingVelocity()) {
                    lastTime = 0;
                    coastStart = SystemClock.uptimeMillis();
                    coasting = true;
                    if (ready) frame.postOnAnimation(nextFrame);
                }
            }
            return true;
        });
        frame.addView(surface);
        setContentView(frame);
    }

    @Override protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        incomingIntent(intent, false);
    }

    private void incomingIntent(Intent intent, boolean launch) {
        if (intent == null || !Intent.ACTION_VIEW.equals(intent.getAction())) return;
        String url = intent.getDataString();
        if (url == null || url.length() > 2048) return;
        long token = epoch;
        render.post(() -> {
            int result = incoming(host, url, launch);
            if (result != 0) complete(token, result > 0, false);
        });
    }

    private void stopCoast() {
        coasting = false;
        frame.removeCallbacks(nextFrame);
    }

    private void step() {
        if (!coasting || !ready) return;
        double from = lastTime;
        double to = (SystemClock.uptimeMillis() - coastStart) / 1000.;
        double velocity = speed;
        lastTime = to;
        ready = false;
        long token = ++epoch;
        render.post(() -> {
            int state = coast(host, velocity, from, to);
            complete(token, state >= 0, state > 0);
        });
    }

    private long invalidateFrame() {
        stopCoast();
        ready = tracking = false;
        waitingTaps.clear();
        return ++epoch;
    }

    private long backNode;
    private long backSequence;
    private Object backCallback;
    private boolean resumed;
    private final Handler main = new Handler(android.os.Looper.getMainLooper());
    private final AtomicBoolean pendingDocument = new AtomicBoolean();

    private long activeFrames, frameGeneration;
    // 편집도 epoch를 바꾼다. 표면 연결 응답은 교체와 분리만으로 무효화한다.
    private long surfaceGeneration;
    private boolean surfaceAttached;

    private void updateFrames() {
        boolean enabled = resumed && surfaceAttached;
        if (enabled == (activeFrames != 0)) return;
        long generation = activeFrames = enabled ? ++frameGeneration : 0;
        render.post(() -> frameEpoch(host, generation));
    }

    // JS 또는 렌더 스레드에서 요청한다. OS 시각은 렌더 큐에 머문 시간까지 반영한다.
    private void schedule(long generation) {
        if (generation == 0) {
            requestDocument();
            return;
        }
        main.post(() -> {
            if (generation != activeFrames) return;
            Choreographer.getInstance().postFrameCallback(stamp -> {
                if (generation != activeFrames) return;
                render.post(() -> framePulse(host, generation, stamp,
                        Math.max(0L, System.nanoTime() - stamp) / 1000L));
            });
        });
    }

    // JS 스레드는 예약만 한다. 렌더 시작 이후의 변경은 다음 예약이 처리한다.
    private void requestDocument() {
        if (!pendingDocument.compareAndSet(false, true)) return;
        main.post(() -> {
            if (!resumed || isDestroyed() || !holder.getSurface().isValid()) {
                pendingDocument.set(false);
                return;
            }
            long token = epoch;
            render.post(() -> {
                pendingDocument.set(false);
                int state = refreshDocument(host);
                if (state != 0) complete(token, state > 0);
            });
        });
    }

    // API 30~32에서는 새 콜백 형식을 로드하지 않는다.
    private static final class BackApi33 {
        static Object register(SpinonActivity owner) {
            android.window.OnBackInvokedCallback callback = owner::goBack;
            owner.getOnBackInvokedDispatcher().registerOnBackInvokedCallback(
                    android.window.OnBackInvokedDispatcher.PRIORITY_DEFAULT, callback);
            return callback;
        }
        static void remove(SpinonActivity owner, Object callback) {
            owner.getOnBackInvokedDispatcher().unregisterOnBackInvokedCallback(
                    (android.window.OnBackInvokedCallback)callback);
        }
    }

    private void updateBackCallback() {
        if (android.os.Build.VERSION.SDK_INT < 33) return;
        boolean enabled = resumed && backNode != 0;
        if (enabled && backCallback == null) backCallback = BackApi33.register(this);
        else if (!enabled && backCallback != null) {
            BackApi33.remove(this, backCallback);
            backCallback = null;
        }
    }

    private void goBack() {
        if (!resumed || !ready || backNode == 0 || !holder.getSurface().isValid()) return;
        long token = invalidateFrame(), node = backNode, sequence = backSequence;
        render.post(() -> complete(token, systemBack(host, sequence, node)));
    }

    @SuppressWarnings("deprecation")
    @Override public void onBackPressed() {
        if (backNode == 0) super.onBackPressed();
        else goBack();
    }

    private void press(float px, float py, long revision, boolean touch) {
        if (touch) waitingTaps.recordAttempt();
        if (!resumed || revision == 0 || (!touch && revision != shownRevision)) {
            if (touch) waitingTaps.recordUnavailable();
            return;
        }
        if (!ready || !waitingTaps.isEmpty()) {
            if (touch && (ready || (pressing != 0 && epoch == pressing))) {
                waitingTaps.push(px, py, revision, SystemClock.uptimeMillis());
            } else if (touch) {
                waitingTaps.recordUnavailable();
            }
            return;
        }
        if (touch) waitingTaps.recordDirect();
        startPress(px, py, revision, touch);
    }

    private void drainTaps() {
        // 다음 터치가 진행 중이면 단일 탭인지 확인한 뒤 먼저 끝난 것부터 보낸다.
        if (!ready || tracking || dragging || !resumed) return;
        SpinonPendingTaps.Tap tap = waitingTaps.take(shownRevision, SystemClock.uptimeMillis());
        if (tap != null) startPress(tap.x, tap.y, tap.revision, true);
    }

    private void startPress(float px, float py, long revision, boolean touch) {
        if (getCurrentFocus() instanceof EditText) {
            frame.requestFocus();
            getSystemService(InputMethodManager.class).hideSoftInputFromWindow(frame.getWindowToken(), 0);
        }
        stopCoast();
        ready = tracking = false;
        long token = ++epoch;
        pressing = touch ? token : 0;
        render.post(() -> {
            // 접근성 동작은 이전 순번으로 수락하지 않는다. 일반 탭만 실제 대상을 다시 확인한다.
            if (revision != controlRevision &&
                    !(touch && sameButton(host, revision, controlRevision, px, py))) {
                complete(token, lastDrawSucceeded, false);
                return;
            }
            int action = revision == controlRevision ? actionAt(host, px, py) : 0;
            if (action != 0) {
                main.post(() -> performAction(token, action));
                return;
            }
            String link = revision == controlRevision ? external(host, px, py) : null;
            if (link == null) complete(token, tap(host, px, py, revision, controlRevision, touch));
            else main.post(() -> confirmExternal(token, link));
        });
    }

    private static final int FILE_REQUEST = 2142;
    private boolean filePending;
    private FileResult fileResult;

    private static final class FileResult {
        final int status;
        final String name, data;
        FileResult(int status) { this.status = status; name = data = ""; }
        FileResult(String filename, byte[] bytes, int length) {
            status = 1;
            name = android.util.Base64.encodeToString(filename.getBytes(java.nio.charset.StandardCharsets.UTF_8),
                    android.util.Base64.NO_WRAP);
            data = android.util.Base64.encodeToString(bytes, 0, length, android.util.Base64.NO_WRAP);
        }

        static FileResult read(android.content.ContentResolver resolver, android.net.Uri uri) {
            if (uri == null || !"content".equals(uri.getScheme())) return new FileResult(2);
            final int limit = 256 * 1024;
            try {
                String name = "file.bin";
                try (android.database.Cursor cursor = resolver.query(uri,
                        new String[]{android.provider.OpenableColumns.DISPLAY_NAME}, null, null, null)) {
                    if (cursor != null && cursor.moveToFirst() && !cursor.isNull(0)) {
                        String label = cursor.getString(0);
                        if (!label.isEmpty() && label.length() <= 255) name = label;
                    }
                }
                try (java.io.InputStream in = resolver.openInputStream(uri)) {
                    if (in == null) return new FileResult(2);
                    byte[] buffer = new byte[limit + 1];
                    int size = 0;
                    while (size < buffer.length) {
                        int n = in.read(buffer, size, buffer.length - size);
                        if (n < 0) break;
                        if (n == 0) return new FileResult(2);
                        size += n;
                    }
                    return size > limit ? new FileResult(4) : new FileResult(name, buffer, size);
                }
            } catch (java.io.IOException | RuntimeException error) {
                return new FileResult(2);
            }
        }
    }

    @Override protected void onActivityResult(int code, int result, Intent intent) {
        super.onActivityResult(code, result, intent);
        if (code != FILE_REQUEST || !filePending || fileResult != null) return;
        if (result != RESULT_OK || intent == null || (intent.getClipData() != null &&
                (intent.getClipData().getItemCount() != 1 || intent.getData() == null ||
                 !intent.getData().equals(intent.getClipData().getItemAt(0).getUri())))) {
            fileFinished(new FileResult(result == RESULT_CANCELED ? 3 : 2));
            return;
        }
        android.net.Uri uri = intent.getData();
        android.content.ContentResolver resolver = getApplicationContext().getContentResolver();
        var target = new java.lang.ref.WeakReference<>(this);
        Handler ui = main;
        new Thread(() -> {
            FileResult selected = FileResult.read(resolver, uri);
            ui.post(() -> {
                SpinonActivity owner = target.get();
                if (owner != null && !owner.isDestroyed()) owner.fileFinished(selected);
            });
        }, "SpinonReadFile").start();
    }

    private void fileFinished(FileResult result) {
        fileResult = result;
        deliverFile();
    }

    private void deliverFile() {
        if (fileResult == null || !resumed || !surfaceAttached || isFinishing() || isDestroyed()) return;
        FileResult result = fileResult;
        filePending = false;
        fileResult = null;
        long token = epoch;
        render.post(() -> complete(token, replyFile(host, result.status, result.name, result.data)));
    }

    private static final int CAMERA_REQUEST = 2141;
    private static final String CAMERA = android.Manifest.permission.CAMERA;
    private boolean cameraPending;
    private int cameraResult;

    private void performAction(long token, int kind) {
        if (epoch != token || isDestroyed() || isFinishing()) return;
        waitingTaps.clear();
        ready = true;
        if (!resumed || !surfaceAttached || !hasWindowFocus()) return;
        if (kind == 1) {
            boolean requested = frame.performHapticFeedback(android.view.HapticFeedbackConstants.CLOCK_TICK);
            render.post(() -> complete(token, replyAction(host, kind, requested ? 1 : 2)));
        } else if (kind == 3 && !filePending) {
            filePending = true;
            try {
                startActivityForResult(new Intent(Intent.ACTION_GET_CONTENT).setType("*/*")
                        .addCategory(Intent.CATEGORY_OPENABLE), FILE_REQUEST);
            } catch (android.content.ActivityNotFoundException | SecurityException error) {
                fileFinished(new FileResult(2));
            }
        } else if (kind == 2 && !cameraPending) {
            if (checkSelfPermission(CAMERA) == android.content.pm.PackageManager.PERMISSION_GRANTED) {
                cameraResult = 3;
            } else {
                cameraPending = true;
                try {
                    requestPermissions(new String[]{CAMERA}, CAMERA_REQUEST);
                    return;
                } catch (SecurityException | IllegalStateException error) {
                    cameraPending = false;
                    cameraResult = 2;
                }
            }
            deliverCamera();
        }
    }

    @Override public void onRequestPermissionsResult(int code, String[] permissions, int[] grants) {
        super.onRequestPermissionsResult(code, permissions, grants);
        if (code != CAMERA_REQUEST || !cameraPending) return;
        cameraPending = false;
        if (permissions.length != 1 || grants.length != 1 || !CAMERA.equals(permissions[0])) {
            cameraResult = 2;
        } else {
            cameraResult = grants[0] == android.content.pm.PackageManager.PERMISSION_GRANTED &&
                    checkSelfPermission(CAMERA) == android.content.pm.PackageManager.PERMISSION_GRANTED ? 3 : 4;
        }
        deliverCamera();
    }

    private void deliverCamera() {
        if (cameraResult == 0 || !resumed || !surfaceAttached || isFinishing() || isDestroyed()) return;
        int status = cameraResult;
        cameraResult = 0;
        long token = epoch;
        render.post(() -> complete(token, replyAction(host, 2, status)));
    }

    private void confirmExternal(long token, String link) {
        if (epoch != token || isDestroyed()) return;
        waitingTaps.clear();
        ready = true;
        if (!resumed || isFinishing()) return;
        var alert = new android.app.AlertDialog.Builder(this);
        if (link.isEmpty()) {
            alert.setTitle("허용하지 않은 링크").setPositiveButton("닫기", null);
        } else {
            alert.setTitle("외부 앱에서 열기").setMessage(link).setNegativeButton("취소", null);
            alert.setPositiveButton("열기", (dialog, which) -> {
                if (epoch != token || !resumed || isFinishing() || isDestroyed()) return;
                try {
                    startActivity(new Intent(Intent.ACTION_VIEW, android.net.Uri.parse(link))
                        .addCategory(Intent.CATEGORY_BROWSABLE));
                } catch (android.content.ActivityNotFoundException | SecurityException failure) {
                    new android.app.AlertDialog.Builder(this).setTitle("링크를 열 수 없습니다")
                        .setPositiveButton("닫기", null).show();
                }
            });
        }
        alert.show();
    }

    private void complete(long token, boolean ok) {
        complete(token, ok, true);
    }

    private void complete(long token, boolean ok, boolean more) {
        complete(token, ok, more, 0);
    }

    private void complete(long token, boolean ok, boolean more, long attachment) {
        long revision = ++controlRevision;
        lastDrawSucceeded = ok;
        byte[] data = ok ? controls(host, revision) : null;
        runOnUiThread(() -> {
            if (attachment != 0) {
                if (attachment != surfaceGeneration || isDestroyed()) return;
                if (ok) {
                    surfaceAttached = true;
                    deliverFile();
                    deliverCamera();
                    updateFrames();
                }
            } else if (ok && !surfaceAttached) return;
            if (epoch != token) return;
            pressing = 0;
            shownRevision = revision;
            ready = data != null;
            if (ready) {
                syncing = true;
                try { sync(new JSONArray(new String(data, java.nio.charset.StandardCharsets.UTF_8))); }
                catch (JSONException error) { ready = false; }
                finally { syncing = false; }
            }
            if (!ready || !more) {
                waitingTaps.clear();
                stopCoast();
            } else if (coasting) frame.postOnAnimation(nextFrame);
            if (!ready) {
                for (View view : elements.values()) removeElement(view);
                elements.clear();
                frame.setAccessibilityPaneTitle(null);
                backNode = 0;
                updateBackCallback();
            } else if (more) drainTaps();
        });
    }

    private void keyboardHint(EditText editor, String mode, String enterKeyHint) {
        if (BaseInputConnection.getComposingSpanStart(editor.getText()) >= 0) return;
        int type = InputType.TYPE_CLASS_TEXT;
        int action = EditorInfo.IME_ACTION_UNSPECIFIED;
        switch (mode) {
            case "numeric": type = InputType.TYPE_CLASS_NUMBER; break;
            case "decimal": type = InputType.TYPE_CLASS_NUMBER | InputType.TYPE_NUMBER_FLAG_DECIMAL; break;
            case "tel": type = InputType.TYPE_CLASS_PHONE; break;
            case "email": type |= InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS; break;
            case "url": type |= InputType.TYPE_TEXT_VARIATION_URI; break;
            case "search": action = EditorInfo.IME_ACTION_SEARCH; break;
        }
        // 입력 종류는 그대로 두고 명시한 Enter 키 요청을 우선한다.
        switch (enterKeyHint) {
            case "enter": action = EditorInfo.IME_ACTION_NONE; break;
            case "done": action = EditorInfo.IME_ACTION_DONE; break;
            case "go": action = EditorInfo.IME_ACTION_GO; break;
            case "next": action = EditorInfo.IME_ACTION_NEXT; break;
            case "previous": action = EditorInfo.IME_ACTION_PREVIOUS; break;
            case "search": action = EditorInfo.IME_ACTION_SEARCH; break;
            case "send": action = EditorInfo.IME_ACTION_SEND; break;
        }
        if (editor.getInputType() == type && editor.getImeOptions() == action) return;
        // 기존 문자열, 선택과 텍스트용 키 리스너를 유지한 채 IME에 힌트만 바꿔 보낸다.
        editor.setRawInputType(type);
        editor.setImeOptions(action);
        if (editor.isFocused()) getSystemService(InputMethodManager.class).restartInput(editor);
    }

    private void applyInput(DocumentField editor, String value, String mode, String action, JSONObject selection) {
        if (!editor.readOnly) keyboardHint(editor, mode, action);
        if (!TextUtils.equals(value, editor.getText())) {
            // 앱이 값을 바꿨을 때만 HTML 입력처럼 선택을 풀고 새 문자열 끝으로 옮긴다.
            editor.setText(value);
            editor.setSelection(editor.length());
        }
        // 같은 장면을 다시 받아도 사용자가 옮긴 선택은 되감지 않는다.
        if (selection == null) return;
        String revision = selection.optString("revision");
        if (revision.isEmpty() || revision.equals(editor.selectionRevision)) return;
        int start = selection.optInt("start", -1), end = selection.optInt("end", -1);
        if (start < 0 || end < start || end > editor.length()) return;
        editor.selectionRevision = revision;
        if (selection.optBoolean("backward")) editor.setSelection(end, start);
        else editor.setSelection(start, end);
    }

    private void clearPendingInput(Editable text) {
        for (PendingInput pending : text.getSpans(0, text.length(), PendingInput.class)) text.removeSpan(pending);
    }

    private void syncInput(DocumentField editor, long node, String value, String mode, String action, JSONObject selection) {
        Editable text = editor.getText();
        clearPendingInput(text);
        if (BaseInputConnection.getComposingSpanStart(text) < 0) {
            applyInput(editor, value, mode, action, selection);
            return;
        }
        editor.selectionDirty = true;
        PendingInput pending = new PendingInput(editor, node, value, mode, action, selection);
        text.setSpan(pending, 0, text.length(), Spanned.SPAN_INCLUSIVE_INCLUSIVE);
    }

    // 조합 범위만 사라지면 TextWatcher가 호출되지 않는다. 같은 편집에서 뒤따르는
    // 문자열 변경과 새 조합을 먼저 처리하고 아직 유효한 마지막 응답만 반영한다.
    private final class PendingInput implements SpanWatcher {
        private final DocumentField editor;
        private final long node, token = epoch;
        private final String original, value, mode, action;
        private final JSONObject selection;
        private boolean posted;

        PendingInput(DocumentField editor, long node, String value, String mode, String action, JSONObject selection) {
            this.selection = selection;
            this.editor = editor;
            this.node = node;
            original = editor.getText().toString();
            this.value = value;
            this.mode = mode;
            this.action = action;
        }

        public void onSpanAdded(Spannable text, Object what, int start, int end) {}
        public void onSpanChanged(Spannable text, Object what, int oldStart, int oldEnd, int start, int end) {}
        public void onSpanRemoved(Spannable text, Object what, int start, int end) {
            if (what == this || posted || BaseInputConnection.getComposingSpanStart(text) >= 0) return;
            posted = true;
            editor.post(() -> {
                posted = false;
                if (text.getSpanStart(this) < 0 || BaseInputConnection.getComposingSpanStart(text) >= 0) return;
                text.removeSpan(this);
                if (epoch != token || !ready || elements.get(node) != editor || editor.getText() != text ||
                        !editor.isAttachedToWindow() || !TextUtils.equals(original, text)) return;
                syncing = true;
                try { applyInput(editor, value, mode, action, selection); }
                finally { syncing = false; }
            });
        }
    }

    private final class DocumentField extends EditText {
        private final boolean pick;
        private final android.text.method.KeyListener original;
        private final android.text.InputFilter[] filters;
        private boolean readOnly;
        private int maxLength = -1;
        private int editedStart = -1, editedEnd = -1;
        private android.text.InputFilter[] editableFilters;
        private String selectionRevision;
        private long node, selectionSequence;
        private boolean selectionPosted, selectionDirty;

        @Override protected void onSelectionChanged(int start, int end) {
            super.onSelectionChanged(start, end);
            if (node != 0 && !pick) {
                selectionDirty = true;
                sendPosition();
            }
        }

        @Override protected void onFocusChanged(boolean focused, int direction, android.graphics.Rect previous) {
            super.onFocusChanged(focused, direction, previous);
            if (node != 0 && !pick) {
                selectionDirty = true;
                sendPosition();
            }
        }

        void sendPosition() {
            if (!selectionDirty || selectionPosted) return;
            selectionPosted = true;
            // 한 편집에서 양끝이 차례로 움직인다. UI 차례가 끝난 뒤 한 쌍으로 보낸다.
            post(() -> {
                selectionPosted = false;
                // 같은 UI 차례에 두 편집기가 바뀌면 새 입력을 먼저 알려 이동 상대를 보존한다.
                if (getCurrentFocus() instanceof DocumentField next && next != this) {
                    next.deliverPosition();
                }
                deliverPosition();
            });
        }

        private void deliverPosition() {
            if (!selectionDirty) return;
            if (!ready || !isEnabled() || !isAttachedToWindow() || elements.get(node) != this) return;
            final int anchor = getSelectionStart(), caret = getSelectionEnd();
            if (anchor < 0 || caret < 0) return;
            selectionDirty = false;
            final long sequence = selectionSequence;
            final boolean focused = isFocused();
            final String value = getText().toString();
            render.post(() -> {
                if (host != 0) observeSelection(host, sequence, node, value, anchor, caret, focused);
            });
        }

        DocumentField(boolean pick) {
            super(SpinonActivity.this);
            this.pick = pick;
            setSingleLine(true);
            setInputType(InputType.TYPE_CLASS_TEXT);
            original = getKeyListener();
            filters = getFilters();
            editableFilters = filters;
            if (pick) setFocusable(false);
        }

        @Override public boolean dispatchTouchEvent(MotionEvent event) {
            return !pick && super.dispatchTouchEvent(event);
        }

        void lengthLimit(int limit) {
            if (maxLength == limit) return;
            maxLength = limit;
            editableFilters = filters;
            if (limit >= 0) {
                android.text.InputFilter.LengthFilter length = new android.text.InputFilter.LengthFilter(limit);
                editableFilters = new android.text.InputFilter[]{(src, from, to, dest, lo, hi) -> {
                    // 앱이 준 전체 값과 IME 임시 문자열에는 사용자 편집 한도를 적용하지 않는다.
                    if (syncing || from == to) return null;
                    if (src instanceof Spanned marked) {
                        for (Object span : marked.getSpans(from, to, Object.class)) {
                            if ((marked.getSpanFlags(span) & Spanned.SPAN_COMPOSING) != 0) return null;
                        }
                    }
                    return length.filter(src, from, to, dest, lo, hi);
                }};
            }
            if (!readOnly) setFilters(editableFilters);
        }

        @Override public InputConnection onCreateInputConnection(EditorInfo info) {
            InputConnection connection = super.onCreateInputConnection(info);
            if (connection == null) return null;
            return new InputConnectionWrapper(connection, false) {
                @Override public boolean finishComposingText() {
                    Editable text = getText();
                    int start = BaseInputConnection.getComposingSpanStart(text);
                    int end = BaseInputConnection.getComposingSpanEnd(text);
                    // setComposingRegion은 기존 값에 표시만 한다. 편집하지 않은 구간은 자르지 않는다.
                    boolean edited = start == editedStart && end == editedEnd;
                    editedStart = editedEnd = -1;
                    boolean result = super.finishComposingText();
                    // 조합 표시만 사라지면 필터가 다시 호출되지 않는다. 조합 밖의 접미사는 보존한다.
                    if (result && edited && !syncing && !readOnly && isEnabled() && getText() == text &&
                            elements.get(node) == DocumentField.this && maxLength >= 0 &&
                            start >= 0 && start < end && end <= text.length() &&
                            BaseInputConnection.getComposingSpanStart(text) < 0 && text.length() > maxLength) {
                        int cut = Math.max(start, end - (text.length() - maxLength));
                        if (cut > start && Character.isHighSurrogate(text.charAt(cut - 1))) cut--;
                        text.delete(cut, end);
                    }
                    return result;
                }
            };
        }

        void lockEditing(boolean locked) {
            if (readOnly == locked) return;
            readOnly = locked;
            int start = getSelectionStart(), end = getSelectionEnd();
            clearPendingInput(getText());
            if (locked) {
                editedStart = editedEnd = -1;
                BaseInputConnection.removeComposingSpans(getText());
                // 이전 InputConnection이 남아 있어도 본문 교체를 허용하지 않는다.
                setFilters(new android.text.InputFilter[]{(src, from, to, dest, lo, hi) ->
                    syncing ? null : dest.subSequence(lo, hi)});
                setKeyListener(null);
                setTextIsSelectable(true);
            } else {
                setFilters(editableFilters);
                setTextIsSelectable(false);
                setKeyListener(original);
            }
            setShowSoftInputOnFocus(!locked);
            setFocusableInTouchMode(!pick);
            setFocusable(!pick);
            if (start >= 0 && end >= 0) setSelection(start, end);
            if (isFocused()) {
                InputMethodManager ime = getSystemService(InputMethodManager.class);
                if (locked) ime.hideSoftInputFromWindow(getWindowToken(), 0);
                ime.restartInput(this);
            }
        }

        @Override public boolean performAccessibilityAction(int action, Bundle args) {
            if (readOnly && (action == AccessibilityNodeInfo.ACTION_SET_TEXT ||
                    action == AccessibilityNodeInfo.ACTION_PASTE || action == AccessibilityNodeInfo.ACTION_CUT)) return false;
            return super.performAccessibilityAction(action, args);
        }
    }

    private EditText field(long node) {
        // 선택 중에도 값과 안내 문구를 그리되 터치는 아래 표면이 받는다.
        DocumentField view = new DocumentField(preview() && picking());
        view.node = node;
        view.setBackground(null);
        view.setTextColor(0xff172942);
        view.setHintTextColor(0xff657286);
        int inset = Math.round(10 * getResources().getDisplayMetrics().density);
        view.setPadding(inset, 0, inset, 0);
        view.addTextChangedListener(new TextWatcher() {
            private String replaced;
            private boolean unchanged;

            public void beforeTextChanged(CharSequence s, int start, int count, int after) {
                // 길이가 같을 때만 교체될 부분을 복사한다. 원래 Editable은 제자리에서 바뀐다.
                replaced = !syncing && count == after ? TextUtils.substring(s, start, start + count) : null;
            }
            public void onTextChanged(CharSequence s, int start, int before, int count) {
                unchanged = replaced != null && replaced.length() == count &&
                        TextUtils.regionMatches(s, start, replaced, 0, count);
                replaced = null;
            }
            public void afterTextChanged(Editable s) {
                int start = BaseInputConnection.getComposingSpanStart(s);
                boolean composing = start >= 0;
                if (syncing || !composing) {
                    view.editedStart = view.editedEnd = -1;
                } else if (!unchanged) {
                    view.editedStart = start;
                    view.editedEnd = BaseInputConnection.getComposingSpanEnd(s);
                }
                if (syncing || view.readOnly || elements.get(node) != view || !view.isEnabled() || !holder.getSurface().isValid()) return;
                // 제어 값 복원 뒤 IME가 같은 문자를 다시 조합 표시할 수 있다. 위치 변경은 별도로 보낸다.
                if (composing && unchanged) return;
                long token = invalidateFrame();
                String text = s.toString();
                int anchor = view.getSelectionStart(), caret = view.getSelectionEnd();
                render.post(() -> complete(token, edit(host, node, text, anchor, caret, composing)));
            }
        });
        return view;
    }

    // GPU가 그린 링크에 OS가 활성화할 수 있는 텍스트 범위를 붙인다.
    private final class Link extends TextView {
        Link() {
            super(SpinonActivity.this);
            setBackground(null);
        }

        void label(String label) {
            if (TextUtils.equals(getText(),label)) return;
            SpannableString text = new SpannableString(label);
            text.setSpan(new ClickableSpan() {
                @Override public void onClick(View widget) {
                    if (widget == Link.this && isEnabled() && getParent() == frame) performClick();
                }
            },0,label.length(),Spanned.SPAN_EXCLUSIVE_EXCLUSIVE);
            setText(text);
        }

        @Override protected void onDraw(Canvas canvas) {}
        @Override public boolean dispatchTouchEvent(MotionEvent event) { return false; }
    }

    // 문서의 단순 텍스트 목록은 한 열로 노출한다. 그리기와 터치는 계속 표면이 맡는다.
    @SuppressWarnings("deprecation")
    private final class Rows extends FrameLayout {
        private int count;
        private final class Row extends View {
            int index;
            Row() {
                super(SpinonActivity.this);
                setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_YES);
            }
            @Override public CharSequence getAccessibilityClassName() { return "android.widget.TextView"; }
            @Override public void onInitializeAccessibilityNodeInfo(AccessibilityNodeInfo info) {
                super.onInitializeAccessibilityNodeInfo(info);
                info.setCollectionItemInfo(AccessibilityNodeInfo.CollectionItemInfo.obtain(index,1,0,1,false,false));
            }
        }

        Rows() {
            super(SpinonActivity.this);
            setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_YES);
        }
        @Override public CharSequence getAccessibilityClassName() { return "android.widget.ListView"; }
        @Override public boolean dispatchTouchEvent(MotionEvent event) { return false; }
        @Override public void onInitializeAccessibilityNodeInfo(AccessibilityNodeInfo info) {
            super.onInitializeAccessibilityNodeInfo(info);
            info.setCollectionInfo(AccessibilityNodeInfo.CollectionInfo.obtain(count,1,false));
        }

        void update(JSONArray rows, int left, int top, int right, int bottom) throws JSONException {
            count = rows.length();
            int visible = 0;
            for (int index=0; index<count; index++) {
                JSONObject item = rows.getJSONObject(index);
                double x = item.getDouble("x"), y = item.getDouble("y");
                int l = Math.max(left,(int)Math.round(x)), t = Math.max(top,(int)Math.round(y));
                int r = Math.min(right,(int)Math.round(x+item.getDouble("width")));
                int b = Math.min(bottom,(int)Math.round(y+item.getDouble("height")));
                if (l>=r || t>=b) continue;
                Row row = (Row)getChildAt(visible++);
                if (row==null) {
                    row = new Row();
                    addView(row);
                }
                row.index = index;
                row.setContentDescription(item.getString("label"));
                LayoutParams bounds = new LayoutParams(r-l,b-t);
                bounds.leftMargin = l-left;
                bounds.topMargin = t-top;
                row.setLayoutParams(bounds);
            }
            while (getChildCount()>visible) removeViewAt(getChildCount()-1);
            setVisibility(visible>0 ? VISIBLE : INVISIBLE);
        }
    }

    // 접근성 탐색은 네이티브 컨트롤을 사용하고 일반 터치는 SurfaceView에서 판정한다.
    private View semantic(String kind) {
        if (kind.equals("ul")) return new Rows();
        boolean button = kind.equals("button");
        View view = kind.equals("a") ? new Link() : new View(this) {
            @Override public boolean onTouchEvent(MotionEvent event) { return false; }
            @Override public CharSequence getAccessibilityClassName() {
                return button ? "android.widget.Button" :
                        kind.equals("img") ? "android.widget.ImageView" : "android.widget.TextView";
            }
        };
        view.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_YES);
        if (button || view instanceof Link) view.setOnClickListener(v -> {
            if (v.isEnabled() && v.getParent() == frame) {
                press(v.getX() - frame.getPaddingLeft() + v.getWidth()/2f,
                      v.getY() - frame.getPaddingTop() + v.getHeight()/2f, shownRevision, false);
            }
        });
        return view;
    }

    private void removeElement(View view) {
        if (view instanceof EditText editor) clearPendingInput(editor.getText());
        frame.removeView(view);
        if (view instanceof SpinonLocalPage page) page.dispose();
    }

    private void pagesActive(boolean visible) {
        for (View view : elements.values()) {
            if (view instanceof SpinonLocalPage page) page.active(visible);
        }
    }

    private void removePages() {
        elements.entrySet().removeIf(entry -> {
            if (!(entry.getValue() instanceof SpinonLocalPage page)) return false;
            removeElement(page);
            return true;
        });
    }

    private void sync(JSONArray controls) throws JSONException {
        HashSet<Long> live = new HashSet<>();
        java.util.LinkedHashMap<View, String> labels = null;
        int width = holder.getSurfaceFrame().width();
        int height = holder.getSurfaceFrame().height();
        int previous = View.NO_ID;
        String title = null;
        long target = 0, sequence = 0;
        for (int i=0; i<controls.length(); i++) {
            JSONObject c = controls.getJSONObject(i);
            long node = c.getLong("id");
            String kind = c.getString("kind");
            boolean heading = c.optBoolean("screenTitle");
            if (heading) title = c.getString("label");
            double x = c.getDouble("x"), y = c.getDouble("y");
            int left = (int)Math.round(x), top = (int)Math.round(y);
            int right = (int)Math.round(x + c.getDouble("width"));
            int bottom = (int)Math.round(y + c.getDouble("height"));
            boolean local = kind.equals("local-page");
            if (local && (left < 0 || top < 0 || right > width || bottom > height)) continue;
            if (!kind.equals("input")) {
                // 시스템 여백이나 화면 밖 여유 행을 접근성 동작 영역에 넣지 않는다.
                left = Math.max(0, left);
                top = Math.max(0, top);
                right = Math.min(width, right);
                bottom = Math.min(height, bottom);
                if (left >= right || top >= bottom) continue;
            }
            if (kind.equals("button") && c.has("backSequence") && !c.getBoolean("disabled")
                    && !(preview() && picking())) {
                target = node;
                sequence = c.getLong("backSequence");
            }
            live.add(node);
            View view = elements.get(node);
            if (view != null && local != (view instanceof SpinonLocalPage)) {
                removeElement(view);
                view = null;
            }
            if (view == null) {
                view = local ? new SpinonLocalPage(this) : kind.equals("input") ? field(node) : semantic(kind);
                view.setId(View.generateViewId());
                elements.put(node,view);
                frame.addView(view);
            }
            view.setAccessibilityHeading(heading);
            view.setAccessibilityTraversalAfter(previous);
            previous = view.getId();
            view.setEnabled(!c.getBoolean("disabled"));
            if (view instanceof SpinonLocalPage page) page.update(c.getString("html"), c.getString("label"), resumed);
            else if (view instanceof Link link) link.label(c.getString("label"));
            else {
                String label = c.getString("label");
                if (!TextUtils.equals(view.getContentDescription(), label)) {
                    if (labels == null) labels = new java.util.LinkedHashMap<>();
                    labels.put(view, label);
                }
            }
            if (view instanceof Rows list) list.update(c.getJSONArray("items"),left,top,right,bottom);
            if (view instanceof DocumentField editor) {
                editor.selectionSequence = c.getLong("selectionSequence");
                editor.lengthLimit(c.optInt("maxLength", -1));
                editor.lockEditing(c.optBoolean("readOnly"));
                editor.setHint(c.getString("placeholder"));
                syncInput(editor, node, c.getString("value"), c.optString("inputMode"),
                        c.optString("enterKeyHint"), c.optJSONObject("selection"));
                editor.sendPosition();
            }
            FrameLayout.LayoutParams bounds = new FrameLayout.LayoutParams(right - left, bottom - top);
            bounds.leftMargin = left;
            bounds.topMargin = top;
            view.setLayoutParams(bounds);
        }
        elements.entrySet().removeIf(entry -> {
            if (live.contains(entry.getKey())) return false;
            removeElement(entry.getValue());
            return true;
        });
        // 이름 변경 알림이 제거할 버튼이나 아직 추가하지 않은 버튼보다 먼저 나가지 않게 한다.
        if (labels != null) labels.forEach(View::setContentDescription);
        if (!TextUtils.equals(title, frame.getAccessibilityPaneTitle())) {
            frame.setAccessibilityPaneTitle(title);
        }
        backNode = target;
        backSequence = sequence;
        updateBackCallback();
        if (notice != null) notice.bringToFront();
    }

    @Override public void surfaceCreated(SurfaceHolder holder) {}

    @Override public void surfaceChanged(SurfaceHolder holder, int format, int width, int height) {
        long generation = ++surfaceGeneration;
        surfaceAttached = false;
        updateFrames();
        long token = invalidateFrame();
        float scale = getResources().getDisplayMetrics().density;
        boolean dark = (getResources().getConfiguration().uiMode & Configuration.UI_MODE_NIGHT_MASK)
                == Configuration.UI_MODE_NIGHT_YES;
        Surface surface = holder.getSurface();
        sendPlatform();
        render.post(() -> complete(token, attach(host, surface, width, height, scale, dark), true, generation));
    }

    @Override public void surfaceDestroyed(SurfaceHolder holder) {
        ++surfaceGeneration;
        surfaceAttached = false;
        // SurfaceView가 창 표시 변경을 전달하는 중에는 같은 부모의 자식을 지우지 않는다.
        main.post(() -> {
            if (!surfaceAttached && !isDestroyed()) removePages();
        });
        updateFrames();
        backNode = 0;
        updateBackCallback();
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

    private void showIssue(byte[] bytes) {
        if (isFinishing() || isDestroyed()) return;
        if (bytes == null) {
            if (notice != null) frame.removeView(notice);
            notice = null;
            return;
        }
        String message = new String(bytes, java.nio.charset.StandardCharsets.UTF_8);
        if (notice == null) {
            notice = new TextView(this);
            notice.setTextColor(0xfffff4f4);
            notice.setBackgroundColor(0xff471a24);
            notice.setTextSize(16);
            notice.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_ASSERTIVE);
            int gap = Math.round(14 * getResources().getDisplayMetrics().density);
            notice.setPadding(gap, gap, gap, gap);
            FrameLayout.LayoutParams bounds = new FrameLayout.LayoutParams(
                    FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.WRAP_CONTENT, Gravity.BOTTOM);
            bounds.setMargins(gap, gap, gap, gap);
            frame.addView(notice,bounds);
        }
        if (!TextUtils.equals(message, notice.getText())) notice.setText(message);
    }

    // 개발 앱에서만 렌더 큐가 대기 중인 갱신을 확인한다. 일반 입력과 같은 큐 순서를 지킨다.
    private final Runnable checkStyle = new Runnable() {
        @Override public void run() {
            long token = epoch;
            boolean canUpdate = ready && !tracking && !coasting && holder.getSurface().isValid();
            render.post(() -> {
                byte[] issue = readIssue();
                runOnUiThread(() -> showIssue(issue));
                if (canUpdate) {
                    int state = updateStyle(host);
                    if (state != 0) complete(token, state > 0);
                }
            });
            frame.postDelayed(this, 250);
        }
    };

    @Override protected void onResume() {
        super.onResume();
        resumed = true;
        pagesActive(true);
        updateFrames();
        render.post(() -> pauseTimers(host, false));
        sendPlatform();
        deliverFile();
        deliverCamera();
        requestDocument();
        updateBackCallback();
        if (preview()) frame.post(checkStyle);
    }

    @Override protected void onPause() {
        pressing = 0;
        waitingTaps.clear();
        resumed = false;
        pagesActive(false);
        updateFrames();
        sendPlatform();
        render.post(() -> pauseTimers(host, true));
        updateBackCallback();
        frame.removeCallbacks(checkStyle);
        stopCoast();
        if (velocity != null) velocity.recycle();
        velocity = null;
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
        removePages();
        super.onDestroy();
    }
}
