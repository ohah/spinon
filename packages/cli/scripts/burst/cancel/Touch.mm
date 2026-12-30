// 시뮬레이터 전용 시험 앱의 진입점이다. 시험할 뷰의 실제 메서드는 그대로 포함한다.
#define main SpinonOriginalEntryPoint
#include "../../../native/ios.mm"
#undef main

#if !TARGET_OS_SIMULATOR || !defined(SPINON_CLI_PREVIEW) || !defined(SPINON_CLI_FRAME_PROBE) || defined(SPINON_OTA_PREVIEW)
#error "시뮬레이터 개발 앱에서만 취소 입력을 검사합니다"
#endif

// UIKit이 취소를 전달한 뒤 정상 종료와 같은 상태로 메서드를 호출할 때만 사용한다.
@interface CompletedTap : UITapGestureRecognizer
@end
@implementation CompletedTap
- (UIGestureRecognizerState)state { return UIGestureRecognizerStateEnded; }
@end

#include "../ios-pending/PendingView.inc"

@interface CancelTestView : SpinonView
@end
@implementation CancelTestView {
  NSMutableArray<NSString *> *_events;
  BOOL _repeated;
}

- (instancetype)initWithFrame:(CGRect)frame {
  if ((self = [super initWithFrame:frame])) {
    _events = [NSMutableArray new];
    UILongPressGestureRecognizer *hold = [[UILongPressGestureRecognizer alloc]
        initWithTarget:self action:@selector(hold:)];
    hold.minimumPressDuration = 0.12;
    hold.delaysTouchesBegan = NO;
    hold.cancelsTouchesInView = YES;
    [self addGestureRecognizer:hold];
    [self record:@"start"];
  }
  return self;
}

- (void)record:(NSString *)name {
  if (_events.count > 32) return;
  [_events addObject:_events.count == 32 ? @"overflow" : name];
  NSDictionary *entry = @{
    @"pid": @(NSProcessInfo.processInfo.processIdentifier).stringValue,
    @"events": [_events copy],
  };
  NSString *file = [NSTemporaryDirectory() stringByAppendingPathComponent:@"spinon-cancel.json"];
  // 메인 스레드에서 제스처를 처리하는 동안 파일을 쓰지 않는다.
  dispatch_async(dispatch_get_main_queue(), ^{
    NSData *data = [NSJSONSerialization dataWithJSONObject:entry options:0 error:nil];
    [data writeToFile:file atomically:YES];
  });
}

- (void)touchesBegan:(NSSet<UITouch *> *)touches withEvent:(UIEvent *)event {
  [super touchesBegan:touches withEvent:event];
  [self record:touches.count == 1 && event.allTouches.count == 1 ? @"began" : @"multiple"];
}

- (void)touchesCancelled:(NSSet<UITouch *> *)touches withEvent:(UIEvent *)event {
  [super touchesCancelled:touches withEvent:event];
  [self record:touches.count == 1 ? @"cancelled" : @"multiple"];
  CompletedTap *late = [CompletedTap new];
  [super tap:late];
  [self record:@"late"];
  [super tap:late];
  [self record:@"late"];
}

- (void)hold:(UILongPressGestureRecognizer *)gesture {
  if (gesture.state == UIGestureRecognizerStateBegan) [self record:@"hold"];
  if (gesture.state == UIGestureRecognizerStateEnded) [self record:@"lift"];
}

- (void)tap:(UITapGestureRecognizer *)gesture {
  [super tap:gesture];
  [self record:gesture.state == UIGestureRecognizerStateEnded ? @"tap" : @"unexpected"];
  if (!_repeated) {
    _repeated = YES;
    [super tap:gesture];
    [self record:@"duplicate"];
  }
}
@end

@interface CancelTestApp : UIResponder <UIApplicationDelegate>
@property(strong, nonatomic) UIWindow *window;
@end
@implementation CancelTestApp
- (BOOL)application:(UIApplication *)app didFinishLaunchingWithOptions:(NSDictionary *)options {
  self.window = [[UIWindow alloc] initWithFrame:UIScreen.mainScreen.bounds];
  self.window.rootViewController = [UIViewController new];
  UIView *root = self.window.rootViewController.view;
  NSString *suite = NSProcessInfo.processInfo.environment[@"SPINON_S08_PENDING"];
  SpinonView *view = [@[@"queue", @"cancel"] containsObject:suite]
      ? [[PendingTestView alloc] initWithSuite:suite]
      : [[CancelTestView alloc] initWithFrame:CGRectZero];
  view.translatesAutoresizingMaskIntoConstraints = NO;
  [root addSubview:view];
  UILayoutGuide *safe = root.safeAreaLayoutGuide;
  [NSLayoutConstraint activateConstraints:@[
    [view.topAnchor constraintEqualToAnchor:safe.topAnchor],
    [view.bottomAnchor constraintEqualToAnchor:safe.bottomAnchor],
    [view.leadingAnchor constraintEqualToAnchor:safe.leadingAnchor],
    [view.trailingAnchor constraintEqualToAnchor:safe.trailingAnchor]
  ]];
  [self.window makeKeyAndVisible];
  return YES;
}
@end

int main(int argc, char **argv) {
  @autoreleasepool { return UIApplicationMain(argc, argv, nil, @"CancelTestApp"); }
}
