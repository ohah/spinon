#pragma once
#import <WebKit/WebKit.h>

// 뷰 자체가 접근성 항목 하나다. HTML 문서에는 입력이나 메시지 통로가 없다.
@interface SpinonLocalPage : UIView <WKNavigationDelegate>
@property(nonatomic, copy) NSString *source;
@property(nonatomic, strong) WKWebView *browser;
- (void)dispose;
- (void)display:(NSString *)html label:(NSString *)label;
@end

@implementation SpinonLocalPage
- (void)dispose {
  _browser.navigationDelegate = nil;
  [_browser stopLoading];
  [_browser removeFromSuperview];
  _browser = nil;
  _source = nil;
}

- (void)display:(NSString *)html label:(NSString *)label {
  self.isAccessibilityElement = YES;
  self.accessibilityTraits = UIAccessibilityTraitStaticText;
  self.accessibilityLabel = label;
  if ([_source isEqualToString:html]) return;
  [self dispose];
  _source = [html copy];
  WKWebViewConfiguration *configuration = [WKWebViewConfiguration new];
  configuration.websiteDataStore = WKWebsiteDataStore.nonPersistentDataStore;
  configuration.defaultWebpagePreferences.allowsContentJavaScript = NO;
  configuration.dataDetectorTypes = WKDataDetectorTypeNone;
  _browser = [[WKWebView alloc] initWithFrame:self.bounds configuration:configuration];
  _browser.autoresizingMask = UIViewAutoresizingFlexibleWidth | UIViewAutoresizingFlexibleHeight;
  _browser.navigationDelegate = self;
  _browser.userInteractionEnabled = NO;
  _browser.accessibilityElementsHidden = YES;
  _browser.scrollView.scrollEnabled = NO;
  _browser.scrollView.contentInsetAdjustmentBehavior = UIScrollViewContentInsetAdjustmentNever;
  [self addSubview:_browser];
  [_browser loadHTMLString:html baseURL:nil];
}

- (void)webView:(WKWebView *)view decidePolicyForNavigationAction:(WKNavigationAction *)action
    decisionHandler:(void (^)(WKNavigationActionPolicy))decide {
  BOOL local = view == _browser && action.targetFrame.mainFrame &&
      [action.request.URL.absoluteString isEqualToString:@"about:blank"];
  decide(local ? WKNavigationActionPolicyAllow : WKNavigationActionPolicyCancel);
}
@end
