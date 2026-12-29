package dev.spinon.counter;

import java.util.ArrayDeque;

// 메인 스레드 전용. 휴대전화의 절전 시간을 뺀 단조 시계로 탭 완료부터 500ms를 센다.
final class SpinonPendingTaps {
    private static final int CAPACITY = 3;
    private static final long MAX_AGE_MS = 500;
    private final ArrayDeque<Tap> queue = new ArrayDeque<>(CAPACITY);

    static final class Tap {
        final float x, y;
        final long revision, ended;

        Tap(float x, float y, long revision, long ended) {
            this.x = x;
            this.y = y;
            this.revision = revision;
            this.ended = ended;
        }
    }

    void clear() { queue.clear(); }
    boolean isEmpty() { return queue.isEmpty(); }

    private void expire(long now) {
        while (!queue.isEmpty() && now - queue.getFirst().ended > MAX_AGE_MS) {
            queue.removeFirst();
        }
    }

    boolean push(float x, float y, long revision, long now) {
        expire(now);
        if (revision == 0 || queue.size() == CAPACITY) return false;
        queue.addLast(new Tap(x, y, revision, now));
        return true;
    }

    Tap take(long shown, long now) {
        if (shown == 0) return null;
        expire(now);
        while (!queue.isEmpty()) {
            Tap tap = queue.removeFirst();
            if (tap.revision < shown) return tap;
        }
        return null;
    }
}
