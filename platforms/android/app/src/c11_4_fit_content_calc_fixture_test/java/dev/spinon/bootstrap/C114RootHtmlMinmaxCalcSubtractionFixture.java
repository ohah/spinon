package dev.spinon.bootstrap;

import android.app.Activity;
import android.graphics.Color;
import android.util.Log;
import android.view.Gravity;
import android.widget.TextView;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;

/** C11.4 minmax(calc()) 뺄셈 Root HTML을 기본 GPU runtime 경로에서 표시합니다. */
public final class C114RootHtmlMinmaxCalcSubtractionFixture {
    private static final String TAG = "SpinonBootstrap";
    private static final String ASSET = "root-html-grid-minmax-calc-subtraction-runtime.html";

    private C114RootHtmlMinmaxCalcSubtractionFixture() {}

    public static void show(Activity activity) {
        if (!BuildConfig.DEBUG) {
            showStatus(activity, "C11.4 fixture-test는 디버그 빌드에서만 실행할 수 있습니다.");
            Log.e(TAG, "SPINON_C114_MINMAX_CALC_SUBTRACTION status=debug-build-required");
            return;
        }
        try {
            byte[] source = readAsset(activity);
            String html = new String(source, java.nio.charset.StandardCharsets.UTF_8);
            Log.i(TAG, "SPINON_C114_MINMAX_CALC_SUBTRACTION_SOURCE asset=" + ASSET
                    + " bytes=" + source.length + " sha256=" + sha256Hex(source));
            C0410RuntimeGpuDemo runtime = new C0410RuntimeGpuDemo(
                    activity, 0, false, false, 0, true);
            runtime.setRootHtmlApplicationSources(html, "void 0;");
            activity.setContentView(runtime);
        } catch (IOException error) {
            showStatus(activity, "C11.4 minmax(calc()) 뺄셈 fixture를 읽지 못했습니다.");
            Log.e(TAG, "SPINON_C114_MINMAX_CALC_SUBTRACTION status=asset-error", error);
        }
    }

    private static void showStatus(Activity activity, String message) {
        TextView status = new TextView(activity);
        status.setText(message);
        status.setTextColor(Color.WHITE);
        status.setGravity(Gravity.CENTER);
        status.setPadding(24, 24, 24, 24);
        status.setBackgroundColor(Color.rgb(14, 24, 40));
        activity.setContentView(status);
    }

    private static byte[] readAsset(Activity activity) throws IOException {
        try (InputStream input = activity.getAssets().open(ASSET);
                ByteArrayOutputStream output = new ByteArrayOutputStream()) {
            byte[] buffer = new byte[4096];
            int count;
            while ((count = input.read(buffer)) != -1) output.write(buffer, 0, count);
            return output.toByteArray();
        }
    }

    private static String sha256Hex(byte[] value) {
        try {
            byte[] digest = MessageDigest.getInstance("SHA-256").digest(value);
            StringBuilder result = new StringBuilder(digest.length * 2);
            for (byte item : digest) result.append(String.format("%02x", item & 0xff));
            return result.toString();
        } catch (NoSuchAlgorithmException error) {
            throw new IllegalStateException("SHA-256을 사용할 수 없습니다.", error);
        }
    }
}
