package dev.spinon.bootstrap;

import android.app.Activity;
import android.graphics.Color;
import android.os.Build;
import android.util.Log;
import android.view.Gravity;
import android.widget.TextView;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;

/** C11.4 Root HTML fit-content(calc()) 동일 세션 복구를 실행하는 opt-in fixture adapter입니다. */
public final class C114FitContentCalcRecoveryFixture {
    private static final String TAG = "SpinonBootstrap";

    private C114FitContentCalcRecoveryFixture() {}

    private static native byte[] nativeVerifyC114FitContentCalcRecovery();

    public static void show(Activity activity) {
        if (activity.getIntent().getBooleanExtra(
                "spinon_c114_root_html_minmax_calc_render", false)) {
            showMinmaxCalcRootHtml(activity);
            return;
        }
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
                    && report.contains("same_runtime_session=1")
                    && report.contains("root_html_minmax_calc_minimum=pass scenes=4 same_runtime_session=1");
            logRecoveryReport(passed, report);
            activity.runOnUiThread(() -> {
                if (!activity.isFinishing() && !activity.isDestroyed()) {
                    String visibleReport = passed
                            ? "PASS\n\nfit-content(calc()) 14개 장면과 minmax(calc()) 4개 장면을 확인했습니다.\n"
                                    + "두 경로 모두 잘못된 revision을 거부하고 같은 RuntimeSession에서 복구했습니다.\n"
                                    + "전체 geometry는 Logcat 로그에 기록했습니다."
                            : "FAIL\n\n" + report;
                    status.setText(visibleReport);
                }
            });
        }, "spinon-c114-fit-content-calc-fixture");
        worker.setDaemon(true);
        worker.start();
    }

    private static void logRecoveryReport(boolean passed, String report) {
        int chunkSize = 600;
        int chunkCount = 0;
        for (int start = 0; start < report.length();) {
            start = logChunkEnd(report, start, chunkSize);
            chunkCount++;
        }
        chunkCount = Math.max(1, chunkCount);
        int start = 0;
        for (int part = 0; part < chunkCount; part++) {
            int end = logChunkEnd(report, start, chunkSize);
            Log.i(TAG, "SPINON_C114_FIT_CONTENT_CALC_RECOVERY status="
                    + (passed ? "pass" : "fail")
                    + " part=" + (part + 1) + "/" + chunkCount
                    + " report=" + report.substring(start, end));
            start = end;
        }
    }

    private static int logChunkEnd(String report, int start, int chunkSize) {
        int end = start + Math.min(chunkSize, report.length() - start);
        if (end < report.length() && Character.isHighSurrogate(report.charAt(end - 1))) {
            return end - 1;
        }
        return end;
    }

    private static void showMinmaxCalcRootHtml(Activity activity) {
        if (!BuildConfig.DEBUG) {
            TextView status = new TextView(activity);
            status.setText("C11.4 fixture-test는 디버그 빌드에서 실행해야 합니다.");
            status.setTextColor(Color.WHITE);
            status.setGravity(Gravity.CENTER);
            activity.setContentView(status);
            Log.e(TAG, "SPINON_C114_ROOT_HTML_MINMAX_CALC_RENDER status=disabled");
            return;
        }
        try {
            String html = readAsset(activity, "root-html-grid-minmax-calc-minimum-runtime.html");
            Log.i(TAG, "SPINON_C114_ROOT_HTML_MINMAX_CALC_SOURCE asset="
                    + "root-html-grid-minmax-calc-minimum-runtime.html bytes="
                    + html.getBytes(StandardCharsets.UTF_8).length
                    + " sha256=" + sha256Hex(html));
            C0410RuntimeGpuDemo runtime = new C0410RuntimeGpuDemo(
                    activity, 0, false, false, 0, true);
            runtime.setRootHtmlApplicationSources(html, "void 0;");
            activity.setContentView(runtime);
        } catch (IOException error) {
            TextView status = new TextView(activity);
            status.setText("C11.4 Root HTML fixture를 읽지 못했습니다.");
            status.setTextColor(Color.WHITE);
            status.setGravity(Gravity.CENTER);
            activity.setContentView(status);
            Log.e(TAG, "SPINON_C114_ROOT_HTML_MINMAX_CALC_RENDER status=asset-error", error);
        }
    }

    private static String readAsset(Activity activity, String name) throws IOException {
        try (InputStream input = activity.getAssets().open(name);
                ByteArrayOutputStream output = new ByteArrayOutputStream()) {
            byte[] buffer = new byte[4096];
            int count;
            while ((count = input.read(buffer)) != -1) output.write(buffer, 0, count);
            return output.toString(StandardCharsets.UTF_8.name());
        }
    }

    private static String sha256Hex(String value) {
        try {
            byte[] digest = MessageDigest.getInstance("SHA-256")
                    .digest(value.getBytes(StandardCharsets.UTF_8));
            StringBuilder result = new StringBuilder(digest.length * 2);
            for (byte item : digest) result.append(String.format("%02x", item & 0xff));
            return result.toString();
        } catch (NoSuchAlgorithmException error) {
            throw new IllegalStateException("SHA-256이 없습니다.", error);
        }
    }
}
