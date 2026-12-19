// Functional checks for the production delegate. No bypass payloads or load tests.
#import "../../src-tauri/native/download-folder.m"

static void check(BOOL condition, NSString *message) {
    if (!condition) { NSLog(@"FAIL: %@", message); exit(1); }
}

@interface TestDownload : NSObject
@property(nonatomic, weak) id<WKDownloadDelegate> delegate;
@end
@implementation TestDownload
@end

@interface TestReceiver : NSObject <WKDownloadDelegate>
@property(nonatomic) NSUInteger destinations;
@property(nonatomic) NSUInteger redirects;
@property(nonatomic) BOOL denyRedirect;
@property(nonatomic, strong) NSURL *destination;
@property(nonatomic, copy) void (^finished)(BOOL);
@end
@implementation TestReceiver
- (void)download:(WKDownload *)download decideDestinationUsingResponse:(NSURLResponse *)response suggestedFilename:(NSString *)name completionHandler:(void (^)(NSURL *))completion {
    self.destinations++;
    check(httpsURL(response.URL), @"final response remains HTTPS");
    completion(self.destination);
}
- (void)download:(WKDownload *)download willPerformHTTPRedirection:(NSHTTPURLResponse *)response newRequest:(NSURLRequest *)request decisionHandler:(void (^)(WKDownloadRedirectPolicy))decision {
    self.redirects++;
    decision(self.denyRedirect ? WKDownloadRedirectPolicyCancel : WKDownloadRedirectPolicyAllow);
}
- (void)downloadDidFinish:(WKDownload *)download { if (self.finished) self.finished(YES); }
- (void)download:(WKDownload *)download didFailWithError:(NSError *)error resumeData:(NSData *)data { if (self.finished) self.finished(NO); }
@end

@interface TestGuard : BrixNavigationGuard
@property(nonatomic) BOOL allow;
@property(nonatomic) NSUInteger approvals;
@property(nonatomic, copy) void (^denied)(void);
@end
@implementation TestGuard
- (void)requestApprovalForName:(NSString *)name host:(NSString *)host completion:(void (^)(BOOL))completion {
    self.approvals++;
    completion(self.allow);
    if (!self.allow && self.denied) self.denied();
}
@end

static void unitChecks(void) {
    TestGuard *owner = [TestGuard new]; owner.downloads = [NSMutableArray new];
    TestReceiver *receiver = [TestReceiver new];
    receiver.destination = [NSURL fileURLWithPath:@"/tmp/unused-native-test-destination"];
    BrixDownloadGuard *guard = [BrixDownloadGuard new]; guard.owner = owner; guard.original = receiver;
    TestDownload *download = [TestDownload new];
    NSHTTPURLResponse *redirect = [[NSHTTPURLResponse alloc] initWithURL:[NSURL URLWithString:@"https://example.com/start"] statusCode:302 HTTPVersion:@"HTTP/1.1" headerFields:@{}];
    for (NSString *value in @[@"https://example.com/file", @"http://example.com/file", @"file:///tmp/file", @"https://user:pass@example.com/file"]) {
        NSURL *url = [NSURL URLWithString:value];
        __block NSInteger result = -1;
        NSUInteger before = receiver.redirects;
        [guard download:(WKDownload *)download willPerformHTTPRedirection:redirect newRequest:[NSURLRequest requestWithURL:url] decisionHandler:^(WKDownloadRedirectPolicy policy) { result = policy; }];
        BOOL allowed = httpsURL(url);
        check(result == (allowed ? WKDownloadRedirectPolicyAllow : WKDownloadRedirectPolicyCancel), @"redirect policy result");
        check(receiver.redirects == before + (allowed ? 1 : 0), @"rejected URL never forwarded");
    }
    receiver.denyRedirect = YES;
    __block NSInteger result = -1;
    [guard download:(WKDownload *)download willPerformHTTPRedirection:redirect newRequest:[NSURLRequest requestWithURL:[NSURL URLWithString:@"https://example.com/file"]] decisionHandler:^(WKDownloadRedirectPolicy policy) { result = policy; }];
    check(result == WKDownloadRedirectPolicyCancel, @"upstream refusal preserved");
    NSURLResponse *response = [[NSURLResponse alloc] initWithURL:[NSURL URLWithString:@"https://example.com/file"] MIMEType:@"text/plain" expectedContentLength:35 textEncodingName:nil];
    __block NSUInteger completions = 0;
    [guard download:(WKDownload *)download decideDestinationUsingResponse:response suggestedFilename:@"test.txt" completionHandler:^(NSURL *url) { completions++; check(url == nil, @"denial has no destination"); }];
    check(completions == 1 && receiver.destinations == 0 && owner.downloads.count == 0, @"no file admission before consent");
    owner.allow = YES;
    [guard download:(WKDownload *)download decideDestinationUsingResponse:response suggestedFilename:@"test.txt" completionHandler:^(NSURL *url) { completions++; check([url isEqual:receiver.destination], @"approved destination forwarded"); }];
    check(completions == 2 && receiver.destinations == 1 && owner.downloads.count == 1, @"one approval admits one transfer");
    [guard downloadDidFinish:(WKDownload *)download];
    [guard downloadDidFinish:(WKDownload *)download];
    check(owner.downloads.count == 0, @"terminal callbacks release transfer once");
    owner.draining = YES;
    [guard download:(WKDownload *)download decideDestinationUsingResponse:response suggestedFilename:@"test.txt" completionHandler:^(NSURL *url) { check(url == nil, @"draining cancels admission"); }];
    check(receiver.destinations == 1, @"closed view cannot admit another transfer");
    puts("Native download checks passed: HTTPS redirects, upstream refusal, explicit consent, cancellation, no pre-consent destination.");
}

