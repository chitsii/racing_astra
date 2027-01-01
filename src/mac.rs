//! Small pieces of AppKit that winit does not provide.
use objc2::{
    AnyThread, MainThreadMarker, MainThreadOnly,
    rc::{Retained, autoreleasepool},
};
use objc2_app_kit::{
    NSAlert, NSAutoresizingMaskOptions, NSBitmapImageRep, NSDeviceRGBColorSpace, NSImage,
    NSImageScaling, NSImageView, NSPasteboard, NSPasteboardTypeString, NSView,
};
use objc2_foundation::{NSSize, NSString};
use winit::{
    raw_window_handle::{HasWindowHandle, RawWindowHandle},
    window::Window,
};

pub fn copy_code(code: &str) -> bool {
    let board = NSPasteboard::generalPasteboard();
    board.clearContents();
    // The system declares this immutable constant for the lifetime of AppKit.
    board.setString_forType(&NSString::from_str(code), unsafe { NSPasteboardTypeString })
}

pub fn paste_code() -> Option<String> {
    NSPasteboard::generalPasteboard()
        .stringForType(unsafe { NSPasteboardTypeString })
        .map(|text| text.to_string())
}

pub fn show_error(message: &str) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    autoreleasepool(|_| {
        let alert = NSAlert::new(mtm);
        alert.setMessageText(&NSString::from_str("ASTRA / AIRBORNE"));
        alert.setInformativeText(&NSString::from_str(message));
        alert.runModal();
    });
}

/// AppKit presents the loading card while the Metal pipelines compile.
/// The temporary view lives on the UI thread and owns its pixel storage.
pub struct Splash(Retained<NSImageView>);

impl Splash {
    pub fn attach(window: &Window) -> Option<Self> {
        let mtm = MainThreadMarker::new()?;
        let handle = window.window_handle().ok()?;
        let RawWindowHandle::AppKit(app) = handle.as_raw() else {
            return None;
        };
        // winit guarantees a valid NSView for the lifetime of this handle.
        let parent = unsafe { app.ns_view.cast::<NSView>().as_ref() };
        let view = NSImageView::initWithFrame(NSImageView::alloc(mtm), parent.bounds());
        view.setAutoresizingMask(
            NSAutoresizingMaskOptions::ViewWidthSizable
                | NSAutoresizingMaskOptions::ViewHeightSizable,
        );
        view.setImageScaling(NSImageScaling::ScaleProportionallyUpOrDown);
        parent.addSubview(&view);
        Some(Self(view))
    }

    pub fn paint(&self, pixels: &[u32], width: usize, height: usize) {
        // Give AppKit a fresh buffer, as compositing the previous frame can
        // still be in progress. The boot card uses packed 0x00RRGGBB pixels.
        let bitmap = unsafe {
            NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
                NSBitmapImageRep::alloc(), std::ptr::null_mut(), width as isize, height as isize,
                8, 4, true, false, NSDeviceRGBColorSpace, (width * 4) as isize, 32,
            )
        };
        let Some(bitmap) = bitmap else { return };
        let data = bitmap.bitmapData();
        if data.is_null() || bitmap.bytesPerRow() != (width * 4) as isize {
            return;
        }
        // The non-planar representation above owns exactly height rows.
        let out = unsafe { std::slice::from_raw_parts_mut(data, width * height * 4) };
        for (pixel, &v) in out.chunks_exact_mut(4).zip(pixels) {
            pixel.copy_from_slice(&[(v >> 16) as u8, (v >> 8) as u8, v as u8, 255]);
        }
        let image = NSImage::initWithSize(NSImage::alloc(), NSSize::new(width as _, height as _));
        image.addRepresentation(&bitmap);
        self.0.setImage(Some(&image));
    }
}

impl Drop for Splash {
    fn drop(&mut self) {
        self.0.removeFromSuperview();
    }
}
