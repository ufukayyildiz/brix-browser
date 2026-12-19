#import <AppKit/AppKit.h>
#import <WebKit/WebKit.h>
#import <objc/runtime.h>
#include <copyfile.h>
#include <stdlib.h>
#include <string.h>
#include <pwd.h>
#include <unistd.h>

// Preserve Wry's delegate behavior while retaining the native cancellation
// handles. All methods below run on WebKit's main thread.
@class BrixNavigationGuard;
@interface BrixDownloadGuard : NSObject <WKDownloadDelegate>
@property(nonatomic, weak) id<WKDownloadDelegate> original;
@property(nonatomic, weak) BrixNavigationGuard *owner;
@property(nonatomic) BOOL accepted;
@property(nonatomic) BOOL terminal;
@end

@interface BrixNavigationGuard : NSObject <WKNavigationDelegate>
@property(nonatomic, weak) id<WKNavigationDelegate> original;
@property(nonatomic, weak) WKWebView *view;
@property(nonatomic, strong) NSMutableArray<WKDownload *> *downloads;
@property(nonatomic) BOOL draining;
@property(nonatomic) BOOL cancellationComplete;
@property(nonatomic, copy) void (^cancelWaiter)(void);
@property(nonatomic, strong) NSAlert *approval;
@property(nonatomic) BOOL turkish;
- (void)completeCancellation;
- (void)requestApprovalForName:(NSString *)name host:(NSString *)host completion:(void (^)(BOOL))completion;
@end

static char navigationGuardKey, downloadGuardKey;
static BOOL approvalInProgress;
static NSTimeInterval approvalWindow;
static NSUInteger approvalCount;

// Enforce the app's policy in WKDownload itself, independently of ATS and
// navigation delegates. This callback also covers redirects after admission.
static BOOL httpsURL(NSURL *url) {
    return [url.scheme.lowercaseString isEqualToString:@"https"] && url.host.length
        && !url.user.length && !url.password.length;
}
static BOOL downloadURL(NSURL *url) {
    if (httpsURL(url)) return YES;
    if (![url.scheme.lowercaseString isEqualToString:@"blob"]) return NO;
    return httpsURL([NSURL URLWithString:[url.absoluteString substringFromIndex:5]]);
}

@implementation BrixDownloadGuard
- (BOOL)respondsToSelector:(SEL)selector {
    return [super respondsToSelector:selector] || [self.original respondsToSelector:selector];
}
- (id)forwardingTargetForSelector:(SEL)selector { return self.original; }
- (void)download:(WKDownload *)download willPerformHTTPRedirection:(NSHTTPURLResponse *)response
    newRequest:(NSURLRequest *)request decisionHandler:(void (^)(WKDownloadRedirectPolicy))decision {
    if (!self.owner || self.owner.draining || !httpsURL(request.URL)) {
        decision(WKDownloadRedirectPolicyCancel);
        return;
    }
    id<WKDownloadDelegate> original = self.original;
    if ([original respondsToSelector:_cmd]) {
        [original download:download willPerformHTTPRedirection:response newRequest:request decisionHandler:decision];
    } else decision(WKDownloadRedirectPolicyAllow);
}
- (void)download:(WKDownload *)download decideDestinationUsingResponse:(NSURLResponse *)response
    suggestedFilename:(NSString *)name completionHandler:(void (^)(NSURL *))completion {
    id<WKDownloadDelegate> original = self.original;
    BrixNavigationGuard *owner = self.owner;
    // No staging directory, destination or Rust transfer exists before approval.
    if (!original || !owner || owner.draining || !downloadURL(response.URL)) { completion(nil); return; }
    [owner requestApprovalForName:name host:response.URL.host ?: download.webView.URL.host completion:^(BOOL allowed) {
        if (!allowed || owner.draining || !self.owner) { completion(nil); return; }
        [original download:download decideDestinationUsingResponse:response suggestedFilename:name
            completionHandler:^(NSURL *destination) {
                if (destination && self.owner && !owner.draining) {
                    self.accepted = YES;
                    [owner.downloads addObject:download];
                    completion(destination);
                } else { completion(nil); }
            }];
    }];
}
- (void)downloadDidFinish:(WKDownload *)download {
    if (!self.accepted || self.terminal) return;
    self.terminal = YES;
    [self.owner.downloads removeObject:download];
    [self.original downloadDidFinish:download];
}
- (void)download:(WKDownload *)download didFailWithError:(NSError *)error resumeData:(NSData *)data {
    if (!self.accepted || self.terminal) return;
    self.terminal = YES;
    [self.owner.downloads removeObject:download];
    [self.original download:download didFailWithError:error resumeData:data];
}
@end

