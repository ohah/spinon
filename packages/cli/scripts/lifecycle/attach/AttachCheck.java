package dev.spinon.attach;

import android.app.Activity;
import android.app.Instrumentation;
import android.content.Intent;
import android.os.Bundle;
import android.os.Handler;
import android.os.SystemClock;
import android.view.SurfaceHolder;
import android.view.View;
import java.lang.reflect.Field;
import java.lang.reflect.Method;
import java.util.Map;
import java.util.concurrent.Callable;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.FutureTask;
import java.util.concurrent.TimeUnit;
import org.json.JSONArray;
import org.json.JSONObject;

// 전용 시험 APK에서만 앱과 같은 프로세스로 실행한다. 실제 기기 권한과 파일을 요청하지 않는다.
public final class AttachCheck extends Instrumentation {
    private Activity screen;
    private SurfaceHolder holder;
    private SurfaceHolder.Callback callback;
    private final JSONArray steps = new JSONArray();
    private String path;
    private int width, height;

    @Override public void onCreate(Bundle arguments) {
        super.onCreate(arguments);
        path = arguments.getString("path");
        start();
    }

    private <T> T ui(Callable<T> action) throws Exception {
        FutureTask<T> task = new FutureTask<>(action);
        runOnMainSync(task);
        return task.get(10, TimeUnit.SECONDS);
    }

    private Field field(String name) throws Exception {
        Field f = screen.getClass().getDeclaredField(name);
        f.setAccessible(true);
        return f;
    }

    private Object value(String name) throws Exception { return field(name).get(screen); }

    private Map<?,?> elements() throws Exception { return (Map<?,?>) value("elements"); }

    private View button() throws Exception {
        for (Object candidate : elements().values()) {
            View v = (View) candidate;
            if ("android.widget.Button".contentEquals(v.getAccessibilityClassName())) return v;
        }
        return null;
    }

    private void sample(String step) throws Exception {
        View v = button();
        JSONObject row = new JSONObject().put("step",step)
                .put("active",value("resumed")).put("valid",holder.getSurface().isValid())
                .put("epoch",value("epoch")).put("revision",value("shownRevision"))
                .put("attached",value("surfaceAttached")).put("frames",value("activeFrames"))
                .put("ready",value("ready")).put("elements",elements().size())
                .put("filePending",value("filePending")).put("file",value("fileResult") != null)
                .put("camera",value("cameraResult"));
        if (v != null) {
            row.put("name",v.getContentDescription().toString());
            for (Map.Entry<?,?> e : elements().entrySet()) {
                if (e.getValue() == v) row.put("node",e.getKey());
            }
        }
        steps.put(row);
    }

    // 대기 중인 렌더 작업과 그 메인 응답, 거기서 예약한 후속 작업까지 비운다.
    private void settle(String step) throws Exception {
        Handler render = ui(() -> (Handler) value("render"));
        for (int n = 0; n < 4; n++) {
            CountDownLatch done = new CountDownLatch(1);
            ui(() -> render.post(done::countDown));
            if (!done.await(10,TimeUnit.SECONDS)) throw new AssertionError("렌더 대기");
            waitForIdleSync();
        }
        ui(() -> { sample(step); return null; });
    }

    private void press(String step) throws Exception {
        ui(() -> {
            View v = button();
            if (v == null || v.getWidth() <= 0 || !v.isEnabled() || !v.performClick())
                throw new AssertionError("버튼 동작");
            return null;
        });
        SystemClock.sleep(300);
        settle(step);
    }

    private void reply() throws Exception {
        field("filePending").setBoolean(screen,true);
        Method file = screen.getClass().getDeclaredMethod("onActivityResult",int.class,int.class,Intent.class);
        file.setAccessible(true);
        file.invoke(screen,value("FILE_REQUEST"),Activity.RESULT_CANCELED,null);
        field("cameraPending").setBoolean(screen,true);
        screen.onRequestPermissionsResult((int)value("CAMERA_REQUEST"),new String[0],new int[0]);
    }

    private void change(int w) {
        callback.surfaceChanged(holder,android.graphics.PixelFormat.OPAQUE,w,height);
    }

    @Override public void onStart() {
        Bundle result = new Bundle();
        try {
            Intent intent = new Intent().setClassName(getTargetContext().getPackageName(),
                    "dev.spinon.counter.SpinonActivity").addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
            screen = startActivitySync(intent);
            callback = (SurfaceHolder.Callback)screen;
            holder = ui(() -> (SurfaceHolder)value("holder"));
            for (int i=0; i<240 && !ui(() -> button()!=null && button().getWidth()>0); ++i)
                SystemClock.sleep(50);
            settle("start");
            press("pressed");
            ui(() -> {
                width = holder.getSurfaceFrame().width();
                height = holder.getSurfaceFrame().height();
                callback.surfaceDestroyed(holder);
                if (!"late".equals(path)) reply();
                sample("detached");
                callback.surfaceCreated(holder);
                if ("superseded".equals(path)) change(width);
                change("normal".equals(path) || "destroyed".equals(path) ? width : 0);
                if ("late".equals(path)) reply();
                if ("destroyed".equals(path)) callback.surfaceDestroyed(holder);
                sample("requested");
                return null;
            });
            settle("settled");
            ui(() -> {
                if ("destroyed".equals(path)) callback.surfaceCreated(holder);
                change(width);
                return null;
            });
            settle("recovered");
            ui(() -> { change(width); sample("changing"); return null; });
            settle("rebound");
            press("fresh");
            result.putInt("pid",android.os.Process.myPid());
            result.putString("steps",new JSONObject().put("path",path).put("width",width)
                    .put("height",height).put("steps",steps).toString());
            finish(Activity.RESULT_OK,result);
        } catch (Throwable t) {
            result.putString("failure",android.util.Log.getStackTraceString(t));
            result.putString("partial",steps.toString());
            finish(Activity.RESULT_CANCELED,result);
        }
    }
}
