#import <UIKit/UIKit.h>
#import <QuartzCore/CAMetalLayer.h>
#include <memory>
#include "block.h"

@interface TestView : UIView
@end
@implementation TestView
+ (Class)layerClass { return CAMetalLayer.class; }
@end

@interface Delegate : UIResponder <UIApplicationDelegate>
@property(nonatomic, strong) UIWindow *window;
@end
@implementation Delegate
- (BOOL)application:(UIApplication *)app didFinishLaunchingWithOptions:(NSDictionary *)options {
  int scale = [[[NSUserDefaults standardUserDefaults] stringForKey:@"scale"] intValue];
  int fontCase = (int)[[NSUserDefaults standardUserDefaults] integerForKey:@"fontCase"];
  if (scale != 1 && scale != 2) return NO;
  self.window = [[UIWindow alloc] initWithFrame:UIScreen.mainScreen.bounds];
  self.window.rootViewController = [UIViewController new];
  [self.window makeKeyAndVisible];
  auto view = [[TestView alloc] initWithFrame:CGRectMake(0, 80, 320, 240)];
  [self.window.rootViewController.view addSubview:view];
  view.contentScaleFactor = scale;
  CAMetalLayer *layer = (CAMetalLayer *)view.layer;
  layer.drawableSize = CGSizeMake(320 * scale, 240 * scale);
  layer.framebufferOnly = NO;
  dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED, 0), ^{
    auto fixture = std::make_unique<Block>();
    auto *b = fixture.get();
    __block int result = -1;
    if (b->record("host", b->host ? 0 : -1)) {
      dispatch_sync(dispatch_get_main_queue(), ^{
        result = spinon_runtime_gpu_host_prepare_uikit_surface(
          b->host, (__bridge void *)view, 3, b->buf, sizeof(b->buf));
      });
      if (b->record("prepare", result) && b->record("attach", spinon_runtime_gpu_host_create_uikit(
              b->host, 320 * scale, 240 * scale, b->buf, sizeof(b->buf)))) {
        dispatch_sync(dispatch_get_main_queue(), ^{
          result = spinon_runtime_gpu_host_configure_uikit_surface(b->host, b->buf, sizeof(b->buf));
        });
        if (b->record("configure", result) && b->render(scale, fontCase)) b->trace += "ok\n";
        b->record("detach", spinon_runtime_gpu_host_destroy_renderer(b->host, b->buf, sizeof(b->buf)));
      }
    }
    b->trace += "done\n";
    NSData *bytes = [NSData dataWithBytes:b->trace.data() length:b->trace.size()];
    [bytes writeToFile:[NSTemporaryDirectory() stringByAppendingPathComponent:@"block.txt"] atomically:YES];
  });
  return YES;
}
@end

int main(int argc, char **argv) {
  @autoreleasepool { return UIApplicationMain(argc, argv, nil, NSStringFromClass(Delegate.class)); }
}
