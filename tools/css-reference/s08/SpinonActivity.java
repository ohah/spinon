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
    private static native String release(long ptr);
    private static native long draw(Surface surface, int scale, int fontCase);
    private final ExecutorService worker = Executors.newSingleThreadExecutor();
    private Future<?> drawing;
    private SurfaceView view;
    private int scale;
    private int fontCase;

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        scale = getIntent().getIntExtra("scale", 0);
        fontCase = getIntent().getIntExtra("fontCase", 0);
        if (scale != 1 && scale != 2) { finish(); return; }
        view = new SurfaceView(this);
        view.getHolder().setFixedSize(320 * scale, 240 * scale);
        view.getHolder().addCallback(this);
        setContentView(view);
    }
    private void save(String text) {
        try (FileOutputStream out = openFileOutput("block.txt", MODE_PRIVATE)) {
            out.write((text + "done\n").getBytes(StandardCharsets.UTF_8));
        } catch (IOException e) { throw new UncheckedIOException(e); }
    }
    @Override public void surfaceCreated(SurfaceHolder holder) {}
    @Override public void surfaceChanged(SurfaceHolder holder, int format, int w, int h) {
        if (w != 320 * scale || h != 240 * scale || drawing != null) return;
        drawing = worker.submit(() -> {
            Bitmap pixels = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888);
            HandlerThread receiver = new HandlerThread("block-readback");
            receiver.start();
            CompletableFuture<Integer> copied = new CompletableFuture<>();
            long ptr = draw(holder.getSurface(), scale, fontCase);
            int result = -1;
            String log;
            try {
                if (ptr != 0) {
                    PixelCopy.request(holder.getSurface(), pixels, copied::complete, new Handler(receiver.getLooper()));
                    result = copied.get(5, TimeUnit.SECONDS);
                }
            } catch (InterruptedException e) {
                Thread.currentThread().interrupt();
            } catch (ExecutionException | TimeoutException | IllegalArgumentException e) {
                result = -2;
            } finally {
                receiver.quitSafely();
                log = release(ptr);
            }
            if (result == PixelCopy.SUCCESS) {
                try (FileOutputStream out = openFileOutput("block.png", MODE_PRIVATE)) {
                    if (!pixels.compress(Bitmap.CompressFormat.PNG, 100, out)) throw new IOException();
                } catch (IOException e) { throw new UncheckedIOException(e); }
            }
            save(log + "pixelCopy " + result + " " + pixels.getColorSpace() + "\n");
        });
    }
    @Override public void surfaceDestroyed(SurfaceHolder holder) {
        if (drawing != null) {
            try { drawing.get(); }
            catch (ExecutionException e) { throw new IllegalStateException(e.getCause()); }
            catch (InterruptedException e) { Thread.currentThread().interrupt(); }
        }
    }
    @Override public void onDestroy() { worker.shutdown(); super.onDestroy(); }
}
