package dev.spinon.bootstrap;

import android.app.Activity;
import android.graphics.Color;
import android.os.Build;
import android.util.Log;
import android.view.Gravity;
import android.widget.TextView;

import java.nio.charset.StandardCharsets;

/** C11.4 Root HTML fit-content(calc()) 동일 세션 복구를 실행하는 opt-in fixture adapter입니다. */
public final class C114FitContentCalcRecoveryFixture {
    private static final String TAG = "SpinonBootstrap";

    private C114FitContentCalcRecoveryFixture() {}

    private static native byte[] nativeVerifyC114FitContentCalcRecovery();

    public static void show(Activity activity) {
        TextView status = new TextView(activity);
        status.setText("C11.4 Root HTML fit-content(calc()) 복구 확인 중…");
        status.setTextColor(Color.WHITE);
        status.setTextSize(18f);
        status.setGravity(Gravity.CENTER);
        status.setPadding(24, 24, 24, 24);
        status.setBackgroundColor(Color.rgb(14, 24, 40));
        activity.setContentView(status);
        if (!BuildConfig.DEBUG) {
            status.setText("C11.4 fixture-test는 디버그 빌드에서 실행해야 합니다.");
            Log.e(TAG, "SPINON_C114_FIT_CONTENT_CALC_RECOVERY status=disabled");
            return;
        }
        Thread worker = new Thread(() -> {
            byte[] bytes = nativeVerifyC114FitContentCalcRecovery();
            String report = bytes == null ? "native fixture 응답이 비었습니다"
                    : new String(bytes, StandardCharsets.UTF_8);
            boolean passed = report.contains("status=0")
                    && report.contains("root_html_fit_content_calc_recovery=pass")
                    && report.contains("scenes=14")
                    && report.contains("candidate_scenes=7")
                    && report.contains("same_runtime_session=1");
            Log.i(TAG, "SPINON_C114_FIT_CONTENT_CALC_RECOVERY status="
                    + (passed ? "pass " : "fail ") + report);
            activity.runOnUiThread(() -> {
                if (!activity.isFinishing() && !activity.isDestroyed()) {
                    String visibleReport = passed
                            ? "PASS\n\n신규 7개 장면과 기존 회귀 7개를 같은 RuntimeSession에서 확인했습니다.\n"
                                    + "잘못된 revision을 거부한 뒤 새 revision으로 복구했습니다.\n"
                                    + "전체 geometry는 Logcat 로그에 기록했습니다."
                            : "FAIL\n\n" + report;
                    status.setText(visibleReport);
                }
            });
        }, "spinon-c114-fit-content-calc-fixture");
        worker.setDaemon(true);
        worker.start();
    }
}
