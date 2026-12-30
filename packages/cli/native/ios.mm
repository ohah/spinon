#import <QuartzCore/CAMetalLayer.h>
#import <QuartzCore/CADisplayLink.h>
#import <UIKit/UIKit.h>
#ifdef SPINON_FILE_PICKER
#include "file_picker.h"
#endif
#ifdef SPINON_CAMERA
#import <AVFoundation/AVFoundation.h>
#endif
#include <memory>
#include <atomic>
#include <algorithm>
#include "app.h"
#include "ios_taps.h"
#include <vector>
#ifdef SPINON_LOCAL_PAGE
#include "local_page.h"
#endif

@interface SpinonAction : UIAccessibilityElement
@property(copy, nonatomic) BOOL (^press)(void);
@end

@implementation SpinonAction
- (BOOL)accessibilityActivate { return self.press && self.press(); }
@end

@interface SpinonList : UIView
@end

@implementation SpinonList
- (UIView *)hitTest:(CGPoint)point withEvent:(UIEvent *)event { return nil; }
@end

static UIReturnKeyType enterKeyHint(NSString *hint) {
  if ([hint isEqualToString:@"done"]) return UIReturnKeyDone;
  if ([hint isEqualToString:@"go"]) return UIReturnKeyGo;
  if ([hint isEqualToString:@"next"]) return UIReturnKeyNext;
  if ([hint isEqualToString:@"search"]) return UIReturnKeySearch;
  if ([hint isEqualToString:@"send"]) return UIReturnKeySend;
  // 이전 항목 키는 없으므로 previous도 기본 Return으로 복원한다.
  return UIReturnKeyDefault;
}

static UIKeyboardType keyboardHint(NSString *mode) {
  if ([mode isEqualToString:@"numeric"]) return UIKeyboardTypeNumberPad;
  if ([mode isEqualToString:@"decimal"]) return UIKeyboardTypeDecimalPad;
  if ([mode isEqualToString:@"tel"]) return UIKeyboardTypePhonePad;
  if ([mode isEqualToString:@"email"]) return UIKeyboardTypeEmailAddress;
  if ([mode isEqualToString:@"url"]) return UIKeyboardTypeURL;
  if ([mode isEqualToString:@"search"]) return UIKeyboardTypeWebSearch;
  return UIKeyboardTypeDefault;
}

// 조합 종료만으로는 문자열이나 선택이 바뀌지 않을 수 있다.
@interface SpinonField : UITextField
@property(nonatomic, copy) NSString *markedValue;
@property(nonatomic, copy) NSDictionary *pendingControl;
@property(nonatomic, copy) NSString *selectionRevision;
@property(nonatomic) uint64_t selectionSequence;
@property(nonatomic) BOOL selectionDirty;
@property(nonatomic) BOOL selectionPosted;
@property(nonatomic) NSUInteger pendingEpoch;
@property(nonatomic) BOOL finishPosted;
@property(nonatomic) BOOL spinonReadOnly;
@property(nonatomic, copy) NSNumber *spinonMaxLength;
@property(nonatomic) BOOL marking;
- (BOOL)replaceIfLimited:(NSRange)range text:(NSString *)text;
- (void)lockEditing:(BOOL)locked;
@property(nonatomic, copy) void (^onUnmark)(void);
@end

@implementation SpinonField
- (void)lockEditing:(BOOL)locked {
  if (self.spinonReadOnly == locked) return;
  self.spinonReadOnly = locked;
  if (locked) {
    self.pendingControl = nil;
    self.markedValue = nil;
    if (self.markedTextRange) [self unmarkText];
  }
  // 첫 응답자와 선택을 유지하고 시스템 입력기만 분리한다.
  self.inputView = locked ? [[UIView alloc] initWithFrame:CGRectZero] : nil;
  if (self.isFirstResponder) [self reloadInputViews];
}

- (NSRange)offsets:(UITextRange *)range {
  if (!range) return NSMakeRange(NSNotFound, 0);
  NSInteger start = [self offsetFromPosition:self.beginningOfDocument toPosition:range.start];
  NSInteger end = [self offsetFromPosition:self.beginningOfDocument toPosition:range.end];
  if (start < 0 || end < start) return NSMakeRange(NSNotFound, 0);
  return NSMakeRange(start, end - start);
}

// 잘라야 하는 경우만 직접 반영한다. 일반 편집과 조합 중인 문자는 UIKit의 경로를 유지한다.
- (BOOL)replaceIfLimited:(NSRange)range text:(NSString *)text {
  if (!self.spinonMaxLength || self.marking || !text.length) return NO;
  if (!self.enabled || self.spinonReadOnly) return YES;
  NSString *original = self.text ?: @"";
  if (range.location > original.length || range.length > original.length - range.location) return NO;
  NSUInteger other = original.length - range.length;
  NSUInteger limit = self.spinonMaxLength.unsignedIntegerValue;
  NSUInteger keep = limit > other ? limit - other : 0;
  if (keep >= text.length) return NO;
  if (keep && CFStringIsSurrogateHighCharacter([text characterAtIndex:keep - 1])) --keep;
  if (!keep && !range.length) return YES;
  NSString *result = [original stringByReplacingCharactersInRange:range withString:[text substringToIndex:keep]];
  if (self.markedTextRange) [super unmarkText];
  self.text = result;
  UITextPosition *end = [self positionFromPosition:self.beginningOfDocument offset:range.location + keep];
  if (end) self.selectedTextRange = [self textRangeFromPosition:end toPosition:end];
  [self sendActionsForControlEvents:UIControlEventEditingChanged];
  return YES;
}

- (void)insertText:(NSString *)text {
  if (self.spinonReadOnly) return;
  if (self.spinonMaxLength && ![text isEqualToString:@"\n"] &&
      [self replaceIfLimited:[self offsets:self.markedTextRange ?: self.selectedTextRange] text:text]) return;
  [super insertText:text];
}

- (void)deleteBackward {
  if (!self.spinonReadOnly) [super deleteBackward];
}

- (void)replaceRange:(UITextRange *)range withText:(NSString *)text {
  if (self.spinonReadOnly) return;
  if (self.spinonMaxLength && [self replaceIfLimited:[self offsets:range] text:text]) return;
  [super replaceRange:range withText:text];
}

- (void)setMarkedText:(NSString *)text selectedRange:(NSRange)range {
  if (self.spinonReadOnly) return;
  self.marking = YES;
  [super setMarkedText:text selectedRange:range];
  self.marking = NO;
}

- (BOOL)canPerformAction:(SEL)action withSender:(id)sender {
  if (self.spinonReadOnly && (action == @selector(cut:) || action == @selector(paste:) ||
      action == @selector(delete:))) return NO;
  return [super canPerformAction:action withSender:sender];
}

- (void)unmarkText {
  NSRange range = [self offsets:self.markedTextRange];
  NSString *before = self.text;
  [super unmarkText];
  if (self.spinonMaxLength && !self.spinonReadOnly && self.enabled && !self.markedTextRange &&
      range.location <= before.length && range.length <= before.length - range.location &&
      [self.text isEqualToString:before]) {
    [self replaceIfLimited:range text:[before substringWithRange:range]];
  }
  if (self.onUnmark) self.onUnmark();
}
@end

