// Display only. The camera JPEG and the analysis pipeline never use this path.
#import <CoreImage/CoreImage.h>
#import <Foundation/Foundation.h>

// Called on a blocking worker. Both paths belong to the engine. No objects
// cross the FFI boundary, including on an unsupported camera or a decoding error.
int pelli_render_apple_raw(const char *source, const char *destination) {
    @autoreleasepool {
        @try {
            if (@available(macOS 12.0, *)) {
                NSURL *input = [NSURL fileURLWithFileSystemRepresentation:source isDirectory:NO relativeToURL:nil];
                NSURL *output = [NSURL fileURLWithFileSystemRepresentation:destination isDirectory:NO relativeToURL:nil];
                CIRAWFilter *raw = [CIRAWFilter filterWithImageURL:input];
                if (!raw) return 0;
                CGSize size = raw.nativeSize;
                CGFloat longest = MAX(size.width, size.height);
                if (longest <= 0) return 0;
                // Core Image applies the RAW orientation. Its previewImage can be
                // the same monochrome JPEG that the user is switching away from.
                raw.scaleFactor = MIN(1.0, 2560.0 / longest);
                CIImage *image = raw.outputImage;
                if (!image || CGRectIsEmpty(image.extent) || CGRectIsInfinite(image.extent)) return 0;
                static CIContext *context;
                static dispatch_once_t once;
                dispatch_once(&once, ^{
                    context = [CIContext contextWithOptions:@{kCIContextCacheIntermediates: @NO}];
                });
                CGColorSpaceRef srgb = CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
                if (!srgb) return 0;
                NSData *jpeg;
                @try {
                    jpeg = [context JPEGRepresentationOfImage:image colorSpace:srgb options:@{}];
                } @finally {
                    CGColorSpaceRelease(srgb);
                }
                return jpeg.length && [jpeg writeToURL:output options:NSDataWritingAtomic error:nil];
            }
        } @catch (NSException *exception) {
            return 0;
        }
        return 0;
    }
}
