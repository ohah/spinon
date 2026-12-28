// 같은 UIKit 뷰와 GPU·V8 연결을 쓰고 시험 대리자에서만 이전 객체를 보관한다.
#define main SpinonProductMain
#include "../../native/ios.mm"
#undef main

@interface ActivationDelegate : SpinonDelegate
@end

@implementation ActivationDelegate {
  SpinonView *_view;
  SpinonAction *_oldButton, *_oldLink, *_current;
  NSMutableArray *_records;
  NSUInteger _phase;
  CFTimeInterval _next;
#ifdef SPINON_TEST_LATE_ACTION
  BOOL (^_savedPress)(void);
  SpinonAction *_beforeQueue;
#endif
}

- (BOOL)application:(UIApplication *)app didFinishLaunchingWithOptions:(NSDictionary *)options {
  if (![super application:app didFinishLaunchingWithOptions:options]) return NO;
  _view = (SpinonView *)self.window.rootViewController.view.subviews.firstObject;
  _records = [NSMutableArray array];
  [NSTimer scheduledTimerWithTimeInterval:.05 target:self selector:@selector(check:)
                                userInfo:nil repeats:YES];
  return YES;
}

- (void)check:(NSTimer *)timer {
  if (CACurrentMediaTime() < _next || UIApplication.sharedApplication.applicationState != UIApplicationStateActive) return;
  NSMutableDictionary<NSString *,SpinonAction *> *items = [NSMutableDictionary dictionary];
  NSString *count = nil;
  for (SpinonAction *action in _view.accessibilityElements) {
    if (![action isKindOfClass:SpinonAction.class] || !action.accessibilityLabel.length) continue;
    NSString *label = action.accessibilityLabel;
    if ([label hasPrefix:@"누계 "]) count = label;
    items[label] = action;
  }
  if (!count || !items[@"비활성"]) return;
  if (!_oldButton) {
    if (!items[@"이전 버튼"] || !items[@"이전 링크"]) return;
    _oldButton = items[@"이전 버튼"];
    _oldLink = items[@"이전 링크"];
#ifdef SPINON_TEST_LATE_ACTION
    _savedPress = [_oldButton.press copy];
#endif
    return;
  }
  SpinonAction *button = items[@"새 버튼"], *link = items[@"새 링크"];
  if (!button || !link || items[@"이전 버튼"] || items[@"이전 링크"]) return;
  if (_phase == 0) {
    if (!CGRectEqualToRect(_oldButton.accessibilityFrameInContainerSpace,button.accessibilityFrameInContainerSpace) ||
        !CGRectEqualToRect(_oldLink.accessibilityFrameInContainerSpace,link.accessibilityFrameInContainerSpace)) return;
  }
#ifdef SPINON_TEST_LATE_ACTION
  if (_phase == 0 && !_beforeQueue) {
    if (!_savedPress) return;
    [_records addObject:@{@"saved":@(_savedPress()),@"count":count}];
    // 접수 이후 렌더 큐에 도착한 오래된 요청과 같은 불일치를 주입한다.
    _beforeQueue = button;
    CGRect box = button.accessibilityFrameInContainerSpace;
    [_view press:CGPointMake(CGRectGetMidX(box),CGRectGetMidY(box)) revision:UINT64_MAX touch:NO];
    _next = CACurrentMediaTime() + .45;
    return;
  }
  if (_phase == 0 && _beforeQueue == button) return;
#endif
  if (_phase == 6) {
    [_records addObject:@{@"count":count}];
    NSURL *dir = [NSFileManager.defaultManager URLsForDirectory:NSDocumentDirectory
                                                     inDomains:NSUserDomainMask].firstObject;
    NSData *json = [NSJSONSerialization dataWithJSONObject:_records options:0 error:nil];
    [json writeToURL:[dir URLByAppendingPathComponent:@"activation.json"] atomically:YES];
    [timer invalidate];
    return;
  }
  // 바뀐 장면의 새 객체를 누른 후 같은 객체를 한 번 더 호출한다.
  if (_phase == 3) _current = button;
  BOOL linkFirst = [NSProcessInfo.processInfo.arguments containsObject:@"link-first"];
  SpinonAction *action = @[linkFirst ? _oldLink : _oldButton, linkFirst ? _oldButton : _oldLink,
                           items[@"비활성"],button,_current ?: button,link][_phase];
  BOOL result = [action accessibilityActivate];
  [_records addObject:@{@"count":count,@"name":action.accessibilityLabel,@"accepted":@(result)}];
  ++_phase;
  _next = CACurrentMediaTime() + .45;
}
@end

int main(int argc, char **argv) {
  @autoreleasepool { return UIApplicationMain(argc,argv,nil,@"ActivationDelegate"); }
}
