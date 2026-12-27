#import <QuartzCore/CAMetalLayer.h>
#import <UIKit/UIKit.h>
#include <memory>
#include "app.h"
#include <vector>

@interface SpinonAction : UIAccessibilityElement
@property(copy, nonatomic) BOOL (^press)(void);
@end

@implementation SpinonAction
- (BOOL)accessibilityActivate { return self.press && self.press(); }
@end

@interface SpinonView : UIView <UIGestureRecognizerDelegate, UITextFieldDelegate>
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
  BOOL _dragging;
  NSMutableDictionary<NSNumber *,UITextField *> *_fields;
}

+ (Class)layerClass { return CAMetalLayer.class; }

- (instancetype)initWithFrame:(CGRect)frame {
  self = [super initWithFrame:frame];
  if (!self) return nil;
  _render = dispatch_queue_create("dev.spinon.render", DISPATCH_QUEUE_SERIAL);
  _fields = [NSMutableDictionary dictionary];
  self.clipsToBounds = YES;
  self.isAccessibilityElement = NO;
  UITapGestureRecognizer *tap = [[UITapGestureRecognizer alloc] initWithTarget:self action:@selector(tap:)];
  UIPanGestureRecognizer *pan = [[UIPanGestureRecognizer alloc] initWithTarget:self action:@selector(pan:)];
  tap.delegate = self;
  pan.delegate = self;
  [self addGestureRecognizer:tap];
  [self addGestureRecognizer:pan];
  return self;
}

- (void)finish:(NSUInteger)epoch success:(BOOL)ok {
  _app->status(ok);
#ifndef SPINON_CLI_PREVIEW
  NSLog(@"SpinonDocument %@ %s", ok ? @"표시" : @"실패", _app->report);
#endif
  std::string json = ok ? _app->controls() : "";
  NSArray *controls = json.empty() ? nil : [NSJSONSerialization JSONObjectWithData:
      [NSData dataWithBytes:json.data() length:json.size()] options:0 error:nil];
  dispatch_async(dispatch_get_main_queue(), ^{
    if (self->_epoch != epoch) return;
    self->_ready = controls != nil;
    [self syncControls:controls];
  });
}

- (void)syncControls:(NSArray *)controls {
  NSMutableArray *items = [NSMutableArray array];
  NSMutableSet *removed = [NSMutableSet setWithArray:_fields.allKeys];
  for (NSDictionary *control in controls) {
    NSNumber *node = control[@"id"];
    NSString *kind = control[@"kind"];
    CGRect frame = CGRectMake([control[@"x"] doubleValue] / _scale, [control[@"y"] doubleValue] / _scale,
                              [control[@"width"] doubleValue] / _scale, [control[@"height"] doubleValue] / _scale);
    BOOL enabled = ![control[@"disabled"] boolValue];
    if ([kind isEqualToString:@"input"]) {
      UITextField *field = _fields[node];
      if (!field) {
        field = [[UITextField alloc] initWithFrame:frame];
        field.tag = node.integerValue;
        field.delegate = self;
        field.autocorrectionType = UITextAutocorrectionTypeNo;
        field.autocapitalizationType = UITextAutocapitalizationTypeNone;
        field.textColor = UIColor.blackColor;
        field.leftView = [[UIView alloc] initWithFrame:CGRectMake(0,0,10,1)];
        field.leftViewMode = UITextFieldViewModeAlways;
        [field addTarget:self action:@selector(edited:) forControlEvents:UIControlEventEditingChanged];
        [self addSubview:field];
        _fields[node] = field;
      }
      [removed removeObject:node];
      field.frame = frame;
      field.enabled = enabled;
      field.placeholder = control[@"placeholder"];
      field.accessibilityLabel = control[@"label"];
      if (!field.markedTextRange && ![field.text isEqualToString:control[@"value"]]) {
        field.text = control[@"value"];
      }
      if (CGRectIntersectsRect(frame, self.bounds)) [items addObject:field];
    } else if (CGRectIntersectsRect(frame, self.bounds)) {
      SpinonAction *item = [[SpinonAction alloc] initWithAccessibilityContainer:self];
      item.accessibilityLabel = control[@"label"];
      item.accessibilityFrameInContainerSpace = CGRectIntersection(self.bounds,frame);
      BOOL link = [kind isEqualToString:@"a"];
      BOOL button = [kind isEqualToString:@"button"];
      item.accessibilityTraits = button ? UIAccessibilityTraitButton : link ? UIAccessibilityTraitLink :
          [kind isEqualToString:@"img"] ? UIAccessibilityTraitImage : UIAccessibilityTraitStaticText;
      if (!enabled) item.accessibilityTraits |= UIAccessibilityTraitNotEnabled;
      if (enabled && (button || link)) {
        __weak SpinonView *weakView = self;
        NSUInteger epoch = _epoch;
        item.press = ^BOOL{
          SpinonView *view = weakView;
          if (!view || !view->_ready || epoch != view->_epoch) return NO;
          [view press:CGPointMake(CGRectGetMidX(frame),CGRectGetMidY(frame))];
          return YES;
        };
      }
      [items addObject:item];
    }
  }
  for (NSNumber *node in removed) {
    [_fields[node] removeFromSuperview];
    [_fields removeObjectForKey:node];
  }
  self.accessibilityElements = items;
}

- (void)edited:(UITextField *)field {
  if (_fields[@(field.tag)] != field || !field.enabled) return;
  uint64_t node = field.tag;
  NSString *value = [field.text copy];
  _ready = NO;
  NSUInteger epoch = ++_epoch;
  dispatch_async(_render, ^{
    std::vector<uint16_t> text(value.length);
    if (!text.empty()) [value getCharacters:text.data() range:NSMakeRange(0,value.length)];
    [self finish:epoch success:self->_app->edit(node, text.data(), text.size())];
  });
}

- (BOOL)textFieldShouldReturn:(UITextField *)field {
  [field resignFirstResponder];
  return YES;
}

- (BOOL)gestureRecognizer:(UIGestureRecognizer *)gesture shouldReceiveTouch:(UITouch *)touch {
  return touch.view == self;
}

- (void)pan:(UIPanGestureRecognizer *)gesture {
  if (gesture.state == UIGestureRecognizerStateBegan) _dragging = _ready;
  if (!_dragging) return;
  CGPoint delta = [gesture translationInView:self];
  CGPoint location = [gesture locationInView:self];
  CGFloat scale = _scale;
  BOOL first = gesture.state == UIGestureRecognizerStateBegan;
  if (gesture.state == UIGestureRecognizerStateEnded || gesture.state == UIGestureRecognizerStateCancelled)
    _dragging = NO;
  int dx = lround(-delta.x * scale), dy = lround(-delta.y * scale);
  if (!first && !dx && !dy) return;
  [gesture setTranslation:CGPointZero inView:self];
  _ready = NO;
  NSUInteger epoch = ++_epoch;
  dispatch_async(_render, ^{
    [self finish:epoch success:self->_app->drag((location.x - delta.x) * scale,
                   (location.y - delta.y) * scale, dx, dy, first)];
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
    if (!self->_app) {
      NSString *dir = NSSearchPathForDirectoriesInDomains(NSDocumentDirectory, NSUserDomainMask, YES).firstObject;
      self->_app = std::make_unique<AppHost>(dir.fileSystemRepresentation);
    }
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
  [self press:[gesture locationInView:self]];
}

- (void)press:(CGPoint)p {
  [self endEditing:YES];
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
