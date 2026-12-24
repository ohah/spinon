package dev.spinon.bootstrap;

import android.content.Context;
import android.view.GestureDetector;
import android.view.InputDevice;
import android.view.MotionEvent;
import android.view.View;
import android.view.ViewConfiguration;
import android.widget.OverScroller;

/** 기본 문서를 끌고 던지는 동작과 휠을 기기 픽셀의 이동량으로 바꿉니다. UI 스레드에서만 사용합니다. */
final class PageScrollGesture extends GestureDetector.SimpleOnGestureListener
        implements View.OnTouchListener, View.OnGenericMotionListener, Runnable {
    /** 스크롤할 문서입니다. */
    interface Page {
        /** 문서의 자리와 끝 {x, y, 가로 끝, 세로 끝}입니다. 아직 그리지 않은 이동량도 더한 값입니다. */
        int[] position();

        void scrollBy(int deltaX, int deltaY);
    }

    private final View view;
    private final Page page;
    private final GestureDetector detector;
    private final OverScroller scroller;
    private final float touchSlop;
    private final float wheelX;
    private final float wheelY;
    private boolean isFirstMove;
    /** 옮기지 못하고 남은 1픽셀 미만의 거리 */
    private float restX;
    private float restY;
    private int flungX;
    private int flungY;

    private PageScrollGesture(View view, Page page) {
        Context context = view.getContext();
        ViewConfiguration configuration = ViewConfiguration.get(context);
        this.view = view;
        this.page = page;
        detector = new GestureDetector(context, this);
        scroller = new OverScroller(context);
        touchSlop = configuration.getScaledTouchSlop();
        wheelX = configuration.getScaledHorizontalScrollFactor();
        wheelY = configuration.getScaledVerticalScrollFactor();
    }

    static void install(View view, Page page) {
        PageScrollGesture gesture = new PageScrollGesture(view, page);
        view.setOnTouchListener(gesture);
        view.setOnGenericMotionListener(gesture);
    }

    @Override
    public boolean onTouch(View touched, MotionEvent event) {
        return detector.onTouchEvent(event);
    }

    @Override
    public boolean onGenericMotion(View moved, MotionEvent event) {
        if (event.getActionMasked() != MotionEvent.ACTION_SCROLL
                || !event.isFromSource(InputDevice.SOURCE_CLASS_POINTER)) return false;
        scroller.forceFinished(true);
        scrollBy(event.getAxisValue(MotionEvent.AXIS_HSCROLL) * wheelX,
                -event.getAxisValue(MotionEvent.AXIS_VSCROLL) * wheelY);
        return true;
    }

    @Override
    public boolean onDown(MotionEvent event) {
        scroller.forceFinished(true);
        isFirstMove = true;
        restX = 0;
        restY = 0;
        return true;
    }

    @Override
    public boolean onScroll(MotionEvent down, MotionEvent move, float distanceX, float distanceY) {
        float kept = 1;
        if (isFirstMove) {
            // 끌기로 인정받을 때까지 움직인 거리만큼 문서가 튀지 않게 한다.
            isFirstMove = false;
            float distance = (float) Math.hypot(distanceX, distanceY);
            kept = distance > touchSlop ? 1 - touchSlop / distance : 0;
        }
        scrollBy(distanceX * kept, distanceY * kept);
        return true;
    }

    @Override
    public boolean onFling(MotionEvent down, MotionEvent up, float velocityX, float velocityY) {
        int[] position = page.position();
        flungX = position[0];
        flungY = position[1];
        scroller.fling(flungX, flungY, Math.round(-velocityX), Math.round(-velocityY),
                0, position[2], 0, position[3]);
        view.postOnAnimation(this);
        return true;
    }

    /** 던진 문서를 화면이 갱신될 때마다 옮깁니다. */
    @Override
    public void run() {
        if (!scroller.computeScrollOffset()) return;
        int x = scroller.getCurrX();
        int y = scroller.getCurrY();
        page.scrollBy(x - flungX, y - flungY);
        flungX = x;
        flungY = y;
        view.postOnAnimation(this);
    }

    private void scrollBy(float deltaX, float deltaY) {
        restX += deltaX;
        restY += deltaY;
        int x = (int) restX;
        int y = (int) restY;
        restX -= x;
        restY -= y;
        page.scrollBy(x, y);
    }
}
