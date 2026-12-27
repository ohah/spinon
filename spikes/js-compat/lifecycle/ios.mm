#import <UIKit/UIKit.h>
#include "lifecycle.h"

@interface TimerDelegate : UIResponder <UIApplicationDelegate>
@property(strong, nonatomic) UIWindow *window;
@end

@implementation TimerDelegate {
  dispatch_queue_t _worker;
}

- (void)record:(NSString *)event active:(BOOL)active {
  dispatch_async(_worker, ^{
    static TimerLifecycle lifecycle;
    NSString *line = [NSString stringWithFormat:@"%d %@ %s\n", NSProcessInfo.processInfo.processIdentifier,
                      event, lifecycle.Step(active)];
    NSString *path = [NSHomeDirectory() stringByAppendingPathComponent:@"Documents/transitions.txt"];
    FILE *stream = std::fopen(path.fileSystemRepresentation, "a");
    if (!stream) std::abort();
    std::fputs(line.UTF8String, stream);
    std::fclose(stream);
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
