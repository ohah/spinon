package dev.spinon.counter;

import android.app.Activity;
import android.graphics.Bitmap;
import android.os.Bundle;
import android.os.Handler;
import android.os.HandlerThread;
import android.view.*;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.concurrent.*;

public class SpinonActivity extends Activity implements SurfaceHolder.Callback {
    static { System.loadLibrary("counter"); }
    private static native long create(int scale);
    private static native String attach(long ptr, Surface surface);
    private static native String detach(long ptr);
    private static native void release(long ptr);

    private final ExecutorService worker = Executors.newSingleThreadExecutor();
    private final StringBuffer callbacks = new StringBuffer();
    private int scale, count;
    private long host;

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        scale = getIntent().getIntExtra("scale", 0);
        if (scale != 1 && scale != 2) { finish(); return; }
        callbacks.append("create ");
        SurfaceView view = new SurfaceView(this);
        view.getHolder().setFixedSize(320 * scale, 240 * scale);
        view.getHolder().addCallback(this);
        setContentView(view);
    }
    private void save(String name, String text) {
        try (FileOutputStream out = openFileOutput(name + ".txt", MODE_PRIVATE)) {
            String data = "pid " + android.os.Process.myPid() + "\nevents " + callbacks.toString().trim() +
                    "\n" + text + "done\n";
            out.write(data.getBytes(StandardCharsets.UTF_8));
        } catch (IOException e) { throw new UncheckedIOException(e); }
    }
    @Override protected void onResume() { super.onResume(); callbacks.append("resume "); }
    @Override protected void onPause() { callbacks.append("pause "); super.onPause(); }
    @Override public void surfaceCreated(SurfaceHolder holder) { callbacks.append("surfaceCreated "); }

    @Override public void surfaceChanged(SurfaceHolder holder, int format, int w, int h) {
        if (w != 320 * scale || h != 240 * scale) return;
        callbacks.append("surfaceChanged ");
        String name = "stage" + count++;
        Surface surface = holder.getSurface();
        worker.execute(() -> {
            if (host == 0) host = create(scale);
            String log = attach(host, surface);
            if (log == null || !log.endsWith("ok\n")) { save(name, "failure\n" + log); return; }
            Bitmap pixels = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888);
            HandlerThread receiver = new HandlerThread("life-readback");
            receiver.start();
            CompletableFuture<Integer> copied = new CompletableFuture<>();
            int result = -1;
            try {
                PixelCopy.request(surface, pixels, copied::complete, new Handler(receiver.getLooper()));
                result = copied.get(5, TimeUnit.SECONDS);
            } catch (InterruptedException e) {
                Thread.currentThread().interrupt();
            } catch (ExecutionException | TimeoutException | IllegalArgumentException e) {
                result = -2;
            } finally { receiver.quitSafely(); }
            if (result == PixelCopy.SUCCESS) {
                try (FileOutputStream out = openFileOutput(name + ".png", MODE_PRIVATE)) {
                    if (!pixels.compress(Bitmap.CompressFormat.PNG, 100, out)) throw new IOException();
                } catch (IOException e) { throw new UncheckedIOException(e); }
            }
            save(name, log + "pixelCopy " + result + " " + pixels.getColorSpace() + "\n");
        });
    }

    @Override public void surfaceDestroyed(SurfaceHolder holder) {
        callbacks.append("surfaceDestroyed ");
        Future<?> drained = worker.submit(() -> {
            if (host != 0) save("away", detach(host));
        });
        boolean interrupted = false;
        for (;;) {
            try { drained.get(); break; }
            catch (ExecutionException e) { throw new IllegalStateException(e.getCause()); }
            catch (InterruptedException e) { interrupted = true; }
        }
        if (interrupted) Thread.currentThread().interrupt();
    }
    @Override public void onDestroy() {
        super.onDestroy();
        worker.execute(() -> { if (host != 0) { detach(host); release(host); host = 0; } });
        worker.shutdown();
    }
}