@implementation BrixNavigationGuard
- (void)requestApprovalForName:(NSString *)name host:(NSString *)host completion:(void (^)(BOOL))completion {
    NSWindow *window = self.view.window;
    NSTimeInterval now = NSProcessInfo.processInfo.systemUptime;
    if (now - approvalWindow >= 60) { approvalWindow = now; approvalCount = 0; }
    if (self.draining || approvalInProgress || approvalCount >= 10 || !window
        || self.view.hiddenOrHasHiddenAncestor || window.attachedSheet || !NSApp.isActive) {
        completion(NO); return;
    }
    approvalCount++;
    approvalInProgress = YES;
    NSAlert *alert = [NSAlert new];
    self.approval = alert;
    alert.messageText = self.turkish ? @"Dosya indirilsin mi?" : @"Download this file?";
    NSString *safeName = [[name componentsSeparatedByCharactersInSet:NSCharacterSet.controlCharacterSet] componentsJoinedByString:@""];
    if (safeName.length > 180) safeName = [safeName substringToIndex:180];
    alert.informativeText = [NSString stringWithFormat:@"%@\n%@", safeName, host ?: @""];
    [alert addButtonWithTitle:self.turkish ? @"Vazgeç" : @"Cancel"];
    [alert addButtonWithTitle:self.turkish ? @"İndir" : @"Download"];
    alert.buttons[0].keyEquivalent = @"\r";
    alert.buttons[1].keyEquivalent = @"";
    [alert beginSheetModalForWindow:window completionHandler:^(NSModalResponse result) {
        self.approval = nil;
        approvalInProgress = NO;
        completion(!self.draining && result == NSAlertSecondButtonReturn);
    }];
}
- (void)completeCancellation {
    self.cancellationComplete = YES;
    void (^callback)(void) = self.cancelWaiter;
    self.cancelWaiter = nil;
    if (callback) callback();
}
- (BOOL)respondsToSelector:(SEL)selector {
    return [super respondsToSelector:selector] || [self.original respondsToSelector:selector];
}
- (id)forwardingTargetForSelector:(SEL)selector { return self.original; }
- (void)guardDownload:(WKDownload *)download {
    BrixDownloadGuard *guard = [BrixDownloadGuard new];
    guard.original = download.delegate;
    guard.owner = self;
    objc_setAssociatedObject(download, &downloadGuardKey, guard, OBJC_ASSOCIATION_RETAIN_NONATOMIC);
    download.delegate = guard;
}
- (void)webView:(WKWebView *)view navigationAction:(WKNavigationAction *)action didBecomeDownload:(WKDownload *)download {
    [self.original webView:view navigationAction:action didBecomeDownload:download];
    [self guardDownload:download];
}
- (void)webView:(WKWebView *)view navigationResponse:(WKNavigationResponse *)response didBecomeDownload:(WKDownload *)download {
    [self.original webView:view navigationResponse:response didBecomeDownload:download];
    [self guardDownload:download];
}
@end

int brix_install_download_guard(void *pointer, int turkish) {
    WKWebView *view = (__bridge WKWebView *)pointer;
    BrixNavigationGuard *existing = objc_getAssociatedObject(view, &navigationGuardKey);
    if (existing) { existing.turkish = turkish != 0; return 1; }
    if (!view.navigationDelegate) return 0;
    BrixNavigationGuard *guard = [BrixNavigationGuard new];
    guard.original = view.navigationDelegate;
    guard.view = view;
    guard.turkish = turkish != 0;
    guard.downloads = [NSMutableArray new];
    objc_setAssociatedObject(view, &navigationGuardKey, guard, OBJC_ASSOCIATION_RETAIN_NONATOMIC);
    view.navigationDelegate = guard;
    return 1;
}

void brix_cancel_downloads(void *pointer, void (^completion)(void)) {
    WKWebView *view = (__bridge WKWebView *)pointer;
    BrixNavigationGuard *guard = objc_getAssociatedObject(view, &navigationGuardKey);
    if (!guard || guard.cancellationComplete) { completion(); return; }
    // Rust serializes callers and expires the previous receiver before retry.
    // Replacing its block keeps a stalled WebKit cancellation bounded.
    guard.cancelWaiter = completion;
    if (guard.draining) return;
    // Freeze admission on the same main-thread boundary as Requested callbacks.
    guard.draining = YES;
    if (guard.approval.window.sheetParent) {
        [guard.approval.window.sheetParent endSheet:guard.approval.window returnCode:NSAlertFirstButtonReturn];
    }
    NSArray<WKDownload *> *downloads = [guard.downloads copy];
    if (!downloads.count) { [guard completeCancellation]; return; }
    __block NSUInteger remaining = downloads.count;
    for (WKDownload *download in downloads) {
        [download cancel:^(NSData *resumeData) {
            // Never retain resumable request data or release files/permits
            // until WebKit acknowledges cancellation.
            [guard.downloads removeObject:download];
            if (--remaining == 0) [guard completeCancellation];
        }];
    }
}

