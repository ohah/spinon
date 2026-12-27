#import <UIKit/UIKit.h>
#include "lifecycle.h"

static TimerLifecycle lifecycle;

static void Record(NSString *event) {
  NSString *line = [NSString stringWithFormat:@"%d %@\n", NSProcessInfo.processInfo.processIdentifier,
                    event];
  NSString *path = [NSHomeDirectory() stringByAppendingPathComponent:@"Documents/transitions.txt"];
  FILE *stream = std::fopen(path.fileSystemRepresentation, "a");
  if (!stream) std::abort();
  std::fputs(line.UTF8String, stream);
  std::fclose(stream);
}

@interface TimerDelegate : UIResponder <UIApplicationDelegate>
@property(strong, nonatomic) UIWindow *window;
@end

@implementation TimerDelegate {
  dispatch_queue_t _worker;
  CADisplayLink *_link;
  uint64_t _epoch;
  int _index;
  BOOL _active;
}

- (void)schedule:(uint64_t)epoch index:(int)index {
  if (!_active || _epoch != epoch) return;
  _index = index;
  _link = [CADisplayLink displayLinkWithTarget:self selector:@selector(tick:)];
  [_link addToRunLoop:NSRunLoop.mainRunLoop forMode:NSRunLoopCommonModes];
}

- (void)tick:(CADisplayLink *)sender {
  if (sender != _link || !_active) return;
  const uint64_t epoch = _epoch;
  const int index = _index;
  const uint64_t time = (uint64_t)(sender.timestamp * 1e9);
  const uint64_t age = (uint64_t)(MAX(0.0, CACurrentMediaTime() - sender.timestamp) * 1e6);
  const int status = lifecycle.Submit(epoch, time, age);
  if (status == 1 || status == -5) return;
  [sender invalidate];
  _link = nil;
  dispatch_async(_worker, ^{
    const bool ok = status == 0 && lifecycle.Verify(index);
    Record([NSString stringWithFormat:@"frame %llu %d %llu %llu %s",
        epoch, index, time, age, ok ? "ok" : "failed"]);
    if (ok && index == 1) dispatch_async(dispatch_get_main_queue(), ^{
      [self schedule:epoch index:2];
    });
  });
}

- (void)record:(NSString *)event active:(BOOL)active {
  _active = active;
  if (active) ++_epoch;
  else {
    [_link invalidate];
    _link = nil;
  }
  const uint64_t epoch = _epoch;
  dispatch_async(_worker, ^{
    NSString *result = [NSString stringWithUTF8String:lifecycle.Step(active)];
    Record([NSString stringWithFormat:@"%@ %@", event, result]);
    if ([result hasPrefix:@"resumed-"]) dispatch_async(dispatch_get_main_queue(), ^{
      [self schedule:epoch index:1];
    });
  });
}

- (BOOL)application:(UIApplication *)app didFinishLaunchingWithOptions:(NSDictionary *)options {
  _worker = dispatch_queue_create("dev.spinon.j02.worker", DISPATCH_QUEUE_SERIAL);
  self.window = [[UIWindow alloc] initWithFrame:UIScreen.mainScreen.bounds];
  self.window.rootViewController = [[UIViewController alloc] init];
  self.window.rootViewController.view.backgroundColor = UIColor.systemBackgroundColor;
  [self.window makeKeyAndVisible];
  [self record:@"launch" active:YES];
  return YES;
}

- (void)applicationDidEnterBackground:(UIApplication *)app {
  [self record:@"background" active:NO];
}

- (void)applicationWillEnterForeground:(UIApplication *)app {
  [self record:@"foreground" active:YES];
}
@end

int main(int argc, char **argv) {
  @autoreleasepool {
    return UIApplicationMain(argc, argv, nil, NSStringFromClass(TimerDelegate.class));
  }
}
