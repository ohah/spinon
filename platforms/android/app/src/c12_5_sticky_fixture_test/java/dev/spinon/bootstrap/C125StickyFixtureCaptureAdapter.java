package dev.spinon.bootstrap;

import android.app.Activity;
import android.os.Handler;
import android.util.Log;
import android.view.SurfaceView;

import java.io.File;
import java.util.List;
import java.util.concurrent.ExecutorService;
import java.util.function.BooleanSupplier;
import java.util.function.Consumer;

/** C12.5 고정 sticky 색상 표본을 Android SurfaceView PixelCopy로 검사합니다. */
final class C125StickyFixtureCaptureAdapter {
    private static final String TAG = "SpinonBootstrap";
    private static final int VIEWPORT_WIDTH = 360;
    private static final int VIEWPORT_HEIGHT = 260;
    private static final List<SurfaceViewPixelCapture.Sample> SAMPLES = List.of(
            new SurfaceViewPixelCapture.Sample("section-at-content-edge", 200, 78),
            new SurfaceViewPixelCapture.Sample("section-after", 240, 100));

    private static final List<SurfaceViewPixelCapture.Sample> DESCENDANTS = List.of(
            new SurfaceViewPixelCapture.Sample("sticky-grandchild", 52, 100),
            new SurfaceViewPixelCapture.Sample("sticky-parent", 200, 100));

    private static final List<SurfaceViewPixelCapture.Sample> SIBLINGS = List.of(
            new SurfaceViewPixelCapture.Sample("sticky-second", 52, 100),
            new SurfaceViewPixelCapture.Sample("sticky-second-child", 52, 109));

    private static final List<SurfaceViewPixelCapture.Sample> BOTTOM = List.of(
            new SurfaceViewPixelCapture.Sample("bottom-grandchild", 52, 184),
            new SurfaceViewPixelCapture.Sample("bottom-sticky", 200, 190));

    private static final List<SurfaceViewPixelCapture.Sample> LEFT = List.of(
            new SurfaceViewPixelCapture.Sample("left-grandchild", 96, 130),
            new SurfaceViewPixelCapture.Sample("left-sticky", 120, 130));
    private static final List<SurfaceViewPixelCapture.Sample> RIGHT = List.of(
            new SurfaceViewPixelCapture.Sample("right-grandchild", 221, 130),
            new SurfaceViewPixelCapture.Sample("right-sticky", 245, 130));

    private static final List<SurfaceViewPixelCapture.Sample> NESTED = List.of(
            new SurfaceViewPixelCapture.Sample("nested-grandchild", 151, 124),
            new SurfaceViewPixelCapture.Sample("nested-sticky", 151, 141));

    private static final List<SurfaceViewPixelCapture.Sample> SCROLLER = List.of(
            new SurfaceViewPixelCapture.Sample("scroller-grandchild", 52, 124),
            new SurfaceViewPixelCapture.Sample("scroller-sibling", 52, 145));

    private static final List<SurfaceViewPixelCapture.Sample> INNER = List.of(
            new SurfaceViewPixelCapture.Sample("inner-mark", 52, 115),
            new SurfaceViewPixelCapture.Sample("inner-grandchild", 52, 129));

    private static final List<SurfaceViewPixelCapture.Sample> MULTI = List.of(
            new SurfaceViewPixelCapture.Sample("multi-grandchild", 85, 100),
            new SurfaceViewPixelCapture.Sample("multi-sticky", 119, 102));
    private static final List<SurfaceViewPixelCapture.Sample> PERCENT = List.of(
            new SurfaceViewPixelCapture.Sample("percent-grandchild", 141, 126),
            new SurfaceViewPixelCapture.Sample("percent-sticky", 173, 129));
    private static final List<SurfaceViewPixelCapture.Sample> EDGES = List.of(
            new SurfaceViewPixelCapture.Sample("edges-border", 39, 100),
            new SurfaceViewPixelCapture.Sample("edges-grandchild", 107, 106));
    private static final List<SurfaceViewPixelCapture.Sample> NEGATIVE = List.of(
            new SurfaceViewPixelCapture.Sample("negative-grandchild", 32, 82),
            new SurfaceViewPixelCapture.Sample("negative-sticky", 50, 85));

    private C125StickyFixtureCaptureAdapter() {}