@interface SpinonView : UIView <UIGestureRecognizerDelegate, UITextFieldDelegate>
#ifdef SPINON_LINKS
- (BOOL)receiveURL:(NSURL *)url launch:(BOOL)launch;
#endif
@end

@implementation SpinonView {
  dispatch_queue_t _render;
  std::unique_ptr<AppHost> _app;
  BOOL _attached;
  BOOL _observing;
#ifdef SPINON_LINKS
  std::string _pendingRoute;
  BOOL _initialRoute;
#endif
  std::shared_ptr<std::atomic<bool>> _pendingDocument;
#ifdef SPINON_CAMERA
  BOOL _cameraPending;
  int _cameraResult;
#endif
#ifdef SPINON_FILE_PICKER
  SpinonFilePicker *_filePicker;
  NSString *_fileName, *_fileData;
  int _fileStatus;
#endif
  BOOL _ready;
  NSUInteger _epoch;
  // 직전 탭의 결과를 넘기는 동안 시작한 단일 터치도 시작 장면을 보존한다.
  NSUInteger _pressing;
  SpinonPendingTaps _waiting;
  std::atomic<uint64_t> _controlRevision;
  BOOL _lastDrawSucceeded;
  NSUInteger _down;
  uint64_t _shownRevision, _downRevision;
  CGPoint _downPoint;
  CGSize _size;
  CGFloat _scale;
#ifdef SPINON_PLATFORM_EVENTS
  CGFloat _keyboardHeight;
#endif
  BOOL _dark;
  BOOL _dragging;
  UIPanGestureRecognizer *_back;
  uint64_t _backNode, _backSequence;
  NSUInteger _backStart;
  CADisplayLink *_coast;
  CADisplayLink *_pulse;
  uint64_t _activeFrames, _frameGeneration;
  CFTimeInterval _start, _last;
  double _velocity;
  CGPoint _sent;
  CFTimeInterval _movedAt;
  CGFloat _lastSpeed;
  BOOL _interrupted;
#ifdef SPINON_CLI_PREVIEW
  NSTimer *_styleTimer;
#if TARGET_OS_SIMULATOR
  NSString *_tapProbePath;
#endif
  UILabel *_notice;
#endif
  NSString *_screenTitle;
  NSMutableDictionary<NSNumber *,SpinonField *> *_fields;
  __weak SpinonField *_focusedField;
#ifdef SPINON_LOCAL_PAGE
  SpinonLocalPage *_localPage;
  NSNumber *_pageNode;
#endif
}

+ (Class)layerClass { return CAMetalLayer.class; }

- (instancetype)initWithFrame:(CGRect)frame {
  self = [super initWithFrame:frame];
  if (!self) return nil;
#if defined(SPINON_CLI_PREVIEW) && TARGET_OS_SIMULATOR
  if ([NSProcessInfo.processInfo.environment[@"SPINON_CLI_TAP_PROBE"] isEqualToString:@"1"]) {
    _tapProbePath = [NSTemporaryDirectory() stringByAppendingPathComponent:@"spinon-taps.json"];
  }
#endif
  _render = dispatch_queue_create("dev.spinon.render", DISPATCH_QUEUE_SERIAL);
  _fields = [NSMutableDictionary dictionary];
  self.clipsToBounds = YES;
  self.isAccessibilityElement = NO;
  UITapGestureRecognizer *tap = [[UITapGestureRecognizer alloc] initWithTarget:self action:@selector(tap:)];
  UIPanGestureRecognizer *pan = [[UIPanGestureRecognizer alloc] initWithTarget:self action:@selector(pan:)];
  _back = [[UIPanGestureRecognizer alloc] initWithTarget:self action:@selector(back:)];
  _back.maximumNumberOfTouches = 1;
  _back.delegate = self;
  _back.enabled = NO;
  [self addGestureRecognizer:_back];
  [pan requireGestureRecognizerToFail:_back];
  self.multipleTouchEnabled = YES;
  tap.cancelsTouchesInView = NO;
  tap.delegate = self;
  pan.delegate = self;
  [self addGestureRecognizer:tap];
  [self addGestureRecognizer:pan];
  [NSNotificationCenter.defaultCenter addObserver:self selector:@selector(resign:)
       name:UIApplicationWillResignActiveNotification object:nil];
  [NSNotificationCenter.defaultCenter addObserver:self selector:@selector(resume:)
       name:UIApplicationDidBecomeActiveNotification object:nil];
#ifdef SPINON_PLATFORM_EVENTS
  for (NSNotificationName name in @[UIKeyboardDidChangeFrameNotification, UIKeyboardDidShowNotification,
                                    UIKeyboardDidHideNotification]) {
    [NSNotificationCenter.defaultCenter addObserver:self selector:@selector(keyboardChanged:)
        name:name object:nil];
  }
#endif
  _pendingDocument = std::make_shared<std::atomic<bool>>(false);
  return self;
}

- (void)stopCoast {
  [_coast invalidate];
  _coast = nil;
}

- (void)requestDocument {
  if (!self.window || UIApplication.sharedApplication.applicationState != UIApplicationStateActive) {
    _pendingDocument->store(false);
    return;
  }
  NSUInteger epoch = _epoch;
  dispatch_async(_render, ^{
    self->_pendingDocument->store(false);
    if (!self->_attached || !self->_app) return;
    int state = self->_app->refreshDocument();
    if (state) [self finish:epoch success:state > 0];
  });
}

- (void)updateFrames:(BOOL)enabled {
  if (enabled == (_activeFrames != 0)) return;
  [_pulse invalidate];
  _pulse = nil;
  uint64_t generation = _activeFrames = enabled ? ++_frameGeneration : 0;
  dispatch_async(_render, ^{
    if (self->_app) self->_app->setFrameEpoch(generation);
  });
}

- (void)framePulse:(CADisplayLink *)link {
  if (_pulse != link) return;
  CFTimeInterval stamp = link.timestamp;
  [link invalidate];
  _pulse = nil;
  uint64_t generation = _activeFrames;
  dispatch_async(_render, ^{
    const double age = std::max(0., CACurrentMediaTime() - stamp);
    self->_app->pulse(generation, (uint64_t)(stamp * 1e9), (uint64_t)(age * 1e6));
  });
}

- (void)requestFrame:(uint64_t)generation {
  if (_activeFrames != generation || _pulse) return;
  _pulse = [CADisplayLink displayLinkWithTarget:self selector:@selector(framePulse:)];
  [_pulse addToRunLoop:NSRunLoop.mainRunLoop forMode:NSRunLoopCommonModes];
}

#ifdef SPINON_PLATFORM_EVENTS
- (void)sendPlatform:(BOOL)active {
  if (!self.window) return;
  UIEdgeInsets edges = self.window.safeAreaInsets;
  CGFloat keyboard = _keyboardHeight;
  NSUInteger epoch = _epoch;
  dispatch_async(_render, ^{
    auto *a = self->_app.get();
    if (!a || !a->mounted) return;
    a->setPlatform(active, edges.top, edges.right, edges.bottom, edges.left, keyboard);
    int result = a->sendPlatform();
    if (result && active && self->_attached) {
      [self finish:epoch success:result > 0 && a->draw() more:NO];
    }
  });
}

