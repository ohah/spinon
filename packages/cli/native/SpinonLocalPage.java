package dev.spinon.counter;

import android.content.Context;
import android.view.View;
import android.webkit.WebResourceRequest;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.FrameLayout;
import android.widget.TextView;

// 제목과 본문은 Rust가 텍스트로 이스케이프한다. 브라우저의 서브트리는 별도 동작을 제공하지 않는다.
final class SpinonLocalPage extends FrameLayout {
    private WebView browser;
    private String shown;

    SpinonLocalPage(Context context) {
        super(context);
        setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_YES);
    }

    void update(String html, String label, boolean active) {
        if (!html.equals(shown)) {
            dispose();
            shown = html;
            try {
                browser = new WebView(getContext());
                browser.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS);
                browser.setFocusable(false);
                browser.setVerticalScrollBarEnabled(false);
                browser.setHorizontalScrollBarEnabled(false);
                browser.getSettings().setAllowFileAccess(false);
                browser.getSettings().setAllowContentAccess(false);
                browser.getSettings().setBlockNetworkLoads(true);
                browser.getSettings().setJavaScriptEnabled(false);
                browser.getSettings().setDomStorageEnabled(false);
                browser.setWebViewClient(new WebViewClient() {
                    @Override public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
                        return true;
                    }
                });
                addView(browser, new LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT));
                browser.loadDataWithBaseURL(null, html, "text/html", "UTF-8", null);
            } catch (RuntimeException unavailable) {
                // 시스템 WebView 공급자가 없을 때 일반 화면과 다른 입력은 유지한다.
                dispose();
                shown = html;
                TextView fallback = new TextView(getContext());
                fallback.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
                fallback.setText("안내문을 표시할 수 없습니다");
                addView(fallback);
            }
        }
        setContentDescription(browser == null ? "안내문을 표시할 수 없습니다" : label);
        active(active);
    }

    void active(boolean visible) {
        setVisibility(visible ? VISIBLE : INVISIBLE);
        if (browser == null) return;
        if (visible) browser.onResume();
        else browser.onPause();
    }

    @Override public void addChildrenForAccessibility(java.util.ArrayList<View> children) {
        // 중요하지 않은 뷰도 포함하는 조회에서 내부 WebView의 가상 텍스트가 중복되지 않게 한다.
    }

    @Override public boolean onRequestSendAccessibilityEvent(View child,
            android.view.accessibility.AccessibilityEvent event) {
        return false;
    }

    @Override public boolean onInterceptTouchEvent(android.view.MotionEvent event) {
        return true;
    }

    @Override public boolean onTouchEvent(android.view.MotionEvent event) {
        return true;
    }

    void dispose() {
        removeAllViews();
        if (browser != null) {
            browser.stopLoading();
            browser.destroy();
            browser = null;
        }
        shown = null;
    }
}
