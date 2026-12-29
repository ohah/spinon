package dev.spinon.counter;

// Android OS 없이도 UI 스레드의 입력 순서와 시각 경계를 검사한다.
public final class TapQueueTest {
    private static void check(boolean value) {
        if (!value) throw new AssertionError();
    }

    private static void expect(SpinonPendingTaps queue, int index, long now) {
        var tap = queue.take(9, now);
        check(tap != null && tap.x == index && tap.y == -index && tap.revision == index);
    }

    private static boolean submit(SpinonPendingTaps queue, float x, float y, long rev, long now) {
        queue.recordAttempt();
        return queue.push(x, y, rev, now);
    }

    public static void main(String[] args) {
        var queue = new SpinonPendingTaps();
        check(queue.isEmpty() && queue.take(1, 0) == null);
        check(!submit(queue, 1, -1, 0, 0));
        for (int i = 1; i <= 3; ++i) check(submit(queue, i, -i, i, 100));
        check(!submit(queue, 4, -4, 4, 599));
        check(!submit(queue, 4, -4, 4, 600));
        check(queue.take(0, 600) == null);
        for (int i = 1; i <= 3; ++i) expect(queue, i, 600);
        check(queue.isEmpty());

        for (int i = 1; i <= 3; ++i) check(submit(queue, i, -i, i, 700));
        check(submit(queue, 4, -4, 4, 1201));
        expect(queue, 4, 1202);
        check(queue.isEmpty());

        for (int i = 1; i <= 3; ++i) check(submit(queue, i, -i, i, 1300 + i));
        check(submit(queue, 4, -4, 4, 1802));
        check(!submit(queue, 5, -5, 5, 1802));
        for (int i = 2; i <= 4; ++i) expect(queue, i, 1802);

        check(submit(queue, 1, -1, 1, 2000));
        check(queue.take(9, 2501) == null);
        check(submit(queue, 1, -1, 7, 2600));
        check(submit(queue, 2, -2, 8, 2610));
        check(queue.take(7, 2620) == null);
        check(queue.isEmpty());
        check(submit(queue, 3, -3, 3, 2700));
        queue.clear();
        check(queue.isEmpty() && queue.take(9, 2701) == null);
        // 직행과 보류, 거절, 순번 불일치, 취소와 만료를 중복 집계하지 않는다.
        queue.recordAttempt();
        queue.recordDirect();
        queue.recordAttempt();
        queue.recordUnavailable();
        check(queue.counters().equals("{\"attempts\":21,\"direct\":1,\"unavailable\":2," +
                "\"queued\":15,\"full\":3,\"expired\":5,\"stale\":2,\"cleared\":1," +
                "\"taken\":7,\"depth\":0,\"peak\":3}"));
        var open = new SpinonPendingTaps();
        open.recordAttempt();
        check(open.push(1, 2, 3, 1000));
        String pending = open.counters();
        check(pending.contains("\"depth\":1,\"peak\":1"));
        check(open.counters().equals(pending));
        check(open.take(4, 1501) == null);
        check(open.counters().contains("\"expired\":1"));
        check(open.counters().contains("\"depth\":0,\"peak\":1"));
        System.out.println("만료·용량·순번·취소·좌표 검사 통과");
    }
}