- (void)keyboardChanged:(NSNotification *)event {
  UIWindow *window = self.window;
  if (!window) return;
  _keyboardHeight = 0;
  NSValue *value = event.userInfo[UIKeyboardFrameEndUserInfoKey];
  if (value && ![event.name isEqualToString:UIKeyboardDidHideNotification]) {
    CGRect frame = [window convertRect:value.CGRectValue fromCoordinateSpace:window.screen.coordinateSpace];
    CGRect overlap = CGRectIntersection(window.bounds, frame);
    if (!CGRectIsNull(overlap) && CGRectGetMaxY(overlap) >= CGRectGetMaxY(window.bounds) &&
        CGRectGetWidth(overlap) >= CGRectGetWidth(window.bounds) - 1) {
      _keyboardHeight = CGRectGetHeight(overlap);
    }
  }
  [self sendPlatform:UIApplication.sharedApplication.applicationState == UIApplicationStateActive];
}

- (void)safeAreaInsetsDidChange {
  [super safeAreaInsetsDidChange];
  [self sendPlatform:UIApplication.sharedApplication.applicationState == UIApplicationStateActive];
}
#endif

- (void)resume:(NSNotification *)notification {
  if (!self.window) return;
#ifdef SPINON_LOCAL_PAGE
  _localPage.hidden = NO;
#endif
  [self updateFrames:_size.width > 0];
  dispatch_async(_render, ^{
    if (self->_app) self->_app->pauseTimers(false);
  });
#ifdef SPINON_PLATFORM_EVENTS
  [self sendPlatform:YES];
#endif
#ifdef SPINON_CAMERA
  [self deliverCamera];
#endif
#ifdef SPINON_FILE_PICKER
  [self deliverFile];
#endif
  if (!_pendingDocument->exchange(true)) [self requestDocument];
}

- (void)resign:(NSNotification *)notification {
#ifdef SPINON_LOCAL_PAGE
  _localPage.hidden = YES;
#endif
#ifdef SPINON_PLATFORM_EVENTS
  [self sendPlatform:NO];
#endif
  [self updateFrames:NO];
  dispatch_async(_render, ^{
    if (self->_app) self->_app->pauseTimers(true);
  });
  _dragging = NO;
  _down = 0;
  _pressing = 0;
  _waiting.clear();
  _backStart = 0;
  [self stopCoast];
}

#ifdef SPINON_CLI_PREVIEW
- (void)showIssue:(NSString *)message {
  if (!_notice && !message.length) return;
  if ([_notice.text isEqualToString:message]) return;
  NSMutableArray *items = [self.accessibilityElements mutableCopy] ?: [NSMutableArray array];
  if (_notice) {
    [items removeObject:_notice];
    [_notice removeFromSuperview];
    _notice = nil;
  }
  if (message.length) {
    _notice = [[UILabel alloc] initWithFrame:CGRectZero];
    _notice.numberOfLines = 0;
    _notice.textAlignment = NSTextAlignmentCenter;
    _notice.font = [UIFont preferredFontForTextStyle:UIFontTextStyleBody];
    _notice.textColor = UIColor.whiteColor;
    _notice.backgroundColor = [UIColor colorWithRed:0.28 green:0.10 blue:0.14 alpha:1.0];
    _notice.layer.cornerRadius = 12;
    _notice.clipsToBounds = YES;
    _notice.text = message;
    _notice.isAccessibilityElement = YES;
    _notice.translatesAutoresizingMaskIntoConstraints = NO;
    [self addSubview:_notice];
    [NSLayoutConstraint activateConstraints:@[
      [_notice.leadingAnchor constraintEqualToAnchor:self.leadingAnchor constant:14],
      [_notice.trailingAnchor constraintEqualToAnchor:self.trailingAnchor constant:-14],
      [_notice.bottomAnchor constraintEqualToAnchor:self.bottomAnchor constant:-14],
      [_notice.heightAnchor constraintGreaterThanOrEqualToConstant:84],
    ]];
    [items insertObject:_notice atIndex:0];
  }
  self.accessibilityElements = items;
  if (_notice) UIAccessibilityPostNotification(UIAccessibilityAnnouncementNotification, message);
}
#endif

#ifdef SPINON_LOCAL_PAGE
- (void)removeLocalPage {
  [_localPage dispose];
  [_localPage removeFromSuperview];
  _localPage = nil;
  _pageNode = nil;
}
#endif

- (void)willMoveToWindow:(UIWindow *)window {
  if (!window) {
#ifdef SPINON_LOCAL_PAGE
    [self removeLocalPage];
#endif
#ifdef SPINON_CAMERA
    _cameraResult = 0;
    _cameraPending = NO;
#endif
#ifdef SPINON_FILE_PICKER
    _filePicker.done = nil;
    _filePicker = nil;
    _fileName = _fileData = nil;
    _fileStatus = 0;
#endif
    _waiting.clear();
    _down = _pressing = 0;
    ++_epoch;
    _size = CGSizeZero;
    [self updateFrames:NO];
    dispatch_async(_render, ^{
      if (self->_app) self->_app->pauseTimers(true);
    });
    _backStart = 0;
    [self stopCoast];
  }
#ifdef SPINON_CLI_PREVIEW
  [_styleTimer invalidate];
  if (window) {
    __weak SpinonView *weak = self;
    _styleTimer = [NSTimer scheduledTimerWithTimeInterval:.25 repeats:YES block:^(NSTimer *) {
      SpinonView *view = weak;
      if (!view || UIApplication.sharedApplication.applicationState != UIApplicationStateActive) return;
      NSUInteger epoch = view->_epoch;
      BOOL canUpdate = view->_ready && !view->_dragging && !view->_coast;
#if TARGET_OS_SIMULATOR
      // 메인 스레드에서는 대기열의 수치만 복사한다. 파일은 개발용 렌더 큐에서 교체한다.
      NSString *path = view->_tapProbePath;
      const auto taps = path ? view->_waiting.counters() : SpinonPendingTaps::Counters{};
#endif
      dispatch_async(view->_render, ^{
        if (!view->_app) return;
#if TARGET_OS_SIMULATOR
        if (path) {
          NSDictionary *sample = @{
            @"pid": @(NSProcessInfo.processInfo.processIdentifier).stringValue,
            @"attempts": @(taps.attempts), @"direct": @(taps.direct),
            @"unavailable": @(taps.unavailable), @"queued": @(taps.queued),
            @"full": @(taps.full), @"expired": @(taps.expired), @"stale": @(taps.stale),
            @"cleared": @(taps.cleared), @"taken": @(taps.taken),
            @"depth": @(taps.depth), @"peak": @(taps.peak)
          };
          NSData *data = [NSJSONSerialization dataWithJSONObject:sample options:0 error:nil];
          [data writeToFile:path atomically:YES];
        }
#endif
        const auto text = spinon_preview::ReadIssue();
        NSString *message = [NSString stringWithUTF8String:text.c_str()];
        dispatch_async(dispatch_get_main_queue(), ^{ [view showIssue:message]; });
        if (!canUpdate) return;
        int state = view->_app->updateStyle();
        if (state) [view finish:epoch success:state > 0];
      });
    }];
  }
#endif
  [super willMoveToWindow:window];
}

