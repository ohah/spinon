#pragma once
#import <UIKit/UIKit.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>
#include <cerrno>
#include <fcntl.h>
#include <sys/stat.h>
#include <unistd.h>

// 선택한 항목을 읽을 때만 접근 범위를 유지한다. JS에는 URI나 권한을 전달하지 않는다.
@interface SpinonFilePicker : NSObject <UIDocumentPickerDelegate, UIAdaptivePresentationControllerDelegate>
@property(nonatomic) BOOL reading;
@property(copy, nonatomic) void (^done)(int, NSString *, NSString *);
@end

@implementation SpinonFilePicker
- (void)finish:(int)code name:(NSString *)name data:(NSString *)data {
  void (^done)(int, NSString *, NSString *) = self.done;
  self.done = nil;
  if (done) done(code, name, data);
}
- (void)documentPickerWasCancelled:(UIDocumentPickerViewController *)picker {
  [self finish:3 name:@"" data:@""];
}
- (void)presentationControllerDidDismiss:(UIPresentationController *)presentation {
  if (!self.reading) [self finish:3 name:@"" data:@""];
}
- (void)documentPicker:(UIDocumentPickerViewController *)picker didPickDocumentsAtURLs:(NSArray<NSURL *> *)urls {
  if (urls.count != 1 || ![urls.firstObject isFileURL]) {
    [self finish:2 name:@"" data:@""];
    return;
  }
  if (self.reading || !self.done) return;
  self.reading = YES;
  NSURL *url = urls.firstObject;
  dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED, 0), ^{
    BOOL scoped = [url startAccessingSecurityScopedResource];
    __block int status = 2;
    __block NSString *name = @"", *data = @"";
    NSFileCoordinator *coordinator = [[NSFileCoordinator alloc] initWithFilePresenter:nil];
    [coordinator coordinateReadingItemAtURL:url options:NSFileCoordinatorReadingWithoutChanges
        error:nullptr byAccessor:^(NSURL *file) {
      constexpr size_t limit = 256 * 1024;
      if (![file isFileURL] || !file.fileSystemRepresentation) return;
      int fd = open(file.fileSystemRepresentation, O_RDONLY | O_NOFOLLOW | O_NONBLOCK | O_CLOEXEC);
      if (fd < 0) return;
      struct stat info = {};
      if (fstat(fd, &info) == 0 && S_ISREG(info.st_mode)) {
        NSMutableData *bytes = [NSMutableData dataWithLength:limit + 1];
        size_t size = 0;
        while (size <= limit) {
          ssize_t count = read(fd, (uint8_t *)bytes.mutableBytes + size, limit + 1 - size);
          if (count < 0 && errno == EINTR) continue;
          if (count < 0) break;
          if (count == 0) {
            bytes.length = size;
            NSString *label = url.lastPathComponent;
            if (!label.length || label.length > 255) label = @"file.bin";
            name = [[label dataUsingEncoding:NSUTF8StringEncoding] base64EncodedStringWithOptions:0] ?: @"";
            data = [bytes base64EncodedStringWithOptions:0];
            status = 1;
            break;
          }
          size += (size_t)count;
        }
        if (size > limit) status = 4;
      }
      close(fd);
    }];
    if (scoped) [url stopAccessingSecurityScopedResource];
    dispatch_async(dispatch_get_main_queue(), ^{ [self finish:status name:name data:data]; });
  });
}
@end
