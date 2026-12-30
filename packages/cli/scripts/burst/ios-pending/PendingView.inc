// Touch.mm 안에서만 포함한다. 앱의 상태를 읽고 UIKit 콜백과 시험용 재전달을 구별한다.
@interface SpinonView (PendingSample)
- (NSArray *)pendingSample;
@end
@implementation SpinonView (PendingSample)
- (NSArray *)pendingSample {
  const auto c = _waiting.counters();
  return @[@(_shownRevision), @(_downRevision), @(_down != 0), @(c.depth), @(c.attempts),
           @(c.queued), @(c.cleared), @(c.unavailable)];
}
@end

@interface PendingTestView : SpinonView
- (instancetype)initWithSuite:(NSString *)suite;
@end

@implementation PendingTestView {
  NSMutableArray *_log;
  BOOL _repeat;
  NSUInteger _taps;
}

- (instancetype)initWithSuite:(NSString *)suite {
  if ((self = [super initWithFrame:CGRectZero])) {
    _log = [NSMutableArray new];
    _repeat = [suite isEqualToString:@"queue"];
    if (!_repeat) {
      UILongPressGestureRecognizer *hold = [[UILongPressGestureRecognizer alloc]
          initWithTarget:self action:@selector(hold:)];
      hold.minimumPressDuration = 0.10;
      hold.delaysTouchesBegan = NO;
      hold.cancelsTouchesInView = YES;
      [self addGestureRecognizer:hold];
    }
    [self record:@"start" before:[self pendingSample]];
  }
  return self;
}

- (void)record:(NSString *)name before:(NSArray *)before {
  if (_log.count > 48) return;
  [_log addObject:@[_log.count == 48 ? @"overflow" : name, before, [self pendingSample]]];
  NSDictionary *value = @{
    @"pid": @(NSProcessInfo.processInfo.processIdentifier).stringValue,
    @"events": [_log copy],
  };
  NSString *file = [NSTemporaryDirectory() stringByAppendingPathComponent:@"spinon-pending.json"];
  dispatch_async(dispatch_get_main_queue(), ^{
    NSData *data = [NSJSONSerialization dataWithJSONObject:value options:0 error:nil];
    [data writeToFile:file atomically:YES];
  });
}

- (void)touchesBegan:(NSSet<UITouch *> *)touches withEvent:(UIEvent *)event {
  NSArray *before = [self pendingSample];
  [super touchesBegan:touches withEvent:event];
  [self record:touches.count == 1 && event.allTouches.count == 1 ? @"began" : @"multiple" before:before];
}

- (void)tap:(UITapGestureRecognizer *)gesture {
  NSArray *before = [self pendingSample];
  [super tap:gesture];
  [self record:gesture.state == UIGestureRecognizerStateEnded ? @"tap" : @"unexpected" before:before];
  ++_taps;
  if (_repeat && _taps >= 4 && _taps <= 6) {
    before = [self pendingSample];
    [super tap:gesture];
    [self record:@"duplicate" before:before];
  }
}

- (void)hold:(UILongPressGestureRecognizer *)gesture {
  if (gesture.state == UIGestureRecognizerStateBegan) [self record:@"hold" before:[self pendingSample]];
  if (gesture.state == UIGestureRecognizerStateEnded) [self record:@"lift" before:[self pendingSample]];
}

- (void)pan:(UIPanGestureRecognizer *)gesture {
  NSArray *before = [self pendingSample];
  [super pan:gesture];
  if (gesture.state == UIGestureRecognizerStateBegan) [self record:@"pan" before:before];
  if (gesture.state == UIGestureRecognizerStateEnded) [self record:@"release" before:before];
}

- (void)touchesCancelled:(NSSet<UITouch *> *)touches withEvent:(UIEvent *)event {
  NSArray *before = [self pendingSample];
  [super touchesCancelled:touches withEvent:event];
  [self record:touches.count == 1 ? @"cancelled" : @"multiple" before:before];
  CompletedTap *late = [CompletedTap new];
  for (int i = 0; i < 2; ++i) {
    before = [self pendingSample];
    [super tap:late];
    [self record:@"late" before:before];
  }
}
@end
