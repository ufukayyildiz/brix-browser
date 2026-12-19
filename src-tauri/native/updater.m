#import <Cocoa/Cocoa.h>
#import <Sparkle/Sparkle.h>
#import <Security/Security.h>

// The standard controller always targets NSBundle.mainBundle. No caller can
// supply an alternate application, executable, script, or destination path.
@interface BrixUpdateDelegate : NSObject <SPUUpdaterDelegate>
@end
@implementation BrixUpdateDelegate
- (NSString *)feedURLStringForUpdater:(SPUUpdater *)updater {
    (void)updater;
#if defined(__arm64__)
    return @"https://brix-browser-updates.devfox.workers.dev/appcast.xml?arch=aarch64";
#else
    return @"https://brix-browser-updates.devfox.workers.dev/appcast.xml?arch=x86_64";
#endif
}
@end

static SPUUpdater *updater;
static BrixUpdateDelegate *delegate;

int brix_updater_start(void) {
    NSCAssert([NSThread isMainThread], @"Updater requires the main thread");
    if (updater != nil) return 1;
    // Ad-hoc signatures have no Team ID. Hardened Runtime correctly refuses
    // their external framework; keep browsing available and never disable
    // library validation to work around missing distribution credentials.
    SecCodeRef code = NULL;
    CFDictionaryRef information = NULL;
    if (SecCodeCopySelf(kSecCSDefaultFlags, &code) != errSecSuccess) return 0;
    OSStatus status = SecCodeCopySigningInformation(code, kSecCSSigningInformation, &information);
    CFRelease(code);
    NSDictionary *signing = CFBridgingRelease(information);
    if (status != errSecSuccess || signing[(__bridge NSString *)kSecCodeInfoTeamIdentifier] == nil) return 0;
    NSString *path = [[NSBundle mainBundle].privateFrameworksPath stringByAppendingPathComponent:@"Sparkle.framework"];
    NSError *error = nil;
    if (![[NSBundle bundleWithPath:path] loadAndReturnError:&error]) {
        NSLog(@"Brix update framework unavailable: %@", error.localizedDescription);
        return 0;
    }
    Class updaterClass = NSClassFromString(@"SPUUpdater");
    Class driverClass = NSClassFromString(@"SPUStandardUserDriver");
    if (updaterClass == Nil || driverClass == Nil) return 0;

    NSBundle *host = NSBundle.mainBundle;
    SPUStandardUserDriver *driver = [[driverClass alloc] initWithHostBundle:host delegate:nil];
    delegate = [BrixUpdateDelegate new];
    SPUUpdater *candidate = [[updaterClass alloc] initWithHostBundle:host applicationBundle:host userDriver:driver delegate:delegate];
    if (![candidate startUpdater:&error]) {
        NSLog(@"Brix updater could not start: %@", error.localizedDescription);
        return 0;
    }
    updater = candidate;
    return 1;
}

int brix_updater_check(void) {
    NSCAssert([NSThread isMainThread], @"Updater requires the main thread");
    if (!updater.canCheckForUpdates) return 0;
    [updater checkForUpdates];
    return 1;
}
