package dev.spinon.bench.views;

import android.app.Activity;
import android.graphics.BitmapFactory;
import android.graphics.Color;
import android.os.Build;
import android.os.Bundle;
import android.view.Gravity;
import android.view.WindowInsets;
import android.widget.Button;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.TextView;
import java.util.ArrayList;
import java.util.List;

public final class MainActivity extends Activity {
    private LinearLayout page;
    private TextView title;
    private int index = -1;
    private final List<String> items = new ArrayList<>();

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        for (int n = 1; n <= 2000; n++) items.add("Item " + n + (n % 10 == 0 ? " red" : " blue"));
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
        title = line("", 48, 16);
        Button button = new Button(this);
        button.setAllCaps(false);
        button.setText("Next");
        button.setBackgroundColor(0xffdbeafe);
        button.setTextSize(16);
        button.setTextColor(Color.BLACK);
        button.setPadding(0,0,0,0);
        button.setOnClickListener(v -> advance());
        page.addView(button, px(120), px(48));
        ImageView icon = new ImageView(this);
        byte[] png = android.util.Base64.decode("ICON_BYTES", android.util.Base64.DEFAULT);
        icon.setImageBitmap(BitmapFactory.decodeByteArray(png,0,png.length));
        page.addView(icon, px(48), px(48));
        advance();
        setContentView(page);
    }

    private int px(int dp) {
        return Math.round(dp * getResources().getDisplayMetrics().density);
    }

    private TextView line(String value, int height, int size) {
        TextView label = new TextView(this);
        label.setGravity(Gravity.CENTER_VERTICAL | Gravity.START);
        label.setText(value);
        label.setTextSize(size);
        label.setTextColor(Color.BLACK);
        page.addView(label, px(320), px(height));
        return label;
    }

    private void advance() {
        index = (index + 1) % 5;
        while (page.getChildCount() > 3) page.removeViewAt(page.getChildCount()-1);
        if (index == 3) {
            title.setText("Notes");
            for (int i=1; i<=8; i++) line("Chapter "+i+" opens with a small step.",40,14);
            return;
        }
        List<String> rows = items;
        if (index == 2 || index == 4) {
            rows = new ArrayList<>();
            for (String item : items) if (item.contains("red")) rows.add(item);
        }
        int start = index == 1 ? 8 : 0;
        String heading = index == 0 ? "Browse "+rows.size() : index == 1 ? "Page 2" : "Red "+rows.size();
        if (index == 4) {
            int value = 7;
            for (int i=0; i<2000000; i++) value=(value*17+31)%1000003;
            heading="Score "+value;
        }
        title.setText(heading);
        for (int n=start; n<start+8; n++) line(rows.get(n),40,14);
    }
}
