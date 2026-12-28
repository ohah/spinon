package dev.spinon.bench.views;

import android.app.Activity;
import android.graphics.Color;
import android.os.Build;
import android.os.Bundle;
import android.view.Gravity;
import android.view.WindowInsets;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;

public final class MainActivity extends Activity {
    private LinearLayout page;
    private TextView counter;
    private int count;

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        page = new LinearLayout(this);
        page.setOrientation(LinearLayout.VERTICAL);
        page.setBackgroundColor(Color.WHITE);
        if (Build.VERSION.SDK_INT >= 30) {
            page.setOnApplyWindowInsetsListener((v, insets) -> {
                android.graphics.Insets area = insets.getInsets(
                    WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
                v.setPadding(area.left, area.top, area.right, area.bottom);
                return insets;
            });
        }
        counter = line("Count 0");
        LinearLayout row = new LinearLayout(this);
        row.addView(button("Add", 1));
        row.addView(button("Remove", -1));
        page.addView(row, px(240), px(48));
        setContentView(page);
    }

    private int px(int dp) {
        return Math.round(dp * getResources().getDisplayMetrics().density);
    }

    private void style(TextView view, String text) {
        view.setLayoutParams(new LinearLayout.LayoutParams(px(120), px(48)));
        view.setText(text);
        view.setTextSize(16);
        view.setTextColor(Color.BLACK);
        view.setPadding(0, 0, 0, 0);
    }

    private TextView line(String name) {
        TextView label = new TextView(this);
        style(label, name);
        label.setGravity(Gravity.CENTER_VERTICAL | Gravity.START);
        page.addView(label);
        return label;
    }

    private Button button(String name, int delta) {
        Button button = new Button(this);
        button.setAllCaps(false);
        button.setBackgroundColor(0xffdbeafe);
        style(button, name);
        button.setOnClickListener(v -> {
            if (count + delta < 0 || count + delta > 3) return;
            count += delta;
            if (delta < 0) page.removeViewAt(page.getChildCount() - 1);
            else line("Item " + count);
            counter.setText("Count " + count);
        });
        return button;
    }
}