@interface RuntimeChecks : NSObject <NSApplicationDelegate>
@property(nonatomic, strong) NSWindow *window;
@property(nonatomic, strong) WKWebView *view;
@property(nonatomic, strong) BrixNavigationGuard *guard;
@property(nonatomic, strong) TestReceiver *receiver;
@property(nonatomic, strong) NSMutableArray *results;
@property(nonatomic, strong) NSURL *origin;
@property(nonatomic, strong) NSURL *directory;
@property(nonatomic) NSUInteger index;
@end

@implementation RuntimeChecks
- (void)finish {
    NSData *bytes = [NSJSONSerialization dataWithJSONObject:self.results options:NSJSONWritingPrettyPrinted error:nil];
    [bytes writeToURL:[self.directory URLByAppendingPathComponent:@"results.json"] atomically:YES];
    [NSApp terminate:nil];
}
- (void)next {
    if (self.index == 4) { [self finish]; return; }
    if (self.index == 3 && !NSApp.isActive) {
        self.window.title = @"Brix Download Check — waiting for foreground";
        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 200 * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{ [self next]; });
        return;
    }
    self.window.title = @"Brix Download Functional Check";
    NSUInteger index = self.index;
    BOOL allowed = index == 1 || index == 2;
    self.guard = [TestGuard new]; ((TestGuard *)self.guard).allow = allowed; self.guard.view = self.view;
    self.guard.downloads = [NSMutableArray new];
    self.receiver = [TestReceiver new];
    self.receiver.destination = [self.directory URLByAppendingPathComponent:[NSString stringWithFormat:@"download-%lu.txt", (unsigned long)index]];
    __weak RuntimeChecks *weak = self;
    void (^done)(BOOL) = ^(BOOL success) {
        RuntimeChecks *test = weak;
        if (!test || test.index != index) return;
        BOOL exists = [NSFileManager.defaultManager fileExistsAtPath:test.receiver.destination.path];
        check(success == allowed && exists == allowed, @"native WebKit file result follows consent");
        check(test.receiver.destinations == (allowed ? 1 : 0), @"destination count follows consent");
        if (index == 2) check(test.receiver.redirects == 1, @"native HTTPS redirect reaches guarded delegate");
        if (allowed) check([[NSString stringWithContentsOfURL:test.receiver.destination encoding:NSUTF8StringEncoding error:nil] isEqualToString:@"Brix controlled functional download.\n"], @"tiny file contents");
        NSArray *names = @[@"automatic request denied without consent", @"approved tiny download", @"approved HTTPS redirect", @"real native approval sheet and cancellation"];
        [test.results addObject:@{@"case": names[index], @"passed":@YES, @"destinations":@(test.receiver.destinations), @"redirects":@(test.receiver.redirects)}];
        test.index++;
        dispatch_async(dispatch_get_main_queue(), ^{ [test next]; });
    };
    self.receiver.finished = done;
    ((TestGuard *)self.guard).denied = ^{ dispatch_async(dispatch_get_main_queue(), ^{ done(NO); }); };
    if (index == 3) {
        self.view.navigationDelegate = (id<WKNavigationDelegate>)self.receiver;
        check(brix_install_download_guard((__bridge void *)self.view, 0), @"production guard installs");
        self.guard = objc_getAssociatedObject(self.view, &navigationGuardKey);
        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 5 * NSEC_PER_SEC), dispatch_get_main_queue(), ^{
            NSLog(@"Native sheet state: active=%d hidden=%d window=%@ attached=%@ approval=%@ destinations=%lu", NSApp.isActive, self.view.hiddenOrHasHiddenAncestor, self.view.window, self.view.window.attachedSheet, self.guard.approval, (unsigned long)self.receiver.destinations);
            check(self.guard.approval.window.sheetParent != nil, @"real approval sheet displayed before file admission");
            check(self.receiver.destinations == 0, @"sheet waits without a destination");
            check([self.guard.approval.buttons[0].title isEqualToString:@"Cancel"], @"safe default action is Cancel");
            brix_cancel_downloads((__bridge void *)self.view, ^{
                dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 100 * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{
                    check(self.guard.approval == nil, @"cancellation dismisses pending approval");
                    done(NO);
                });
            });
        });
    }
    NSString *path = index == 2 ? @"redirect" : @"tiny.txt";
    NSURL *url = [NSURL URLWithString:path relativeToURL:self.origin].absoluteURL;
    [self.view startDownloadUsingRequest:[NSURLRequest requestWithURL:url] completionHandler:^(WKDownload *download) {
        download.delegate = self.receiver;
        [self.guard guardDownload:download];
    }];
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 20 * NSEC_PER_SEC), dispatch_get_main_queue(), ^{ if (self.index == index) { NSLog(@"Native runtime timeout: %lu",(unsigned long)index); exit(2); } });
}
- (void)applicationDidFinishLaunching:(NSNotification *)notification {
    self.results = [NSMutableArray new];
    self.directory = [NSURL fileURLWithPath:[NSHomeDirectory() stringByAppendingPathComponent:@"Library/Application Support/com.brix.browser.downloadcheck"] isDirectory:YES];
    [NSFileManager.defaultManager createDirectoryAtURL:self.directory withIntermediateDirectories:YES attributes:@{NSFilePosixPermissions:@0700} error:nil];
    for (NSUInteger i=0;i<4;i++) [NSFileManager.defaultManager removeItemAtURL:[self.directory URLByAppendingPathComponent:[NSString stringWithFormat:@"download-%lu.txt",(unsigned long)i]] error:nil];
    [NSFileManager.defaultManager removeItemAtURL:[self.directory URLByAppendingPathComponent:@"results.json"] error:nil];
    WKWebViewConfiguration *config = [WKWebViewConfiguration new]; config.websiteDataStore = WKWebsiteDataStore.nonPersistentDataStore;
    self.view = [[WKWebView alloc] initWithFrame:NSMakeRect(0,0,640,480) configuration:config];
    self.window = [[NSWindow alloc] initWithContentRect:NSMakeRect(100,100,640,480) styleMask:NSWindowStyleMaskTitled | NSWindowStyleMaskClosable backing:NSBackingStoreBuffered defer:NO];
    self.window.title = @"Brix Download Functional Check"; self.window.contentView = self.view;
    [self.window makeKeyAndOrderFront:nil];
    [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
    [NSApp activateIgnoringOtherApps:YES];
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 180 * NSEC_PER_SEC), dispatch_get_main_queue(), ^{ NSLog(@"Runtime checks timed out waiting for foreground"); exit(2); });
    [self next];
}
@end

int main(int argc, const char **argv) {
    @autoreleasepool {
        unitChecks();
        if (argc == 1) return 0;
        NSURL *origin = [NSURL URLWithString:[NSString stringWithUTF8String:argv[1]]];
        check(httpsURL(origin) && [origin.path isEqualToString:@"/"], @"runtime needs an owned HTTPS fixture origin ending in slash");
        [NSApplication sharedApplication];
        RuntimeChecks *test = [RuntimeChecks new]; test.origin = origin;
        NSApp.delegate = test;
        [NSApp run];
    }
    return 0;
}
