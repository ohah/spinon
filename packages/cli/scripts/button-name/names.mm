// 같은 앱의 UIKit 접근성 요소에서 역할과 실행 결과를 읽는다.
#define main SpinonProductMain
#include "../../native/ios.mm"
#undef main

@interface NamesDelegate : SpinonDelegate
@end

@implementation NamesDelegate {
  SpinonView *_view;
  SpinonAction *_saved;
  NSMutableArray *_records;
}

- (BOOL)application:(UIApplication *)app didFinishLaunchingWithOptions:(NSDictionary *)options {
  if (![super application:app didFinishLaunchingWithOptions:options]) return NO;
  _view = (SpinonView *)self.window.rootViewController.view.subviews.firstObject;
  _records = [NSMutableArray array];
  [NSTimer scheduledTimerWithTimeInterval:.08 target:self selector:@selector(check:)
                                userInfo:nil repeats:YES];
  return YES;
}

- (void)check:(NSTimer *)timer {
  if (UIApplication.sharedApplication.applicationState != UIApplicationStateActive) return;
  NSUInteger phase = _records.count;
  NSString *line = [NSString stringWithFormat:@"단계 %lu 호출 ", (unsigned long)phase];
  NSString *label = nil;
  SpinonAction *button = nil;
  NSMutableArray *names = [NSMutableArray array];
  for (SpinonAction *item in _view.accessibilityElements) {
    if (![item isKindOfClass:SpinonAction.class]) continue;
    if ([item.accessibilityLabel hasPrefix:line]) label = item.accessibilityLabel;
    if (!(item.accessibilityTraits & UIAccessibilityTraitButton)) continue;
    button = item;
    BOOL active = item.isAccessibilityElement && !(item.accessibilityTraits & UIAccessibilityTraitNotEnabled)
      && !CGRectIsEmpty(item.accessibilityFrameInContainerSpace) && item.press != nil;
    [names addObject:active ? (item.accessibilityLabel ?: @"") : @"비활성"];
  }
  if (!label) return;
  if (phase == 0) _saved = button;
  NSMutableDictionary *row = [@{@"label":label,@"names":names} mutableCopy];
  if (phase < 3) row[@"accepted"] = @([_saved accessibilityActivate]);
  [_records addObject:row];
  if (phase == 6 || (phase == 0 && ![row[@"accepted"] boolValue])) {
    NSURL *dir = [NSFileManager.defaultManager URLsForDirectory:NSDocumentDirectory
                                                     inDomains:NSUserDomainMask].firstObject;
    NSData *json = [NSJSONSerialization dataWithJSONObject:_records options:0 error:nil];
    [json writeToURL:[dir URLByAppendingPathComponent:@"activation.json"] atomically:YES];
    [timer invalidate];
  }
}
@end

int main(int argc, char **argv) {
  @autoreleasepool { return UIApplicationMain(argc,argv,nil,@"NamesDelegate"); }
}