- (void)step:(CADisplayLink *)link {
  if (!_ready || link != _coast) return;
  link.paused = YES;
  CFTimeInterval from = _last;
  CFTimeInterval to = CACurrentMediaTime() - _start;
  double velocity = _velocity;
  _last = to;
  _ready = NO;
  NSUInteger epoch = ++_epoch;
  dispatch_async(_render, ^{
    int state = self->_app->coast(velocity, from, to);
    [self finish:epoch success:state >= 0 more:state > 0];
  });
}

- (void)finish:(NSUInteger)epoch success:(BOOL)ok {
  [self finish:epoch success:ok more:YES];
}

- (void)finish:(NSUInteger)epoch success:(BOOL)ok more:(BOOL)more {
  const uint64_t revision = ++_controlRevision;
  _lastDrawSucceeded = ok;
  _app->status(ok);
#ifndef SPINON_CLI_PREVIEW
  NSLog(@"SpinonDocument %@ %s", ok ? @"표시" : @"실패", _app->report);
#endif
  std::string json = ok ? _app->controls(revision) : "";
  NSArray *controls = json.empty() ? nil : [NSJSONSerialization JSONObjectWithData:
      [NSData dataWithBytes:json.data() length:json.size()] options:0 error:nil];
  dispatch_async(dispatch_get_main_queue(), ^{
    if (self->_epoch != epoch) return;
    self->_pressing = 0;
    self->_shownRevision = revision;
    self->_ready = controls != nil;
    [self syncControls:controls revision:revision];
    if (!more || !self->_ready) [self stopCoast];
    else self->_coast.paused = NO;
    if (!self->_ready || !more) self->_waiting.clear();
    else [self drainTaps];
  });
}

