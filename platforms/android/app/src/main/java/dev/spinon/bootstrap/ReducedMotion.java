package dev.spinon.bootstrap;

import android.content.ContentResolver;
import android.database.ContentObserver;
import android.os.Handler;
import android.provider.Settings;

/** 접근성 설정의 "애니메이션 삭제"를 읽습니다. CSS의 prefers-reduced-motion입니다. */
final class ReducedMotion extends ContentObserver {
    private final ContentResolver resolver;
    private final Runnable changed;

    private ReducedMotion(ContentResolver resolver, Handler handler, Runnable changed) {
        super(handler);
        this.resolver = resolver;
        this.changed = changed;
    }

    static boolean isOn(ContentResolver resolver) {
        return Settings.Global.getFloat(resolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1) == 0;
    }

    /** 설정이 바뀔 때마다 changed를 부릅니다. 다 쓰면 stop을 부릅니다. */
    static ReducedMotion watch(ContentResolver resolver, Handler handler, Runnable changed) {
        ReducedMotion motion = new ReducedMotion(resolver, handler, changed);
        resolver.registerContentObserver(
                Settings.Global.getUriFor(Settings.Global.ANIMATOR_DURATION_SCALE), false, motion);
        return motion;
    }

    void stop() {
        resolver.unregisterContentObserver(this);
    }

    @Override
    public void onChange(boolean isSelfChange) {
        changed.run();
    }
}
