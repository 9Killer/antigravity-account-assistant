// AppKit resolves SF and Chinese fallback glyphs at the requested optical size.
// All calls are made on the UI thread. Only the alpha mask leaves the pool.
use eframe::egui::*;
use objc2::{class, msg_send, rc::autoreleasepool, runtime::AnyObject};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
type Obj = *mut AnyObject;
pub(super) fn raster(
    ctx: &Context,
    s: &str,
    size: f32,
    bold: bool,
    mono: bool,
    symbol: bool,
) -> Option<(TextureHandle, Vec2)> {
    autoreleasepool(|_| unsafe {
        let scale = ctx.pixels_per_point() as f64;
        let pt = size as f64;
        let weight = if bold { 0.30f64 } else { 0.23f64 };
        let font: Obj = if mono {
            msg_send![class!(NSFont),monospacedDigitSystemFontOfSize:pt,weight:weight]
        } else {
            msg_send![class!(NSFont),systemFontOfSize:pt,weight:weight]
        };
        let attrs: Obj = msg_send![class!(NSDictionary),dictionaryWithObject:font,forKey:&*NSString::from_str("NSFont")];
        let string = NSString::from_str(s);
        let image: Obj = if symbol {
            msg_send![class!(NSImage),imageWithSystemSymbolName:&*string,accessibilityDescription:std::ptr::null::<AnyObject>()]
        } else {
            std::ptr::null_mut()
        };
        let extent: NSSize = if symbol {
            if image.is_null() {
                return None;
            }
            let dim: NSSize = msg_send![image, size];
            let k = (pt / dim.width).min(pt / dim.height);
            NSSize::new(dim.width * k, dim.height * k)
        } else {
            msg_send![&*string,sizeWithAttributes:attrs]
        };
        let w = (extent.width * scale).ceil() as isize;
        let h = (extent.height * scale).ceil() as isize;
        if !(1..=8192).contains(&w) || !(1..=512).contains(&h) {
            return None;
        }
        let alloc: Obj = msg_send![class!(NSBitmapImageRep), alloc];
        let rep: Obj = msg_send![alloc,initWithBitmapDataPlanes:std::ptr::null_mut::<*mut u8>(),pixelsWide:w,pixelsHigh:h,bitsPerSample:8isize,samplesPerPixel:4isize,hasAlpha:true,isPlanar:false,colorSpaceName:&*NSString::from_str("NSDeviceRGBColorSpace"),bytesPerRow:w*4,bitsPerPixel:32isize];
        if rep.is_null() {
            return None;
        }
        let _: Obj = msg_send![rep, autorelease];
        let gc: Obj = msg_send![class!(NSGraphicsContext),graphicsContextWithBitmapImageRep:rep];
        let data: *mut u8 = msg_send![rep, bitmapData];
        if gc.is_null() || data.is_null() {
            return None;
        }
        let (): () = msg_send![class!(NSGraphicsContext), saveGraphicsState];
        let (): () = msg_send![class!(NSGraphicsContext),setCurrentContext:gc];
        let transform: Obj = msg_send![class!(NSAffineTransform), transform];
        let (): () = msg_send![transform,scaleBy:scale];
        let (): () = msg_send![transform, concat];
        let origin = NSPoint::new(0., 0.);
        if symbol {
            let (): () = msg_send![image,drawInRect:NSRect::new(origin,extent)];
        } else {
            let (): () = msg_send![&*string,drawAtPoint:origin,withAttributes:attrs];
        }
        let (): () = msg_send![class!(NSGraphicsContext), restoreGraphicsState];
        let bytes = std::slice::from_raw_parts(data, (w * h * 4) as usize);
        let mask = ColorImage {
            size: [w as usize, h as usize],
            pixels: bytes
                .chunks_exact(4)
                .map(|p| Color32::from_rgba_premultiplied(p[3], p[3], p[3], p[3]))
                .collect(),
        };
        Some((
            ctx.load_texture("system label", mask, TextureOptions::LINEAR),
            vec2(w as f32 / scale as f32, h as f32 / scale as f32),
        ))
    })
}

pub(super) fn reduce_motion() -> bool {
    // NSWorkspace is queried only by the main UI thread.
    unsafe {
        let workspace: Obj = msg_send![class!(NSWorkspace), sharedWorkspace];
        msg_send![workspace, accessibilityDisplayShouldReduceMotion]
    }
}
