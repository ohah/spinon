package dev.spinon.bootstrap;

/**
 * 손가락이 움직이는 대상과, 다음에 그릴 때 옮길 거리입니다. 문서의 자리와 배치는 render queue만 알기 때문에 UI 스레드는
 * 이동량만 모아 둡니다. 두 스레드가 함께 씁니다.
 */
final class ScrollTracker {
    /** render queue에서 문서를 움직이는 기능입니다. 상태는 {대상, x, y, 시작 x, 시작 y, 끝 x, 끝 y}입니다. */
    interface Scene {
        /** 점에서 이 방향으로 움직일 대상을 찾아 상태를 적습니다. */
        int find(float x, float y, int deltaX, int deltaY, long[] state);

        /** 대상을 옮기고 상태를 적습니다. */
        int move(long target, int deltaX, int deltaY, long[] state);
    }

    private final long[] state = new long[7];
    /** 아직 대상을 찾지 못한 동작이 시작한 점 */
    private float startX;
    private float startY;
    private boolean isStarting;
    private int pendingX;
    private int pendingY;

    /** 이 점에서 새 동작을 시작합니다. 대상은 처음 움직인 방향을 보고 다음에 그릴 때 찾습니다. */
    synchronized void start(float x, float y) {
        startX = x;
        startY = y;
        isStarting = true;
        pendingX = 0;
        pendingY = 0;
    }

    /** 시작했지만 아직 움직이지 않아 방향을 모르는지 여부입니다. */
    synchronized boolean isStill() {
        return isStarting && pendingX == 0 && pendingY == 0;
    }

    /** 움직일 대상을 아직 찾는 중인지 여부입니다. */
    synchronized boolean isFinding() {
        return isStarting && (pendingX != 0 || pendingY != 0);
    }

    /** 다음에 그릴 자리와 끝 {x, y, 시작 x, 시작 y, 끝 x, 끝 y}입니다. 아직 그리지 않은 이동량도 더한 값입니다. */
    synchronized int[] position() {
        return new int[] {
            (int) state[1] + pendingX,
            (int) state[2] + pendingY,
            (int) state[3],
            (int) state[4],
            (int) state[5],
            (int) state[6],
        };
    }

    /** 다음에 그릴 때 더 옮깁니다. 옮길 것이 생겼으면 true입니다. */
    synchronized boolean scrollBy(int deltaX, int deltaY) {
        int beforeX = pendingX;
        int beforeY = pendingY;
        pendingX += deltaX;
        pendingY += deltaY;
        if (!isStarting) {
            pendingX = within(pendingX, state[1], state[3], state[5]);
            pendingY = within(pendingY, state[2], state[4], state[6]);
        }
        return pendingX != beforeX || pendingY != beforeY;
    }

    private static int within(int delta, long at, long start, long end) {
        return (int) (Math.max(start, Math.min(at + delta, end)) - at);
    }

    /** 그리기 직전에 render queue에서 대상을 찾아 옮기고, 새로 배치한 문서의 끝을 읽습니다. */
    synchronized int apply(Scene scene) {
        int status = 0;
        if (isFinding()) {
            status = scene.find(startX, startY, pendingX, pendingY, state);
            isStarting = false;
        }
        if (status == 0) status = scene.move(state[0], pendingX, pendingY, state);
        if (!isStarting) {
            pendingX = 0;
            pendingY = 0;
        }
        return status;
    }
}
