#import <CoreImage/CoreImage.h>
#import <Foundation/Foundation.h>

static NSData *renderJPEG(CIRAWFilter *raw) {
    CGSize size = raw.nativeSize;
    CGFloat longest = MAX(size.width, size.height);
    if (longest <= 0) return nil;
    raw.scaleFactor = MIN(1.0, 2560.0 / longest);
    CIImage *image = raw.outputImage;
    if (!image || CGRectIsEmpty(image.extent) || CGRectIsInfinite(image.extent)) return nil;
    static CIContext *context;
    static dispatch_once_t once;
    dispatch_once(&once, ^{
        context = [CIContext contextWithOptions:@{kCIContextCacheIntermediates: @NO}];
    });
    CGColorSpaceRef srgb = CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
    if (!srgb) return nil;
    @try {
        return [context JPEGRepresentationOfImage:image colorSpace:srgb options:@{}];
    } @finally {
        CGColorSpaceRelease(srgb);
    }
}

int pelli_render_apple_raw(const char *source, const char *destination) {
    @autoreleasepool {
        @try {
            if (@available(macOS 12.0, *)) {
                NSURL *input = [NSURL fileURLWithFileSystemRepresentation:source isDirectory:NO relativeToURL:nil];
                NSURL *output = [NSURL fileURLWithFileSystemRepresentation:destination isDirectory:NO relativeToURL:nil];
                CIRAWFilter *raw = [CIRAWFilter filterWithImageURL:input];
                if (!raw) return 0;
                NSData *jpeg = nil;
#if __MAC_OS_X_VERSION_MAX_ALLOWED >= 270000
                if (@available(macOS 27.0, *)) {
                    CIRAWDecoderVersion preferred = nil;
                    if ([raw.supportedDecoderVersions containsObject:CIRAWDecoderVersion9]) {
                        preferred = CIRAWDecoderVersion9;
                    } else if ([raw.supportedDecoderVersions containsObject:CIRAWDecoderVersion9DNG]) {
                        preferred = CIRAWDecoderVersion9DNG;
                    }
                    if (preferred) {
                        @try {
                            raw.decoderVersion = preferred;
                            jpeg = renderJPEG(raw);
                        } @catch (NSException *exception) {
                            jpeg = nil;
                        }
                        if (!jpeg.length) raw = [CIRAWFilter filterWithImageURL:input];
                    }
                }
#endif
                if (!jpeg.length && raw) jpeg = renderJPEG(raw);
                if (!jpeg.length) return 2;
                return [jpeg writeToURL:output options:NSDataWritingAtomic error:nil] ? 1 : 3;
            }
        } @catch (NSException *exception) {
            return 2;
        }
        return 0;
    }
}
