#import <UIKit/UIKit.h>
#import <Metal/Metal.h>
#import <QuartzCore/CAMetalLayer.h>
#include "host.h"
#include "scene.h"

@interface CounterElement : UIAccessibilityElement
@property(copy, nonatomic) BOOL (^activateButton)(void);
@end

@implementation CounterElement
- (BOOL)accessibilityActivate { return self.activateButton(); }
@end

@interface CounterView : UIView
- (void)activate;
- (void)pause;
@end

@implementation CounterView {
  dispatch_queue_t _worker;
  std::unique_ptr<CounterHost> _host;
  id<MTLCommandQueue> _queue;
  id<MTLRenderPipelineState> _pipeline;
  uint64_t _epoch, _down, _drawn;
  BOOL _active;
  CGSize _requested;
  NSTimer *_timer;
}

+ (Class)layerClass { return CAMetalLayer.class; }

- (instancetype)initWithFrame:(CGRect)frame {
  self = [super initWithFrame:frame];
  if (!self) return nil;
  self.isAccessibilityElement = NO;
  self.accessibilityElements = @[];
  self.contentScaleFactor = UIScreen.mainScreen.scale;
  CAMetalLayer *layer = (CAMetalLayer *)self.layer;
  layer.device = MTLCreateSystemDefaultDevice();
  layer.pixelFormat = MTLPixelFormatBGRA8Unorm;
  _queue = [layer.device newCommandQueue];
  NSString *source = @R"(
    #include <metal_stdlib>
    using namespace metal;
    struct Vertex { float4 position [[position]]; float4 color; };
    vertex Vertex point(uint id [[vertex_id]], const device float4* data [[buffer(0)]]) {
      return {data[id*2], data[id*2+1]};
    }
    fragment float4 paint(Vertex v [[stage_in]]) { return v.color; }
  )";
  NSError *error = nil;
  id<MTLLibrary> lib = [layer.device newLibraryWithSource:source options:nil error:&error];
  if (!lib) [NSException raise:@"Metal" format:@"%@", error];
  MTLRenderPipelineDescriptor *desc = [MTLRenderPipelineDescriptor new];
  desc.vertexFunction = [lib newFunctionWithName:@"point"];
  desc.fragmentFunction = [lib newFunctionWithName:@"paint"];
  desc.colorAttachments[0].pixelFormat = layer.pixelFormat;
  _pipeline = [layer.device newRenderPipelineStateWithDescriptor:desc error:&error];
  if (!_pipeline) [NSException raise:@"Metal" format:@"%@", error];
  _worker = dispatch_queue_create("dev.spinon.counter", DISPATCH_QUEUE_SERIAL);
  dispatch_async(_worker, ^{
    NSString *dir = [NSHomeDirectory() stringByAppendingPathComponent:@"Documents"];
    self->_host = std::make_unique<CounterHost>(dir.fileSystemRepresentation);
  });
  return self;
}

- (void)submit:(SpinonS05Frame)frame epoch:(uint64_t)epoch {
  dispatch_async(dispatch_get_main_queue(), ^{
    if (!self->_active || epoch != self->_epoch) return;
    CAMetalLayer *layer = (CAMetalLayer *)self.layer;
    id<CAMetalDrawable> drawable = [layer nextDrawable];
    if (!drawable) return;
    std::vector<float> vertices;
    for (Box b : Scene(frame)) {
      for (int i : {0, 1, 2, 2, 1, 3}) {
        float x = 2.f * (b.x + (i & 1) * b.w) / frame.width - 1.f;
        float y = 1.f - 2.f * (b.y + (i >> 1) * b.h) / frame.height;
        vertices.insert(vertices.end(), {x, y, 0, 1, (b.rgb >> 16) / 255.f,
            ((b.rgb >> 8) & 255) / 255.f, (b.rgb & 255) / 255.f, 1});
      }
    }
    id<MTLBuffer> buffer = [layer.device newBufferWithBytes:vertices.data()
        length:vertices.size()*sizeof(float) options:MTLResourceStorageModeShared];
    MTLRenderPassDescriptor *pass = [MTLRenderPassDescriptor renderPassDescriptor];
    pass.colorAttachments[0].texture = drawable.texture;
    pass.colorAttachments[0].loadAction = MTLLoadActionDontCare;
    pass.colorAttachments[0].storeAction = MTLStoreActionStore;
    id<MTLCommandBuffer> commands = [self->_queue commandBuffer];
    id<MTLRenderCommandEncoder> encoder = [commands renderCommandEncoderWithDescriptor:pass];
    [encoder setRenderPipelineState:self->_pipeline];
    [encoder setVertexBuffer:buffer offset:0 atIndex:0];
    [encoder drawPrimitives:MTLPrimitiveTypeTriangle vertexStart:0 vertexCount:vertices.size()/8];
    [encoder endEncoding];
    [commands presentDrawable:drawable];
    [commands commit];
    self.accessibilityElements = @[];
    self->_drawn = frame.frame;
  });
}