static NSURL *fileURL(const char *path) {
    return [NSURL fileURLWithFileSystemRepresentation:path isDirectory:NO relativeToURL:nil];
}

// 1 = selected, 0 = cancelled, -1 = could not save the permission.
int brix_choose_download_folder(const char *bookmarkPath) {
    @autoreleasepool {
        NSOpenPanel *panel = [NSOpenPanel openPanel];
        panel.canChooseDirectories = YES;
        panel.canChooseFiles = NO;
        panel.canCreateDirectories = YES;
        panel.allowsMultipleSelection = NO;
        if ([panel runModal] != NSModalResponseOK) {
            return 0;
        }
        NSData *bookmark = [panel.URL bookmarkDataWithOptions:NSURLBookmarkCreationWithSecurityScope
            includingResourceValuesForKeys:nil relativeToURL:nil error:nil];
        NSURL *target = fileURL(bookmarkPath);
        if (!bookmark || ![bookmark writeToURL:target atomically:YES]) return -1;
        // A second copy survives an interrupted replacement or damaged primary.
        [bookmark writeToURL:[target URLByAppendingPathExtension:@"backup"] atomically:YES];
        [[NSFileManager defaultManager] setAttributes:@{NSFilePosixPermissions: @0600} ofItemAtPath:target.path error:nil];
        [[NSFileManager defaultManager] setAttributes:@{NSFilePosixPermissions: @0600} ofItemAtPath:[target.path stringByAppendingString:@".backup"] error:nil];
        return 1;
    }
}

// If a custom folder was chosen, keep its scope open until the caller releases it.
char *brix_download_folder(const char *bookmarkPath, void **scope) {
    @autoreleasepool {
        NSURL *bookmarkURL = fileURL(bookmarkPath);
        NSURL *backupURL = [bookmarkURL URLByAppendingPathExtension:@"backup"];
        NSFileManager *manager = [NSFileManager defaultManager];
        BOOL selected = [manager fileExistsAtPath:bookmarkURL.path] || [manager fileExistsAtPath:backupURL.path];
        for (NSURL *candidate in @[bookmarkURL, backupURL]) {
            NSData *bookmark = [NSData dataWithContentsOfURL:candidate];
            if (!bookmark) continue;
            BOOL stale = NO;
            NSURL *folder = [NSURL URLByResolvingBookmarkData:bookmark options:NSURLBookmarkResolutionWithSecurityScope | NSURLBookmarkResolutionWithoutUI
                relativeToURL:nil bookmarkDataIsStale:&stale error:nil];
            if (!folder || ![folder startAccessingSecurityScopedResource]) continue;
            if (stale) {
                NSData *renewed = [folder bookmarkDataWithOptions:NSURLBookmarkCreationWithSecurityScope
                    includingResourceValuesForKeys:nil relativeToURL:nil error:nil];
                if (renewed) bookmark = renewed;
            }
            [bookmark writeToURL:bookmarkURL atomically:YES];
            [bookmark writeToURL:backupURL atomically:YES];
            [manager setAttributes:@{NSFilePosixPermissions: @0600} ofItemAtPath:bookmarkURL.path error:nil];
            [manager setAttributes:@{NSFilePosixPermissions: @0600} ofItemAtPath:backupURL.path error:nil];
            *scope = (__bridge_retained void *)folder;
            const char *path = folder.fileSystemRepresentation;
            return path ? strdup(path) : NULL;
        }
        // An inaccessible custom choice is never silently replaced by default.
        if (selected) return NULL;
        // NSDownloadsDirectory resolves inside the sandbox container on macOS.
        // The Downloads entitlement covers the actual account's Downloads.
        struct passwd account, *found = NULL;
        char buffer[16384];
        if (getpwuid_r(getuid(), &account, buffer, sizeof(buffer), &found) != 0 || !found || !account.pw_dir) return NULL;
        NSURL *folder = [NSURL fileURLWithPath:[[NSString stringWithUTF8String:account.pw_dir] stringByAppendingPathComponent:@"Downloads"] isDirectory:YES];
        const char *path = folder.fileSystemRepresentation;
        return path ? strdup(path) : NULL;
    }
}

void brix_release_download_folder(void *scope) {
    @autoreleasepool {
        NSURL *folder = (__bridge_transfer NSURL *)scope;
        [folder stopAccessingSecurityScopedResource];
    }
}

// Preserve WebKit's extended attributes, including quarantine, during export.
int brix_copy_download(int source, int destination) {
    return fcopyfile(source, destination, NULL, COPYFILE_DATA | COPYFILE_XATTR);
}