    static void request(
            SurfaceView surfaceView,
            Activity activity,
            int width,
            int height,
            String runId,
            boolean descendants,
            boolean siblings,
            boolean bottom,
            boolean left,
            boolean right,
            boolean nested,
            boolean scroller,
            boolean inner,
            boolean multi,
            boolean percent,
            boolean negative,
            boolean edges,
            String drawReport,
            long generation,
            long presentationSequence,
            Handler mainHandler,
            ExecutorService runtimeQueue,
            BooleanSupplier sourceIsCurrent,
            Consumer<String> status
    ) {
        List<SurfaceViewPixelCapture.Sample> samples = edges ? EDGES : negative ? NEGATIVE : percent ? PERCENT : multi ? MULTI : inner ? INNER : scroller ? SCROLLER : nested ? NESTED : right ? RIGHT : left ? LEFT
                : bottom ? BOTTOM : siblings ? SIBLINGS : descendants ? DESCENDANTS : SAMPLES;
        String boxes = inner ? "19" : (edges || negative || percent || multi || bottom) ? "17" : siblings ? "18" : (descendants || left || right || nested || scroller) ? "16" : "13";
        String revision = (edges || negative || percent || multi || inner) ? "26" : (scroller || nested) ? "22" : (left || right) ? "15" : siblings ? "16" : (descendants || bottom) ? "13" : "5";
        String offset = negative ? "312,192" : (edges || percent || multi) ? "241,163" : inner ? "0,96;36,30" : scroller ? "0,96;36,10" : right ? "140,0" : left ? "112,0" : (siblings || bottom || nested) ? "0,96" : descendants ? "0,160" : "0,212";
        String drawGeneration = field(drawReport, "generation=");
        String scrollRevision = field(drawReport, "scroll_state_revision=");
        String reportedSurface = field(drawReport, "surface_texture=");
        double scaleX = width / (double) VIEWPORT_WIDTH;
        double scaleY = height / (double) VIEWPORT_HEIGHT;
        if (!boxes.equals(field(drawReport, "boxes="))
                || !(VIEWPORT_WIDTH + "x" + VIEWPORT_HEIGHT)
                        .equals(field(drawReport, "viewport_css_px="))
                || !revision.equals(scrollRevision)
                || !drawReport.contains("scroll_offsets=[0,0;0,0;0,0;" + offset + "]")
                || !reportedSurface.equals(width + "x" + height)
                || !isUnsignedInteger(drawGeneration) || width <= 0 || height <= 0
                || Math.abs(scaleX - scaleY) > 0.01) {
            Log.e(TAG, "SPINON_C125_PIXELCOPY status=error run_id=" + runId
                    + " stage=draw-identity boxes=" + field(drawReport, "boxes=")
                    + " surface=" + reportedSurface + " expected_surface=" + width + "x" + height
                    + " viewport=360x260 scroll_revision=" + scrollRevision);
            status.accept("실패 · C12.5 PixelCopy draw snapshot identity 불일치");
            return;
        }
        File output = new File(
                new File(activity.getCacheDir(), "c125-sticky-surface-pixels"),
                "surface-" + runId + ".png");
        Log.i(TAG, "SPINON_C125_PIXELCOPY_BEGIN run_id=" + runId
                + " pid=" + android.os.Process.myPid() + " surface_generation=" + generation
                + " presentation_sequence=" + presentationSequence + " draw_generation="
                + drawGeneration + " boxes=" + boxes + " scroll_state_revision=" + scrollRevision
                + " viewport=360x260 surface=" + width + "x" + height
                + " scale_x=" + scaleX + " scale_y=" + scaleY + " samples=" + samples.size());
        SurfaceViewPixelCapture.requestForCssViewport(surfaceView, width, height,
                VIEWPORT_WIDTH, VIEWPORT_HEIGHT, 0, 0, "runtime-c12-5-sticky", runId,
                output, samples, mainHandler, runtimeQueue, sourceIsCurrent,
                result -> {
                    if (!sourceIsCurrent.getAsBoolean()) {
                        boolean artifactDeleted = result.error.isEmpty() && output.delete();
                        Log.e(TAG, "SPINON_C125_PIXELCOPY status=error run_id=" + runId
                                + " stage=stale-callback artifact_deleted=" + artifactDeleted);
                        return;
                    }
                    if (!result.error.isEmpty()) {
                        Log.e(TAG, "SPINON_C125_PIXELCOPY status=error run_id=" + runId
                                + " attempts=" + result.attempts + " reason=" + result.error);
                        status.accept("실패 · C12.5 PixelCopy · " + result.error);
                        return;
                    }
                    int matched = 0;
                    for (int i = 0; i < Math.min(result.pixels.size(), samples.size()); i++) {
                        SurfaceViewPixelCapture.Pixel pixel = result.pixels.get(i);
                        SurfaceViewPixelCapture.Sample sample = samples.get(i);
                        int[] expected = expectedRgba(sample.id);
                        int expectedX = (int) Math.floor((sample.xCssPx + 0.5) * scaleX);
                        int expectedY = (int) Math.floor((sample.yCssPx + 0.5) * scaleY);
                        boolean coordinateExact = sample.id.equals(pixel.id)
                                && pixel.x == expectedX && pixel.y == expectedY;
                        boolean exact = expected != null && coordinateExact
                                && pixel.red == expected[0] && pixel.green == expected[1]
                                && pixel.blue == expected[2] && pixel.alpha == expected[3];
                        if (exact) matched++;
                        Log.i(TAG, "SPINON_C125_PIXEL run_id=" + runId + " sample=" + pixel.id
                                + " x_px=" + pixel.x + " y_px=" + pixel.y + " rgba="
                                + pixel.red + "," + pixel.green + "," + pixel.blue + ","
                                + pixel.alpha + " expected=" + (expected == null ? "missing"
                                        : expected[0] + "," + expected[1] + "," + expected[2]
                                                + "," + expected[3])
                                + " coordinate_exact=" + coordinateExact + " exact=" + exact);
                    }
                    boolean passed = result.width == width && result.height == height
                            && result.pixels.size() == samples.size() && matched == samples.size();
                    Log.i(TAG, "SPINON_C125_PIXELCOPY_SUMMARY status="
                            + (passed ? "matched" : "mismatch") + " run_id=" + runId
                            + " pid=" + android.os.Process.myPid() + " surface_generation="
                            + generation + " presentation_sequence=" + presentationSequence
                            + " draw_generation=" + drawGeneration + " scroll_state_revision="
                            + scrollRevision + " viewport=360x260 surface=" + result.width + "x"
                            + result.height + " scale_x=" + result.width / 360.0 + " scale_y="
                            + result.height / 260.0 + " expected_samples=" + samples.size()
                            + " observed_samples=" + result.pixels.size() + " matched_samples="
                            + matched + " attempts=" + result.attempts + " sha256="
                            + result.sha256 + " png=" + output.getAbsolutePath());
                    status.accept(passed ? "C12.5 Android PixelCopy 표본 통과 · 2/2"
                            : "실패 · C12.5 Android PixelCopy 표본 불일치");
                });
    }

