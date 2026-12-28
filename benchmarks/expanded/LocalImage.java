package dev.spinon.bench.lynx;

import android.content.Context;
import android.graphics.BitmapFactory;
import android.util.Base64;
import android.widget.ImageView;
import com.lynx.tasm.behavior.Behavior;
import com.lynx.tasm.behavior.LynxContext;
import com.lynx.tasm.behavior.LynxProp;
import com.lynx.tasm.behavior.ui.LynxUI;

// 이 비교 앱은 번들에 포함된 작은 PNG만 사용한다.
public final class LocalImage extends LynxUI<ImageView> {
    private static final String PREFIX = "data:image/png;base64,";

    public LocalImage(LynxContext context) {
        super(context);
    }

    @Override protected ImageView createView(Context context) {
        return new ImageView(context);
    }

    @LynxProp(name="src")
    public void setSource(String source) {
        if (source == null || !source.startsWith(PREFIX) || source.length() > 16384) {
            mView.setImageDrawable(null);
            return;
        }
        byte[] png = Base64.decode(source.substring(PREFIX.length()), Base64.DEFAULT);
        mView.setImageBitmap(BitmapFactory.decodeByteArray(png,0,png.length));
    }

    public static Behavior behavior() {
        return new Behavior("image") {
            @Override public LynxUI<ImageView> createUI(LynxContext context) {
                return new LocalImage(context);
            }
        };
    }
}