- (void)layoutSubviews {
  [super layoutSubviews];
  if (!_active) return;
  CAMetalLayer *layer = (CAMetalLayer *)self.layer;
  CGFloat scale = self.contentScaleFactor;
  CGSize size = CGSizeMake(round(self.bounds.size.width*scale), round(self.bounds.size.height*scale));
  if (CGSizeEqualToSize(_requested, size) || CGSizeEqualToSize(size, CGSizeZero)) return;
  _requested = size;
  layer.drawableSize = size;
  self.accessibilityElements = @[];
  _down = _drawn = 0;
  uint64_t epoch = ++_epoch;
  dispatch_async(_worker, ^{
    if (self->_host->Surface(size.width, size.height))
      [self submit:self->_host->frame() epoch:epoch];
  });
}

- (void)expose:(SpinonS05Frame)frame epoch:(uint64_t)epoch {
  if (!_active || _epoch != epoch || _drawn != frame.frame) return;
  CounterElement *button = [[CounterElement alloc] initWithAccessibilityContainer:self];
  button.accessibilityLabel = [NSString stringWithFormat:@"%u", frame.value];
  button.accessibilityTraits = UIAccessibilityTraitButton;
  CGFloat scale = self.contentScaleFactor;
  button.accessibilityFrameInContainerSpace =
      CGRectMake(frame.x / scale, frame.y / scale, frame.w / scale, frame.h / scale);
  __weak CounterView *weakView = self;
  button.activateButton = ^BOOL {
    CounterView *view = weakView;
    if (!view || !view->_active || view->_epoch != epoch || view->_drawn != frame.frame) return NO;
    dispatch_async(view->_worker, ^{
      if (view->_host->Activate(frame.frame)) [view submit:view->_host->frame() epoch:epoch];
    });
    return YES;
  };
  self.accessibilityElements = @[button];
  UIAccessibilityPostNotification(UIAccessibilityLayoutChangedNotification, button);
}

- (void)activate {
  _active = YES;
  [self setNeedsLayout];
  _timer = [NSTimer scheduledTimerWithTimeInterval:0.1 repeats:YES block:^(NSTimer *timer) {
    uint64_t epoch = self->_epoch;
    dispatch_async(self->_worker, ^{
      if (self->_host->CheckProof()) {
        auto frame = self->_host->frame();
        dispatch_async(dispatch_get_main_queue(), ^{ [self expose:frame epoch:epoch]; });
      }
    });
  }];
}

- (void)pause {
  [_timer invalidate];
  _timer = nil;
  _active = NO;
  _requested = CGSizeZero;
  ++_epoch;
  self.accessibilityElements = @[];
  _down = _drawn = 0;
  dispatch_async(_worker, ^{ self->_host->Pause(); });
}

- (void)touchesBegan:(NSSet<UITouch *> *)touches withEvent:(UIEvent *)event {
  uint64_t frame = _down = _drawn;
  if (frame) dispatch_async(_worker, ^{ self->_host->Press(frame); });
}

- (void)touchesCancelled:(NSSet<UITouch *> *)touches withEvent:(UIEvent *)event {
  _down = 0;
}

- (void)touchesEnded:(NSSet<UITouch *> *)touches withEvent:(UIEvent *)event {
  uint64_t id = _down, epoch = _epoch;
  _down = 0;
  if (!_active || !id || id != _drawn) return;
  CGPoint point = [touches.anyObject locationInView:self];
  CGFloat scale = self.contentScaleFactor;
  dispatch_async(_worker, ^{
    if (self->_host->Tap(id, point.x * scale, point.y * scale))
      [self submit:self->_host->frame() epoch:epoch];
  });
}
@end

@interface CounterDelegate : UIResponder <UIApplicationDelegate>
@property(strong, nonatomic) UIWindow *window;
@property(strong, nonatomic) CounterView *counter;
@end

@implementation CounterDelegate
- (BOOL)application:(UIApplication *)app didFinishLaunchingWithOptions:(NSDictionary *)options {
  self.window = [[UIWindow alloc] initWithFrame:UIScreen.mainScreen.bounds];
  self.counter = [[CounterView alloc] initWithFrame:self.window.bounds];
  self.window.rootViewController = [UIViewController new];
  self.window.rootViewController.view = self.counter;
  [self.window makeKeyAndVisible];
  return YES;
}
- (void)applicationDidBecomeActive:(UIApplication *)app { [self.counter activate]; }
- (void)applicationWillResignActive:(UIApplication *)app { [self.counter pause]; }
@end

int main(int argc, char **argv) {
  @autoreleasepool { return UIApplicationMain(argc, argv, nil, @"CounterDelegate"); }
}
