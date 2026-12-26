package dev.spinon.bootstrap;

import android.util.Log;
import android.view.MotionEvent;
import android.view.PointerIcon;
import android.view.View;

/**
 * 마우스 포인터의 모양을 요소의 CSS cursor에 맞춥니다. 요소의 자리는 render queue만 알기 때문에 UI 스레드는 포인터의
 * 자리만 적어 두고, 모양은 render queue에서 찾습니다.
 */
final class PointerCursor implements View.OnHoverListener {
    /** render queue에서 화면의 점에 쓸 모양을 찾습니다. 찾지 못하면 -1입니다. */
    interface Scene {
        int cursorAt(float x, float y);
    }

    /** SpinonCursor의 차례대로 놓은 Android의 포인터 모양 */
    private static final int[] TYPES = {
            PointerIcon.TYPE_ARROW,
            PointerIcon.TYPE_ARROW,
            PointerIcon.TYPE_NULL,
            PointerIcon.TYPE_CONTEXT_MENU,
            PointerIcon.TYPE_HELP,
            PointerIcon.TYPE_HAND,
            PointerIcon.TYPE_WAIT,
            PointerIcon.TYPE_WAIT,
            PointerIcon.TYPE_CELL,
            PointerIcon.TYPE_CROSSHAIR,
            PointerIcon.TYPE_TEXT,
            PointerIcon.TYPE_VERTICAL_TEXT,
            PointerIcon.TYPE_ALIAS,
            PointerIcon.TYPE_COPY,
            PointerIcon.TYPE_ALL_SCROLL,
            PointerIcon.TYPE_NO_DROP,
            PointerIcon.TYPE_NO_DROP,
            PointerIcon.TYPE_GRAB,
            PointerIcon.TYPE_GRABBING,
            PointerIcon.TYPE_ALL_SCROLL,
            PointerIcon.TYPE_HORIZONTAL_DOUBLE_ARROW,
            PointerIcon.TYPE_VERTICAL_DOUBLE_ARROW,
            PointerIcon.TYPE_VERTICAL_DOUBLE_ARROW,
            PointerIcon.TYPE_HORIZONTAL_DOUBLE_ARROW,
            PointerIcon.TYPE_VERTICAL_DOUBLE_ARROW,
            PointerIcon.TYPE_HORIZONTAL_DOUBLE_ARROW,
            PointerIcon.TYPE_TOP_RIGHT_DIAGONAL_DOUBLE_ARROW,
            PointerIcon.TYPE_TOP_LEFT_DIAGONAL_DOUBLE_ARROW,
            PointerIcon.TYPE_TOP_LEFT_DIAGONAL_DOUBLE_ARROW,
            PointerIcon.TYPE_TOP_RIGHT_DIAGONAL_DOUBLE_ARROW,
            PointerIcon.TYPE_HORIZONTAL_DOUBLE_ARROW,
            PointerIcon.TYPE_VERTICAL_DOUBLE_ARROW,
            PointerIcon.TYPE_TOP_RIGHT_DIAGONAL_DOUBLE_ARROW,
            PointerIcon.TYPE_TOP_LEFT_DIAGONAL_DOUBLE_ARROW,
            PointerIcon.TYPE_ZOOM_IN,
            PointerIcon.TYPE_ZOOM_OUT,
    };

    private final View view;
    /** 포인터가 움직였으니 모양을 다시 찾도록 render queue에 알립니다. */
    private final Runnable request;
    private float x;
    private float y;
    private boolean isInside;
    private int shown = -1;

    private PointerCursor(View view, Runnable request) {
        this.view = view;
        this.request = request;
    }

    static PointerCursor install(View view, Runnable request) {
        PointerCursor cursor = new PointerCursor(view, request);
        view.setOnHoverListener(cursor);
        return cursor;
    }

    @Override
    public boolean onHover(View hovered, MotionEvent event) {
        synchronized (this) {
            x = event.getX();
            y = event.getY();
            isInside = event.getActionMasked() != MotionEvent.ACTION_HOVER_EXIT;
            if (!isInside) return false;
        }
        request.run();
        return false;
    }

    /** render queue에서 부릅니다. 스크롤하거나 다시 배치해서 포인터 아래의 요소가 바뀐 때에도 부릅니다. */
    synchronized void apply(Scene scene) {
        if (!isInside) return;
        int cursor = scene.cursorAt(x, y);
        if (cursor < 0 || cursor >= TYPES.length || cursor == shown) return;
        shown = cursor;
        int type = TYPES[cursor];
        view.post(() -> {
            view.setPointerIcon(PointerIcon.getSystemIcon(view.getContext(), type));
            Log.i("SpinonBootstrap", "SPINON_POINTER_ICON cursor=" + cursor + " type=" + type);
        });
    }
}
