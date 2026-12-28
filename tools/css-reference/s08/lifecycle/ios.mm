#import <UIKit/UIKit.h>
#import <QuartzCore/CAMetalLayer.h>
#include <memory>
#include <unistd.h>
#include "life.h"

@interface LifeView : UIView
@end
@implementation LifeView
+ (Class)layerClass { return CAMetalLayer.class; }
@end

@interface Delegate : UIResponder <UIApplicationDelegate> {
  dispatch_queue_t _render;
  std::unique_ptr<Life> _host;
  LifeView *_surface;
  NSMutableString *_events;
  int _scale;
  int _stage;
}
@property(nonatomic, strong) UIWindow *window;
@end

@implementation Delegate
- (BOOL)application:(UIApplication *)app didFinishLaunchingWithOptions:(NSDictionary *)options {
  _scale = [[[NSUserDefaults standardUserDefaults] stringForKey:@"scale"] intValue];
  if (_scale != 1 && _scale != 2) return NO;
  _render = dispatch_queue_create("dev.spinon.s08",DISPATCH_QUEUE_SERIAL);
  _events = [NSMutableString stringWithString:@"launch"];
  self.window = [[UIWindow alloc] initWithFrame:UIScreen.mainScreen.bounds];
  self.window.rootViewController = [UIViewController new];
  [self.window makeKeyAndVisible];
  return YES;
}

- (void)save:(NSString *)name events:(NSString *)events {
  NSString *text = [NSString stringWithFormat:@"pid %d\nevents %@\n%@done\n",
                     getpid(),events,[NSString stringWithUTF8String:_host->trace.c_str()]];
  [text writeToFile:[NSTemporaryDirectory() stringByAppendingPathComponent:name]
         atomically:YES encoding:NSUTF8StringEncoding error:nil];
}

- (void)applicationDidBecomeActive:(UIApplication *)application {
  [_events appendString:@" active"];
  if (_surface) return;
  auto view = [[LifeView alloc] initWithFrame:CGRectMake(0, 80, 320, 240)];
  _surface = view;
  [self.window.rootViewController.view addSubview:view];
  view.contentScaleFactor = _scale;
  CAMetalLayer *layer = (CAMetalLayer *)view.layer;
  layer.drawableSize = CGSizeMake(320 * _scale,240 * _scale);
  layer.framebufferOnly = NO;
  [_events appendString:@" attach"];
  NSString *events = [_events copy];
  NSString *name = [NSString stringWithFormat:@"stage%d.txt",_stage++];
  dispatch_async(_render, ^{
    if (!self->_host) {
      self->_host = std::make_unique<Life>();
      self->_host->begin(self->_scale);
    }
    auto *b = self->_host.get();
    __block int result = -1;
    if (b->host) {
      dispatch_sync(dispatch_get_main_queue(), ^{
        result = spinon_runtime_gpu_host_prepare_uikit_surface(
          b->host, (__bridge void *)view, 3, b->buf, sizeof(b->buf));
      });
      if (b->record("prepare", result) && b->record("attach", spinon_runtime_gpu_host_create_uikit(
              b->host, 320 * b->scale, 240 * b->scale, b->buf, sizeof(b->buf)))) {
        dispatch_sync(dispatch_get_main_queue(), ^{
          result = spinon_runtime_gpu_host_configure_uikit_surface(b->host, b->buf, sizeof(b->buf));
          if (b->record("configure",result) && b->invalidSize()) result = 0;
          else result = -1;
        });
        if (!result) b->present();
      }
    }
    [self save:name events:events];
  });
}

- (void)applicationWillResignActive:(UIApplication *)application { [_events appendString:@" inactive"]; }
- (void)applicationWillEnterForeground:(UIApplication *)application { [_events appendString:@" foreground"]; }
- (void)applicationDidEnterBackground:(UIApplication *)app {
  if (!_surface) return;
  [_events appendString:@" background detach"];
  LifeView *previous = _surface;
  _surface = nil;
  NSString *events = [_events copy];
  UIBackgroundTaskIdentifier task = [app beginBackgroundTaskWithExpirationHandler:nil];
  dispatch_async(_render, ^{
    self->_host->detach();
    dispatch_sync(dispatch_get_main_queue(), ^{
      [previous removeFromSuperview];
      [self save:@"away.txt" events:events];
      if (task != UIBackgroundTaskInvalid) [app endBackgroundTask:task];
    });
  });
}
@end

int main(int argc, char **argv) {
  @autoreleasepool { return UIApplicationMain(argc, argv, nil, NSStringFromClass(Delegate.class)); }
}