- (void)syncControls:(NSArray *)controls revision:(uint64_t)revision {
  NSString *title = nil;
  UIAccessibilityElement *heading = nil;
  NSMutableArray *items = [NSMutableArray array];
  for (id old in self.accessibilityElements) {
    if ([old isKindOfClass:SpinonList.class]) [old removeFromSuperview];
    if ([old isKindOfClass:SpinonAction.class]) [(SpinonAction *)old setPress:nil];
  }
  NSMutableSet *removed = [NSMutableSet setWithArray:_fields.allKeys];
#ifdef SPINON_LOCAL_PAGE
  BOOL hasPage = NO;
#endif
  _backNode = 0;
  for (NSDictionary *control in controls) {
    NSNumber *node = control[@"id"];
    NSString *kind = control[@"kind"];
    BOOL isTitle = [control[@"screenTitle"] boolValue];
    if (isTitle) title = control[@"label"];
    CGRect frame = CGRectMake([control[@"x"] doubleValue] / _scale, [control[@"y"] doubleValue] / _scale,
                              [control[@"width"] doubleValue] / _scale, [control[@"height"] doubleValue] / _scale);
    BOOL enabled = ![control[@"disabled"] boolValue];
#ifdef SPINON_LOCAL_PAGE
    if ([kind isEqualToString:@"local-page"]) {
      if (!self.window || !CGRectContainsRect(CGRectInset(self.bounds, -0.01, -0.01), frame)) continue;
      if (![_pageNode isEqual:node]) {
        [self removeLocalPage];
        _pageNode = node;
        _localPage = [[SpinonLocalPage alloc] initWithFrame:frame];
        [self addSubview:_localPage];
      }
      _localPage.frame = frame;
      _localPage.hidden = UIApplication.sharedApplication.applicationState != UIApplicationStateActive;
      [_localPage display:control[@"html"] label:control[@"label"]];
      [items addObject:_localPage];
      hasPage = YES;
      continue;
    }
#endif
    if ([kind isEqualToString:@"input"]) {
      SpinonField *field = _fields[node];
      if (!field) {
        field = [[SpinonField alloc] initWithFrame:frame];
        __weak SpinonView *owner = self;
        __weak SpinonField *editor = field;
        field.onUnmark = ^{ [owner finishComposition:editor]; };
        field.tag = node.integerValue;
        field.delegate = self;
#ifdef SPINON_CLI_PREVIEW
        if (kPick) field.userInteractionEnabled = NO;
#endif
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
      field.selectionSequence = [control[@"selectionSequence"] unsignedLongLongValue];
      field.spinonMaxLength = control[@"maxLength"];
      [field lockEditing:[control[@"readOnly"] boolValue]];
      field.placeholder = control[@"placeholder"];
      field.accessibilityLabel = control[@"label"];
      if (field.markedTextRange) {
        field.markedValue = field.text;
        field.selectionDirty = YES;
        field.pendingControl = control;
        field.pendingEpoch = _epoch;
      } else {
        [self applyInput:field control:control];
      }
      [self sendPosition:field];
      if (CGRectIntersectsRect(frame, self.bounds)) [items addObject:field];
    } else if ([kind isEqualToString:@"ul"] && CGRectIntersectsRect(frame, self.bounds)) {
      CGRect visible = CGRectIntersection(self.bounds, frame);
      SpinonList *list = [[SpinonList alloc] initWithFrame:visible];
      list.isAccessibilityElement = NO;
      list.accessibilityContainerType = UIAccessibilityContainerTypeList;
      NSString *label = control[@"label"];
      if (label.length) list.accessibilityLabel = label;
      NSMutableArray *rows = [NSMutableArray array];
      for (NSDictionary *row in control[@"items"]) {
        CGRect bounds = CGRectMake([row[@"x"] doubleValue] / _scale, [row[@"y"] doubleValue] / _scale,
                                   [row[@"width"] doubleValue] / _scale, [row[@"height"] doubleValue] / _scale);
        if (!CGRectIntersectsRect(visible, bounds)) continue;
        UIAccessibilityElement *element = [[UIAccessibilityElement alloc] initWithAccessibilityContainer:list];
        element.accessibilityTraits = UIAccessibilityTraitStaticText;
        element.accessibilityLabel = row[@"label"];
        element.accessibilityFrameInContainerSpace = CGRectOffset(CGRectIntersection(visible, bounds),
                                                                 -visible.origin.x, -visible.origin.y);
        [rows addObject:element];
      }
      if (rows.count) {
        list.accessibilityElements = rows;
        [self addSubview:list];
        [items addObject:list];
      }
    } else if (CGRectIntersectsRect(frame, self.bounds)) {
      SpinonAction *item = [[SpinonAction alloc] initWithAccessibilityContainer:self];
      item.accessibilityLabel = control[@"label"];
      CGRect visible = CGRectIntersection(self.bounds,frame);
      item.accessibilityFrameInContainerSpace = visible;
      BOOL link = [kind isEqualToString:@"a"];
      BOOL button = [kind isEqualToString:@"button"];
      item.accessibilityTraits = button ? UIAccessibilityTraitButton : link ? UIAccessibilityTraitLink :
          [kind isEqualToString:@"img"] ? UIAccessibilityTraitImage : UIAccessibilityTraitStaticText;
      if (isTitle) {
        item.accessibilityTraits |= UIAccessibilityTraitHeader;
        heading = item;
      }
      if (!enabled) item.accessibilityTraits |= UIAccessibilityTraitNotEnabled;
      if (enabled && button && control[@"backSequence"]) {
        _backNode = node.unsignedLongLongValue;
        _backSequence = [control[@"backSequence"] unsignedLongLongValue];
      }
      if (enabled && (button || link)) {
        __weak SpinonView *weakView = self;
        NSUInteger epoch = _epoch;
        item.press = ^BOOL{
          SpinonView *view = weakView;
          if (!view || !view.window || !view->_ready || !view->_waiting.empty() || epoch != view->_epoch ||
              revision != view->_controlRevision.load() ||
              UIApplication.sharedApplication.applicationState != UIApplicationStateActive) return NO;
          [view press:CGPointMake(CGRectGetMidX(visible),CGRectGetMidY(visible)) revision:revision touch:NO];
          return YES;
        };
      }
      [items addObject:item];
    }
  }
#ifdef SPINON_CLI_PREVIEW
  if (kPick) _backNode = 0;
#endif
  _back.enabled = _backNode != 0;
#ifdef SPINON_LOCAL_PAGE
  if (!hasPage && _localPage) [self removeLocalPage];
#endif
  for (NSNumber *node in removed) {
    SpinonField *field = _fields[node];
    [_fields removeObjectForKey:node];
    field.onUnmark = nil;
    field.pendingControl = nil;
    [field removeFromSuperview];
  }
#ifdef SPINON_CLI_PREVIEW
  if (_notice) {
    [self bringSubviewToFront:_notice];
    [items insertObject:_notice atIndex:0];
  }
#endif
  self.accessibilityElements = items;
  if (_screenTitle != title && ![_screenTitle isEqualToString:title]) {
    _screenTitle = [title copy];
    self.window.rootViewController.title = title;
    if (heading && self.window && UIApplication.sharedApplication.applicationState == UIApplicationStateActive) {
      UIAccessibilityPostNotification(UIAccessibilityScreenChangedNotification, heading);
    }
  }
}

- (void)applyInput:(SpinonField *)field control:(NSDictionary *)control {
  field.pendingControl = nil;
  field.markedValue = nil;
  if (![field.text isEqualToString:control[@"value"]]) {
    // 포커스가 없으면 UIKit이 이전 선택을 남길 수 있다. 바뀐 값의 끝을 명시한다.
    field.text = control[@"value"];
    UITextPosition *end = field.endOfDocument;
    field.selectedTextRange = [field textRangeFromPosition:end toPosition:end];
  }
  // UIKit은 범위의 양 끝을 문서 순서로 받는다. 재표시 때 이전 선택을 재적용하지 않는다.
  NSDictionary *selection = control[@"selection"];
  NSString *revision = selection[@"revision"];
  if (revision.length && ![field.selectionRevision isEqualToString:revision]) {
    NSInteger start = [selection[@"start"] integerValue], end = [selection[@"end"] integerValue];
    if (start >= 0 && start <= end && end <= (NSInteger)field.text.length) {
      UITextPosition *zero = field.beginningOfDocument;
      UITextPosition *first = [field positionFromPosition:zero offset:start];
      UITextPosition *last = [field positionFromPosition:zero offset:end];
      UITextRange *range = first && last ? [field textRangeFromPosition:first toPosition:last] : nil;
      if (range) {
        field.selectionRevision = revision;
        field.selectedTextRange = range;
        field.selectionDirty = YES;
        [self sendPosition:field];
      }
    }
  }
  UIKeyboardType keyboard = keyboardHint(control[@"inputMode"]);
  UIReturnKeyType action = enterKeyHint(control[@"enterKeyHint"]);
  // WebSearch는 동작 키를 이동으로 고정할 수 있다. 앱이 다른 키를 요청하면 그 표시를 우선한다.
  if (keyboard == UIKeyboardTypeWebSearch && control[@"enterKeyHint"] && action != UIReturnKeyGo)
    keyboard = UIKeyboardTypeDefault;
  if (field.keyboardType != keyboard || field.returnKeyType != action) {
    field.keyboardType = keyboard;
    field.returnKeyType = action;
    if (field.isFirstResponder) [field reloadInputViews];
  }
}

- (void)finishComposition:(SpinonField *)field {
  if (!field.markedValue || field.markedTextRange || field.finishPosted) return;
  field.finishPosted = YES;
  // 같은 입력 차례에 새 편집이 더 올 수 있다. 최신 응답과 편집기가 그대로일 때만 반영한다.
  dispatch_async(dispatch_get_main_queue(), ^{
    field.finishPosted = NO;
    if (self->_fields[@(field.tag)] != field || field.markedTextRange) return;
    NSString *marked = field.markedValue;
    field.markedValue = nil;
    NSDictionary *control = field.pendingControl;
    field.pendingControl = nil;
    if (control && self->_ready && self->_epoch == field.pendingEpoch && [field.text isEqualToString:marked])
      [self applyInput:field control:control];
  });
}

- (void)sendPosition:(SpinonField *)field {
  if (!field.selectionDirty || field.selectionPosted) return;
  field.selectionPosted = YES;
  dispatch_async(dispatch_get_main_queue(), ^{
    field.selectionPosted = NO;
    // 이전 입력의 해제가 먼저 예약됐더라도 이동 상대를 같은 관찰에서 알린다.
    SpinonField *next = self->_focusedField;
    if (next != field && next.isFirstResponder) [self deliverPosition:next];
    [self deliverPosition:field];
  });
}

- (void)deliverPosition:(SpinonField *)field {
  if (!field.selectionDirty) return;
  if (!self->_ready || !field.enabled || self->_fields[@(field.tag)] != field) return;
  UITextRange *range = field.selectedTextRange;
  if (!range) return;
  field.selectionDirty = NO;
  UITextPosition *zero = field.beginningOfDocument;
  NSInteger start = [field offsetFromPosition:zero toPosition:range.start];
  NSInteger end = [field offsetFromPosition:zero toPosition:range.end];
  NSString *value = [field.text copy];
  uint64_t node = field.tag, sequence = field.selectionSequence;
  uint32_t flags = SPINON_SELECTION_DOCUMENT_ORDER | (field.isFirstResponder ? SPINON_SELECTION_FOCUSED : 0u);
  dispatch_async(self->_render, ^{
    if (!self->_app) return;
    std::vector<uint16_t> text(value.length);
    if (!text.empty()) [value getCharacters:text.data() range:NSMakeRange(0,value.length)];
    self->_app->observeSelection(sequence, node, text.data(), text.size(), start, end, flags);
  });
}

- (void)textFieldDidBeginEditing:(UITextField *)field {
  SpinonField *editor = _fields[@(field.tag)];
  if (editor != field) return;
  _focusedField = editor;
  editor.selectionDirty = YES;
  [self sendPosition:editor];
}

- (void)textFieldDidChangeSelection:(UITextField *)field {
  SpinonField *editor = _fields[@(field.tag)];
  if (editor != field) return;
  [self finishComposition:editor];
  editor.selectionDirty = YES;
  [self sendPosition:editor];
}

- (void)textFieldDidEndEditing:(UITextField *)field {
  [self textFieldDidChangeSelection:field];
}

- (void)edited:(UITextField *)field {
  SpinonField *editor = _fields[@(field.tag)];
  if (editor != field || !field.enabled || editor.spinonReadOnly) return;
  // UIKit은 조합 종료 시에도 같은 문자열로 편집 알림을 보낼 수 있다.
  if (!field.markedTextRange && [field.text isEqualToString:editor.markedValue]) {
    [self finishComposition:editor];
    return;
  }
  editor.pendingControl = nil;
  const bool composing = field.markedTextRange != nil;
  editor.markedValue = composing ? field.text : nil;
  [self stopCoast];
  _waiting.clear();
  uint64_t node = field.tag;
  NSString *value = [field.text copy];
  UITextRange *range = field.selectedTextRange;
  UITextPosition *zero = field.beginningOfDocument;
  NSInteger anchor = range ? [field offsetFromPosition:zero toPosition:range.start] : -1;
  NSInteger caret = range ? [field offsetFromPosition:zero toPosition:range.end] : -1;
  _ready = NO;
  NSUInteger epoch = ++_epoch;
  dispatch_async(_render, ^{
    std::vector<uint16_t> text(value.length);
    if (!text.empty()) [value getCharacters:text.data() range:NSMakeRange(0,value.length)];
    [self finish:epoch success:self->_app->edit(node, text.data(), text.size(), anchor, caret, composing)];
  });
}

- (BOOL)textField:(UITextField *)field shouldChangeCharactersInRange:(NSRange)range
    replacementString:(NSString *)text {
  SpinonField *editor = _fields[@(field.tag)];
  if (editor != field || !field.enabled || editor.spinonReadOnly) return NO;
  return ![editor replaceIfLimited:range text:text];
}

- (BOOL)textFieldShouldReturn:(UITextField *)field {
  [field resignFirstResponder];
  return YES;
}

- (BOOL)gestureRecognizer:(UIGestureRecognizer *)gesture shouldReceiveTouch:(UITouch *)touch {
  if (touch.view != self) {
    _waiting.clear();
    _down = 0;
    [self stopCoast];
  }
  if (gesture == _back) {
    CGFloat x = [touch locationInView:self].x;
    return touch.view == self && x >= 0 && x <= 16;
  }
  return touch.view == self;
}

- (BOOL)gestureRecognizerShouldBegin:(UIGestureRecognizer *)gesture {
  if (gesture != _back) return YES;
  CGPoint v = [_back velocityInView:self];
  return _ready && _backNode && _down == _epoch && v.x > std::abs(v.y);
}

- (void)back:(UIPanGestureRecognizer *)gesture {
  if (gesture.state == UIGestureRecognizerStateBegan) {
    _waiting.clear();
    _backStart = _epoch;
    return;
  }
  if (gesture.state == UIGestureRecognizerStateChanged) return;
  NSUInteger start = _backStart;
  _backStart = 0;
  if (gesture.state != UIGestureRecognizerStateEnded || !_ready || !_backNode ||
      !start || start != _epoch || !self.window ||
      UIApplication.sharedApplication.applicationState != UIApplicationStateActive) return;
  CGPoint delta = [gesture translationInView:self];
  if (delta.x < self.bounds.size.width / 4 || delta.x <= std::abs(delta.y)) return;
  [self stopCoast];
  [self endEditing:YES];
  _ready = NO;
  uint64_t sequence = _backSequence, node = _backNode;
  NSUInteger epoch = ++_epoch;
  dispatch_async(_render, ^{
    AppHost *app = self->_app.get();
    BOOL ok = app->mounted && !spinon_runtime_gpu_host_system_back(app->host, sequence, node,
        app->timeout, app->report, sizeof(app->report)) && app->draw();
    [self finish:epoch success:ok];
  });
}

- (void)pan:(UIPanGestureRecognizer *)gesture {
  if (gesture.state == UIGestureRecognizerStateBegan) {
    _waiting.clear();
    _dragging = _ready || _interrupted;
    _sent = CGPointZero;
    _lastSpeed = 0;
    _movedAt = CACurrentMediaTime();
  }
  if (!_dragging) return;
  CGPoint delta = [gesture translationInView:self];
  CGPoint location = [gesture locationInView:self];
  CGFloat scale = _scale;
  BOOL first = gesture.state == UIGestureRecognizerStateBegan;
  if (gesture.state == UIGestureRecognizerStateEnded || gesture.state == UIGestureRecognizerStateCancelled)
    _dragging = NO;
  // 드래그 중 누적 변위를 초기화하지 않고 전송한 정수 픽셀만 뺀다.
  int dx = lround(-delta.x * scale) - _sent.x;
  int dy = lround(-delta.y * scale) - _sent.y;
  _sent.x += dx;
  _sent.y += dy;
  CFTimeInterval now = CACurrentMediaTime();
  if (dy && gesture.state == UIGestureRecognizerStateChanged) {
    _lastSpeed = -[gesture velocityInView:self].y;
    _movedAt = now;
  }
  BOOL moved = first || dx || dy;
  if (gesture.state == UIGestureRecognizerStateEnded) {
    CGFloat speed = -[gesture velocityInView:self].y;
    if (!speed && !dy && now - _movedAt < .05) speed = _lastSpeed;
    if (std::abs(speed) >= 50 && self.window) {
      _velocity = std::clamp(speed, -8000., 8000.) * scale;
      _start = CACurrentMediaTime();
      _last = 0;
      _coast = [CADisplayLink displayLinkWithTarget:self selector:@selector(step:)];
      _coast.paused = moved || !_ready;
      [_coast addToRunLoop:NSRunLoop.mainRunLoop forMode:NSRunLoopCommonModes];
    }
  }
  if (!moved) return;
  _ready = NO;
  NSUInteger epoch = ++_epoch;
  dispatch_async(_render, ^{
    [self finish:epoch success:self->_app->drag((location.x - delta.x) * scale,
                   (location.y - delta.y) * scale, dx, dy, first)];
  });
}

#ifdef SPINON_LINKS
- (BOOL)receiveURL:(NSURL *)url launch:(BOOL)launch {
  NSString *text = url.absoluteString;
  if (!text.length || text.length > 2048 || !text.UTF8String) return NO;
  auto path = AppHost::internalPath(text.UTF8String);
  if (path.empty()) return NO;
  [self stopCoast];
  NSUInteger epoch = _epoch;
  dispatch_async(_render, ^{
    if (!self->_app) {
      self->_pendingRoute = path;
      self->_initialRoute = launch;
      return;
    }
    auto *a = self->_app.get();
    a->pendingRoute = path;
    a->initialRoute = launch;
    if (a->mounted && self->_attached) {
      [self finish:epoch success:a->applyRoute() && a->draw() more:NO];
    }
  });
  return YES;
}
#endif

- (void)layoutSubviews {
  [super layoutSubviews];
  CGFloat scale = self.window.screen.scale;
  CGSize size = self.bounds.size;
  BOOL dark = self.traitCollection.userInterfaceStyle == UIUserInterfaceStyleDark;
  if (scale <= 0 || size.width <= 0 || size.height <= 0) return;
  if (CGSizeEqualToSize(size, _size) && scale == _scale && dark == _dark) return;
  [self stopCoast];
  _dragging = NO;
  _waiting.clear();
  _size = size;
  _scale = scale;
  _dark = dark;
  _ready = NO;
  self.contentScaleFactor = scale;
  NSUInteger epoch = ++_epoch;
  int w = lround(size.width * scale), h = lround(size.height * scale);
  BOOL paused = UIApplication.sharedApplication.applicationState != UIApplicationStateActive;
#ifdef SPINON_PLATFORM_EVENTS
  UIEdgeInsets edges = self.window.safeAreaInsets;
  CGFloat keyboard = _keyboardHeight;
#endif
  __weak SpinonView *weak = self;
  auto pending = _pendingDocument;
  dispatch_async(_render, ^{
    if (!self->_app) {
      NSString *dir = NSSearchPathForDirectoriesInDomains(NSDocumentDirectory, NSUserDomainMask, YES).firstObject;
#if defined(SPINON_SETTINGS_HOST) || defined(SPINON_OTA_PREVIEW)
      NSURL *storage = [NSFileManager.defaultManager URLForDirectory:NSApplicationSupportDirectory
          inDomain:NSUserDomainMask appropriateForURL:nil create:YES error:nil];
      if (!storage) return;
      self->_app = std::make_unique<AppHost>(dir.fileSystemRepresentation, storage.fileSystemRepresentation);
#else
      self->_app = std::make_unique<AppHost>(dir.fileSystemRepresentation);
#endif
#ifdef SPINON_LINKS
      self->_app->pendingRoute = std::move(self->_pendingRoute);
      self->_app->initialRoute = self->_initialRoute;
#endif
      self->_observing = self->_app->watch([weak, pending](uint64_t generation) {
        if (generation) {
          dispatch_async(dispatch_get_main_queue(), ^{ [weak requestFrame:generation]; });
          return;
        }
        if (pending->exchange(true)) return;
        dispatch_async(dispatch_get_main_queue(), ^{ [weak requestDocument]; });
      });
    }
    auto *a = self->_app.get();
    a->pauseTimers(paused);
#ifdef SPINON_PLATFORM_EVENTS
    a->setPlatform(!paused, edges.top, edges.right, edges.bottom, edges.left, keyboard);
#endif
#ifdef SPINON_OTA_PREVIEW
    if (!a->startOta(w, h, scale, dark)) self->_observing = NO;
#endif
    __block BOOL ok = a->host != nullptr && self->_observing;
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
  [self updateFrames:!paused && self.window != nil];
}

- (void)touchesBegan:(NSSet<UITouch *> *)touches withEvent:(UIEvent *)event {
  _interrupted = _coast != nil;
  [self stopCoast];
  BOOL accept = _ready || (_pressing != 0 && _pressing == _epoch);
  _down = accept && !_interrupted && event.allTouches.count == 1 ? _epoch : 0;
  if (!_down) _waiting.clear();
  _downRevision = _shownRevision;
  _downPoint = [touches.anyObject locationInView:self];
  [super touchesBegan:touches withEvent:event];
}

- (void)touchesCancelled:(NSSet<UITouch *> *)touches withEvent:(UIEvent *)event {
  _down = 0;
  _waiting.clear();
  [super touchesCancelled:touches withEvent:event];
}

- (void)drainTaps {
  if (_waiting.empty() || !_ready) return;
  if (_dragging || _coast || !self.window ||
      UIApplication.sharedApplication.applicationState != UIApplicationStateActive) {
    _waiting.clear();
    return;
  }
  auto tap = _waiting.take(_shownRevision, CACurrentMediaTime(), _down != 0);
  if (tap) [self press:CGPointMake(tap->x, tap->y) revision:tap->revision touch:YES];
}

- (void)tap:(UITapGestureRecognizer *)gesture {
  _waiting.recordAttempt();
  NSUInteger down = _down;
  _down = 0;
  if (!down || down != _epoch || gesture.state != UIGestureRecognizerStateEnded ||
      !_downRevision || !self.window || _dragging || _coast ||
      UIApplication.sharedApplication.applicationState != UIApplicationStateActive) {
    _waiting.recordUnavailable();
    // 이미 처리한 접촉의 추가 종료는 앞서 보류한 다른 탭을 취소하지 않는다.
    if (down) _waiting.clear();
    return;
  }
  // 다음 접촉 도중 앞선 탭의 제출이 끝났다면 먼저 보류한 입력부터 처리한다.
  const CFTimeInterval ended = CACurrentMediaTime();
  [self drainTaps];
  if (!_ready) {
    if (_pressing && _pressing == _epoch)
      _waiting.push(_downPoint.x, _downPoint.y, _downRevision, ended);
    else
      _waiting.recordUnavailable();
    return;
  }
  _waiting.recordDirect();
  [self press:_downPoint revision:_downRevision touch:YES];
}

#ifdef SPINON_EXTERNAL_LINKS
- (void)confirmExternal:(NSString *)link epoch:(NSUInteger)epoch {
  if (_epoch != epoch) return;
  _waiting.clear();
  _pressing = 0;
  _ready = YES;
  UIViewController *root = self.window.rootViewController;
  if (!root || root.presentedViewController ||
      UIApplication.sharedApplication.applicationState != UIApplicationStateActive) return;
  BOOL allowed = link.length > 0;
  NSString *title = !link ? @"링크를 열 수 없습니다" : allowed ? @"외부 앱에서 열기" : @"허용하지 않은 링크";
  UIAlertController *dialog = [UIAlertController alertControllerWithTitle:title
      message:allowed ? link : nil preferredStyle:UIAlertControllerStyleAlert];
  [dialog addAction:[UIAlertAction actionWithTitle:allowed ? @"취소" : @"닫기"
      style:UIAlertActionStyleCancel handler:nil]];
  if (allowed) {
    __weak SpinonView *weak = self;
    [dialog addAction:[UIAlertAction actionWithTitle:@"열기" style:UIAlertActionStyleDefault
        handler:^(UIAlertAction *action) {
      SpinonView *view = weak;
      if (!view || view->_epoch != epoch || !view.window ||
          UIApplication.sharedApplication.applicationState != UIApplicationStateActive) return;
      NSURL *url = [NSURL URLWithString:link];
      if (!url) return;
      [UIApplication.sharedApplication openURL:url options:@{} completionHandler:^(BOOL success) {
        if (!success) [weak confirmExternal:nil epoch:epoch];
      }];
    }]];
  }
  [root presentViewController:dialog animated:YES completion:nil];
}
#endif

#if defined(SPINON_CAMERA) || defined(SPINON_HAPTIC) || defined(SPINON_FILE_PICKER)
- (void)replyAction:(int)kind status:(int)status {
  NSUInteger epoch = _epoch;
  dispatch_async(_render, ^{
    if (self->_app && self->_attached) {
      [self finish:epoch success:self->_app->replyAction(kind, status)];
    }
  });
}

#ifdef SPINON_CAMERA
- (void)deliverCamera {
  if (!_cameraResult || !self.window ||
      UIApplication.sharedApplication.applicationState != UIApplicationStateActive) return;
  [self replyAction:2 status:_cameraResult];
  _cameraResult = 0;
}

- (void)checkCamera {
  if (_cameraPending) return;
  switch ([AVCaptureDevice authorizationStatusForMediaType:AVMediaTypeVideo]) {
    case AVAuthorizationStatusAuthorized: _cameraResult = 3; break;
    case AVAuthorizationStatusDenied: _cameraResult = 4; break;
    case AVAuthorizationStatusRestricted: _cameraResult = 5; break;
    case AVAuthorizationStatusNotDetermined: {
      _cameraPending = YES;
      __weak SpinonView *weak = self;
      [AVCaptureDevice requestAccessForMediaType:AVMediaTypeVideo completionHandler:^(BOOL granted) {
        dispatch_async(dispatch_get_main_queue(), ^{
          SpinonView *view = weak;
          if (!view || !view->_cameraPending) return;
          view->_cameraPending = NO;
          AVAuthorizationStatus state = [AVCaptureDevice authorizationStatusForMediaType:AVMediaTypeVideo];
          view->_cameraResult = state == AVAuthorizationStatusDenied ? 4 :
              state == AVAuthorizationStatusRestricted ? 5 :
              granted && state == AVAuthorizationStatusAuthorized ? 3 : 2;
          [view deliverCamera];
        });
      }];
      return;
    }
    default: _cameraResult = 2;
  }
  [self deliverCamera];
}
#endif

#ifdef SPINON_FILE_PICKER
- (void)deliverFile {
  if (!_fileStatus || !self.window ||
      UIApplication.sharedApplication.applicationState != UIApplicationStateActive) return;
  NSUInteger epoch = _epoch;
  int code = _fileStatus;
  NSString *name = _fileName, *data = _fileData;
  _fileName = _fileData = nil;
  _fileStatus = 0;
  dispatch_async(_render, ^{
    if (self->_app && self->_attached) {
      [self finish:epoch success:self->_app->replyFile(code, name.UTF8String, data.UTF8String)];
    }
  });
}

- (void)chooseFile {
  UIViewController *root = self.window.rootViewController;
  if (_filePicker || _fileStatus || !root || root.presentedViewController) return;
  _filePicker = [SpinonFilePicker new];
  __weak SpinonView *weak = self;
  _filePicker.done = ^(int code, NSString *name, NSString *data) {
    SpinonView *view = weak;
    if (!view) return;
    view->_filePicker = nil;
    view->_fileStatus = code;
    view->_fileName = name;
    view->_fileData = data;
    [view deliverFile];
  };
  UIDocumentPickerViewController *picker = [[UIDocumentPickerViewController alloc]
      initForOpeningContentTypes:@[UTTypeData] asCopy:NO];
  picker.allowsMultipleSelection = NO;
  picker.delegate = _filePicker;
  picker.presentationController.delegate = _filePicker;
  [root presentViewController:picker animated:YES completion:nil];
}
#endif

- (void)performAction:(int)kind epoch:(NSUInteger)epoch {
  if (_epoch != epoch || !self.window) return;
  _waiting.clear();
  _pressing = 0;
  _ready = YES;
  if (!self.window.isKeyWindow || UIApplication.sharedApplication.applicationState != UIApplicationStateActive) return;
#ifdef SPINON_HAPTIC
  if (kind == 1) {
    UISelectionFeedbackGenerator *feedback = [UISelectionFeedbackGenerator new];
    [feedback selectionChanged];
    [self replyAction:1 status:1];
  }
#endif
#ifdef SPINON_CAMERA
  if (kind == 2) [self checkCamera];
#endif
#ifdef SPINON_FILE_PICKER
  if (kind == 3) [self chooseFile];
#endif
}
#endif

- (void)press:(CGPoint)p revision:(uint64_t)revision touch:(BOOL)touch {
  [self stopCoast];
  [self endEditing:YES];
  CGFloat scale = _scale;
  _ready = NO;
  NSUInteger epoch = ++_epoch;
  _pressing = touch ? epoch : 0;
  dispatch_async(_render, ^{
    // 이전 접근성 동작은 거절하고 단일 터치만 같은 버튼이 유지됐는지 확인한다.
    uint64_t current = self->_controlRevision.load();
    if (!revision || (revision != current &&
        !(touch && self->_app->sameButton(revision, current, p.x * scale, p.y * scale)))) {
      [self finish:epoch success:self->_lastDrawSucceeded more:NO];
      return;
    }
#if defined(SPINON_CAMERA) || defined(SPINON_HAPTIC) || defined(SPINON_FILE_PICKER)
    int action = revision == current ? self->_app->actionAt(p.x * scale, p.y * scale) : 0;
    if (action) {
      dispatch_async(dispatch_get_main_queue(), ^{ [self performAction:action epoch:epoch]; });
      return;
    }
#endif
#ifdef SPINON_EXTERNAL_LINKS
    if (const char *link = revision == current ? self->_app->external(p.x * scale, p.y * scale) : nullptr) {
      NSString *url = [NSString stringWithUTF8String:link];
      dispatch_async(dispatch_get_main_queue(), ^{ [self confirmExternal:url epoch:epoch]; });
      return;
    }
#endif
    [self finish:epoch success:self->_app->tap(p.x * scale, p.y * scale, revision, current, touch)];
  });
}
@end

@interface SpinonDelegate : UIResponder <UIApplicationDelegate>
@property(strong, nonatomic) UIWindow *window;
#ifdef SPINON_LINKS
@property(weak, nonatomic) SpinonView *linkTarget;
@property(nonatomic) BOOL activated;
#endif
@end

@implementation SpinonDelegate
#ifdef SPINON_LINKS
- (void)applicationDidBecomeActive:(UIApplication *)app { self.activated = YES; }

- (BOOL)application:(UIApplication *)app openURL:(NSURL *)url
            options:(NSDictionary<UIApplicationOpenURLOptionsKey,id> *)options {
  return [self.linkTarget receiveURL:url launch:!self.activated];
}
#endif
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
#ifdef SPINON_LINKS
  self.linkTarget = view;
  NSURL *link = options[UIApplicationLaunchOptionsURLKey];
  if (link) [view receiveURL:link launch:YES];
#endif
  [self.window makeKeyAndVisible];
  return YES;
}
@end

int main(int argc, char **argv) {
  @autoreleasepool { return UIApplicationMain(argc, argv, nil, @"SpinonDelegate"); }
}
