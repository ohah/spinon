#import <QuartzCore/CAMetalLayer.h>
#import <UIKit/UIKit.h>
#include <memory>
#include "app.h"

@interface SpinonView : UIView
@end

@implementation SpinonView {
  dispatch_queue_t _render;
  std::unique_ptr<AppHost> _app;
  BOOL _attached;
  BOOL _ready;
  NSUInteger _epoch;
  NSUInteger _down;
  CGSize _size;
  CGFloat _scale;
  BOOL _dark;
}

+ (Class)layerClass { return CAMetalLayer.class; }

- (instancetype)initWithFrame:(CGRect)frame {
  self = [super initWithFrame:frame];
  if (!self) return nil;
  _render = dispatch_queue_create("dev.spinon.render", DISPATCH_QUEUE_SERIAL);
  [self addGestureRecognizer:[[UITapGestureRecognizer alloc] initWithTarget:self action:@selector(tap:)]];
  return self;
}

- (void)finish:(NSUInteger)epoch success:(BOOL)ok {
  NSLog(@"SpinonDocument %@ %s", ok ? @"표시" : @"실패", _app->report);
  dispatch_async(dispatch_get_main_queue(), ^{
    if (self->_epoch == epoch) self->_ready = ok;
  });
}

- (void)layoutSubviews {
  [super layoutSubviews];
  CGFloat scale = self.window.screen.scale;
  CGSize size = self.bounds.size;
  BOOL dark = self.traitCollection.userInterfaceStyle == UIUserInterfaceStyleDark;
  if (scale <= 0 || size.width <= 0 || size.height <= 0) return;
  if (CGSizeEqualToSize(size, _size) && scale == _scale && dark == _dark) return;
  _size = size;
  _scale = scale;
  _dark = dark;
  _ready = NO;
  self.contentScaleFactor = scale;
  NSUInteger epoch = ++_epoch;
  int w = lround(size.width * scale), h = lround(size.height * scale);
  dispatch_async(_render, ^{
    if (!self->_app) self->_app = std::make_unique<AppHost>();
    auto *a = self->_app.get();
    __block BOOL ok = a->host != nullptr;
    if (ok && !self->_attached) {
      dispatch_sync(dispatch_get_main_queue(), ^{
        ok = !spinon_runtime_gpu_host_prepare_uikit_surface(a->host, (__bridge void *)self,
                                                             3, a->report, sizeof(a->report));
      });
      if (ok) ok = !spinon_runtime_gpu_host_create_uikit(a->host, w, h, a->report, sizeof(a->report));
      if (ok) {
        dispatch_sync(dispatch_get_main_queue(), ^{
          ok = !spinon_runtime_gpu_host_configure_uikit_surface(a->host, a->report, sizeof(a->report));
        });
      }
      self->_attached = ok;
    } else if (ok) {
      dispatch_sync(dispatch_get_main_queue(), ^{
        ok = !spinon_runtime_gpu_host_resize(a->host, w, h, a->report, sizeof(a->report));
      });
    }
    [self finish:epoch success:ok && a->layout(w, h, scale, dark)];
  });
}

- (void)touchesBegan:(NSSet<UITouch *> *)touches withEvent:(UIEvent *)event {
  _down = _ready ? _epoch : 0;
  [super touchesBegan:touches withEvent:event];
}

- (void)tap:(UITapGestureRecognizer *)gesture {
  if (!_ready || _down != _epoch || gesture.state != UIGestureRecognizerStateEnded) return;
  CGPoint p = [gesture locationInView:self];
  CGFloat scale = _scale;
  _ready = NO;
  NSUInteger epoch = ++_epoch;
  dispatch_async(_render, ^{
    [self finish:epoch success:self->_app->tap(p.x * scale, p.y * scale)];
  });
}
@end

@interface SpinonDelegate : UIResponder <UIApplicationDelegate>
@property(strong, nonatomic) UIWindow *window;
@end

@implementation SpinonDelegate
- (BOOL)application:(UIApplication *)app didFinishLaunchingWithOptions:(NSDictionary *)options {
  self.window = [[UIWindow alloc] initWithFrame:UIScreen.mainScreen.bounds];
  self.window.rootViewController = [UIViewController new];
  UIView *root = self.window.rootViewController.view;
  SpinonView *view = [[SpinonView alloc] initWithFrame:CGRectZero];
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
  @autoreleasepool { return UIApplicationMain(argc, argv, nil, @"SpinonDelegate"); }
}
