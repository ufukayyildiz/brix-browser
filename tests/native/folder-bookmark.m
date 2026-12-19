#import "../../src-tauri/native/download-folder.m"
int main(void) { @autoreleasepool {
 NSString *directory=[NSTemporaryDirectory() stringByAppendingPathComponent:NSUUID.UUID.UUIDString];
 NSFileManager *manager=NSFileManager.defaultManager;[manager createDirectoryAtPath:directory withIntermediateDirectories:YES attributes:nil error:nil];
 NSString *bookmark=[directory stringByAppendingPathComponent:@"choice.bookmark"];
 void *scope=NULL;char *folder=brix_download_folder(bookmark.fileSystemRepresentation,&scope);
 struct passwd *account=getpwuid(getuid());NSString *expected=[[NSString stringWithUTF8String:account->pw_dir] stringByAppendingPathComponent:@"Downloads"];
 if(!folder||![[NSString stringWithUTF8String:folder] isEqualToString:expected])return 1;
 free(folder);
 [@"unreadable permission" writeToFile:bookmark atomically:YES encoding:NSUTF8StringEncoding error:nil];
 if(brix_download_folder(bookmark.fileSystemRepresentation,&scope)!=NULL)return 2;
 [manager removeItemAtPath:bookmark error:nil];
 [@"unreadable backup" writeToFile:[bookmark stringByAppendingString:@".backup"] atomically:YES encoding:NSUTF8StringEncoding error:nil];
 if(brix_download_folder(bookmark.fileSystemRepresentation,&scope)!=NULL)return 3;
 [manager removeItemAtPath:directory error:nil];
 puts("Folder checks passed: actual Downloads default; failed primary or backup never silently changes the destination.");
 } return 0; }
