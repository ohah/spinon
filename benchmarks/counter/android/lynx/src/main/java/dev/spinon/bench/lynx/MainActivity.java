package dev.spinon.bench.lynx;

import android.app.Activity;
import android.os.Build;
import android.os.Bundle;
import android.view.WindowInsets;
import android.widget.FrameLayout;
import com.lynx.tasm.LynxEnv;
import com.lynx.tasm.LynxView;
import com.lynx.tasm.LynxViewBuilder;
import com.lynx.tasm.TemplateData;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;

public final class MainActivity extends Activity {
    private LynxView counter;

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        LynxEnv.inst().init(getApplication(), null, null, null);
        FrameLayout page = new FrameLayout(this);
        page.setBackgroundColor(0xffffffff);
        if (Build.VERSION.SDK_INT >= 30) {
            page.setOnApplyWindowInsetsListener((v, insets) -> {
                android.graphics.Insets area = insets.getInsets(
                    WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
                v.setPadding(area.left, area.top, area.right, area.bottom);
                return insets;
            });
        }
        counter = new LynxViewBuilder().build(this);
        page.addView(counter);
        setContentView(page);
        try (InputStream input = getAssets().open("main.lynx.bundle")) {
            ByteArrayOutputStream bytes = new ByteArrayOutputStream();
            byte[] buffer = new byte[8192];
            for (int n; (n = input.read(buffer)) != -1;) bytes.write(buffer, 0, n);
            counter.renderTemplate(bytes.toByteArray(), (TemplateData) null);
        } catch (IOException error) {
            throw new IllegalStateException("카운터 번들을 읽을 수 없습니다.", error);
        }
    }

    @Override protected void onDestroy() {
        if (counter != null) counter.destroy();
        super.onDestroy();
    }
}
