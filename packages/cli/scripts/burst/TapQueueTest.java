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

    public static void main(String[] args) {
        var queue = new SpinonPendingTaps();
        check(queue.isEmpty() && queue.take(1, 0) == null);
        check(!queue.push(1, -1, 0, 0));
        for (int i = 1; i <= 3; ++i) check(queue.push(i, -i, i, 100));
        check(!queue.push(4, -4, 4, 599));
        check(!queue.push(4, -4, 4, 600));
        check(queue.take(0, 600) == null);
        for (int i = 1; i <= 3; ++i) expect(queue, i, 600);
        check(queue.isEmpty());

        for (int i = 1; i <= 3; ++i) check(queue.push(i, -i, i, 700));
        check(queue.push(4, -4, 4, 1201));
        expect(queue, 4, 1202);
        check(queue.isEmpty());

        for (int i = 1; i <= 3; ++i) check(queue.push(i, -i, i, 1300 + i));
        check(queue.push(4, -4, 4, 1802));
        check(!queue.push(5, -5, 5, 1802));
        for (int i = 2; i <= 4; ++i) expect(queue, i, 1802);

        check(queue.push(1, -1, 1, 2000));
        check(queue.take(9, 2501) == null);
        check(queue.push(1, -1, 7, 2600));
        check(queue.push(2, -2, 8, 2610));
        check(queue.take(7, 2620) == null);
        check(queue.isEmpty());
        check(queue.push(3, -3, 3, 2700));
        queue.clear();
        check(queue.isEmpty() && queue.take(9, 2701) == null);
        System.out.println("만료·용량·순번·취소·좌표 검사 통과");
    }
}
