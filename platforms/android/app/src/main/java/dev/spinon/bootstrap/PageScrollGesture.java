package dev.spinon.bootstrap;

import android.content.Context;
import android.view.GestureDetector;
import android.view.InputDevice;
import android.view.MotionEvent;
import android.view.View;
import android.view.ViewConfiguration;
import android.widget.OverScroller;

/** 기본 문서와 그 안의 스크롤 상자를 끌고 던지는 동작과 휠을 기기 픽셀의 이동량으로 바꿉니다. UI 스레드에서만 사용합니다. */
final class PageScrollGesture extends GestureDetector.SimpleOnGestureListener
        implements View.OnTouchListener, View.OnGenericMotionListener, Runnable {
    /** 한 방향으로 이만큼 더 많이 끌면 손을 뗄 때까지 그 축으로만 움직입니다. Chrome의 값입니다. */
    private static final float AXIS_LOCK_RATIO = 1.25f;
    /** 휠을 이만큼(ms) 쉬면 스크롤할 대상을 다시 찾습니다. */
    private static final long WHEEL_PAUSE = 500;

    private final View view;
    private final ScrollTracker tracker;
    private final Runnable draw;
    private final GestureDetector detector;
    private final OverScroller scroller;
    private final float touchSlop;
    private final float wheelX;
    private final float wheelY;
    private boolean isFirstMove;
    /** 정수 픽셀로 옮기고 남은 거리 */
    private float restX;
    private float restY;
    private boolean locksX;
    private boolean locksY;
    private int flungX;
    private int flungY;
    /** 대상을 찾으면 던질 속도. 던질 것이 없으면 null이다. */
    private int[] pendingFling;
    private long lastWheel;

    private PageScrollGesture(View view, ScrollTracker tracker, Runnable draw) {
        Context context = view.getContext();
        ViewConfiguration configuration = ViewConfiguration.get(context);
        this.view = view;
        this.tracker = tracker;
        this.draw = draw;
        detector = new GestureDetector(context, this);
        scroller = new OverScroller(context);
        touchSlop = configuration.getScaledTouchSlop();
        wheelX = configuration.getScaledHorizontalScrollFactor();
        wheelY = configuration.getScaledVerticalScrollFactor();
    }

    /** draw는 옮긴 자리를 화면에 그리도록 요청합니다. */
    static void install(View view, ScrollTracker tracker, Runnable draw) {
        PageScrollGesture gesture = new PageScrollGesture(view, tracker, draw);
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
        stop();
        if (event.getEventTime() - lastWheel > WHEEL_PAUSE) tracker.start(event.getX(), event.getY());
        lastWheel = event.getEventTime();
        scrollBy(event.getAxisValue(MotionEvent.AXIS_HSCROLL) * wheelX,
                -event.getAxisValue(MotionEvent.AXIS_VSCROLL) * wheelY);
        return true;
    }

    @Override
    public boolean onDown(MotionEvent event) {
        stop();
        tracker.start(event.getX(), event.getY());
        isFirstMove = true;
        locksX = false;
        locksY = false;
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
            locksX = Math.abs(distanceY) > Math.abs(distanceX) * AXIS_LOCK_RATIO;
            locksY = Math.abs(distanceX) > Math.abs(distanceY) * AXIS_LOCK_RATIO;
        }
        scrollBy(locksX ? 0 : distanceX * kept, locksY ? 0 : distanceY * kept);
        return true;
    }

    @Override
    public boolean onFling(MotionEvent down, MotionEvent up, float velocityX, float velocityY) {
        pendingFling = new int[] {
            locksX ? 0 : Math.round(-velocityX), locksY ? 0 : Math.round(-velocityY),
        };
        // 끌기로 인정받자마자 손을 떼면 1픽셀을 옮겨 그 방향의 대상을 찾는다.
        if (tracker.isStill()) move(Integer.signum(pendingFling[0]), Integer.signum(pendingFling[1]));
        view.postOnAnimation(this);
        return true;
    }

    /** 던진 대상을 화면이 갱신될 때마다 옮깁니다. */
    @Override
    public void run() {
        if (pendingFling != null) {
            // 빠르게 던지면 대상을 찾기 전에 손을 뗀다. 끝을 알아야 던질 수 있다.
            if (tracker.isFinding()) {
                view.postOnAnimation(this);
                return;
            }
            int[] position = tracker.position();
            flungX = position[0];
            flungY = position[1];
            scroller.fling(flungX, flungY, pendingFling[0], pendingFling[1],
                    position[2], position[4], position[3], position[5]);
            pendingFling = null;
        }
        if (!scroller.computeScrollOffset()) return;
        int x = scroller.getCurrX();
        int y = scroller.getCurrY();
        move(x - flungX, y - flungY);
        flungX = x;
        flungY = y;
        view.postOnAnimation(this);
    }

    private void scrollBy(float deltaX, float deltaY) {
        restX += deltaX;
        restY += deltaY;
        // 버리면 41픽셀이 40.99999로 계산되었을 때 1픽셀을 덜 움직인다.
        int x = Math.round(restX);
        int y = Math.round(restY);
        restX -= x;
        restY -= y;
        move(x, y);
    }

    private void move(int deltaX, int deltaY) {
        if (tracker.scrollBy(deltaX, deltaY)) draw.run();
    }

    private void stop() {
        scroller.forceFinished(true);
        pendingFling = null;
        restX = 0;
        restY = 0;
    }
}