    private static int[] expectedRgba(String id) {
        if ("section-at-content-edge".equals(id)) return new int[]{245, 245, 245, 255};
        if ("sticky-second".equals(id)) return new int[]{112, 36, 190, 255};
        if ("sticky-second-child".equals(id)) return new int[]{18, 170, 136, 255};
        if ("sticky-grandchild".equals(id) || "bottom-grandchild".equals(id) || "left-grandchild".equals(id) || "right-grandchild".equals(id)
                || "nested-grandchild".equals(id) || "scroller-grandchild".equals(id)
                || "inner-grandchild".equals(id)) return new int[]{51, 85, 221, 255};
        if ("edges-border".equals(id)) return new int[]{98, 52, 182, 255};
        if ("edges-grandchild".equals(id) || "multi-grandchild".equals(id) || "percent-grandchild".equals(id) || "negative-grandchild".equals(id)) return new int[]{51, 85, 221, 255};
        if ("inner-mark".equals(id)) return new int[]{18, 170, 136, 255};
        if ("scroller-sibling".equals(id)) return new int[]{255, 184, 51, 255};
        if ("sticky-parent".equals(id) || "bottom-sticky".equals(id) || "left-sticky".equals(id) || "right-sticky".equals(id)
                || "nested-sticky".equals(id) || "multi-sticky".equals(id) || "percent-sticky".equals(id) || "negative-sticky".equals(id)) return new int[]{219, 51, 68, 255};
        if ("section-after".equals(id)) return new int[]{204, 221, 238, 255};
        return null;
    }

    private static String field(String report, String prefix) {
        int start = report.indexOf(prefix);
        if (start < 0) return "";
        start += prefix.length();
        int end = report.indexOf(' ', start);
        return report.substring(start, end < 0 ? report.length() : end);
    }

    private static boolean isUnsignedInteger(String value) {
        if (value.isEmpty()) return false;
        for (int index = 0; index < value.length(); index++) {
            if (value.charAt(index) < '0' || value.charAt(index) > '9') return false;
        }
        return true;
    }
}
