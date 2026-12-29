package dev.spinon.counter;

import java.util.ArrayDeque;

// 메인 스레드 전용. 휴대전화의 절전 시간을 뺀 단조 시계로 탭 완료부터 500ms를 센다.
final class SpinonPendingTaps {
    private static final int CAPACITY = 3;
    private static final long MAX_AGE_MS = 500;
    private final ArrayDeque<Tap> queue = new ArrayDeque<>(CAPACITY);

    // 이 Activity에서 단일 탭으로 판정된 터치만 센다. 접근성 동작과 JS 통계는 별도다.
    private long attempts, direct, unavailable, queued, full, expired, stale, cleared, taken;
    private int peak;

    void recordAttempt() { attempts++; }
    void recordDirect() { direct++; }
    void recordUnavailable() { unavailable++; }

    String counters() {
        return "{\"attempts\":" + attempts + ",\"direct\":" + direct +
                ",\"unavailable\":" + unavailable + ",\"queued\":" + queued +
                ",\"full\":" + full + ",\"expired\":" + expired +
                ",\"stale\":" + stale + ",\"cleared\":" + cleared +
                ",\"taken\":" + taken + ",\"depth\":" + queue.size() +
                ",\"peak\":" + peak + "}";
    }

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

    void clear() {
        cleared += queue.size();
        queue.clear();
    }
    boolean isEmpty() { return queue.isEmpty(); }

    private void expire(long now) {
        while (!queue.isEmpty() && now - queue.getFirst().ended > MAX_AGE_MS) {
            queue.removeFirst();
            expired++;
        }
    }

    boolean push(float x, float y, long revision, long now) {
        expire(now);
        if (revision == 0) {
            unavailable++;
            return false;
        }
        if (queue.size() == CAPACITY) {
            full++;
            return false;
        }
        queue.addLast(new Tap(x, y, revision, now));
        queued++;
        peak = Math.max(peak, queue.size());
        return true;
    }

    Tap take(long shown, long now) {
        if (shown == 0) return null;
        expire(now);
        while (!queue.isEmpty()) {
            Tap tap = queue.removeFirst();
            if (tap.revision < shown) {
                taken++;
                return tap;
            }
            stale++;
        }
        return null;
    }
}
