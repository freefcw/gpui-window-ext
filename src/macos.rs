use crate::{OverlayLevel, OverlayOptions, WindowExtError};
use objc2::rc::Retained;
use objc2_app_kit::{
    NSFloatingWindowLevel, NSNormalWindowLevel, NSPopUpMenuWindowLevel, NSView, NSWindow,
    NSWindowCollectionBehavior,
};
use raw_window_handle::{RawDisplayHandle, RawWindowHandle};

fn native_window(window: RawWindowHandle) -> Result<Retained<NSWindow>, WindowExtError> {
    let RawWindowHandle::AppKit(handle) = window else {
        return Err(WindowExtError::UnsupportedPlatform("AppKit window handle"));
    };
    // SAFETY: `raw-window-handle` guarantees `ns_view` points to a valid `NSView` for the
    // duration of the borrow.
    let ns_view = unsafe { &*(handle.ns_view.as_ptr() as *const NSView) };
    ns_view.window().ok_or(WindowExtError::NoNativeWindow)
}

pub(crate) fn set_mouse_passthrough(
    window: RawWindowHandle,
    _display: RawDisplayHandle,
    passthrough: bool,
) -> Result<(), WindowExtError> {
    native_window(window)?.setIgnoresMouseEvents(passthrough);
    Ok(())
}

pub(crate) fn show_window(
    window: RawWindowHandle,
    _display: RawDisplayHandle,
) -> Result<(), WindowExtError> {
    native_window(window)?.makeKeyAndOrderFront(None);
    Ok(())
}

pub(crate) fn hide_window(
    window: RawWindowHandle,
    _display: RawDisplayHandle,
) -> Result<(), WindowExtError> {
    native_window(window)?.orderOut(None);
    Ok(())
}

pub(crate) fn is_window_visible(
    window: RawWindowHandle,
    _display: RawDisplayHandle,
) -> Result<bool, WindowExtError> {
    Ok(native_window(window)?.isVisible())
}

pub(crate) fn set_always_on_top(
    window: RawWindowHandle,
    _display: RawDisplayHandle,
    always_on_top: bool,
) -> Result<(), WindowExtError> {
    let level = if always_on_top {
        NSFloatingWindowLevel
    } else {
        NSNormalWindowLevel
    };
    native_window(window)?.setLevel(level);
    Ok(())
}

pub(crate) fn set_hides_on_deactivate(
    window: RawWindowHandle,
    _display: RawDisplayHandle,
    hides: bool,
) -> Result<(), WindowExtError> {
    native_window(window)?.setHidesOnDeactivate(hides);
    Ok(())
}

pub(crate) fn set_overlay_mode(
    window: RawWindowHandle,
    _display: RawDisplayHandle,
    options: OverlayOptions,
) -> Result<(), WindowExtError> {
    let ns_window = native_window(window)?;
    let level = match options.level {
        OverlayLevel::Floating => NSFloatingWindowLevel,
        OverlayLevel::PopUp => NSPopUpMenuWindowLevel,
    };
    ns_window.setLevel(level);
    ns_window.setIgnoresMouseEvents(options.mouse_passthrough);
    ns_window.setHidesOnDeactivate(options.hides_on_deactivate);

    if options.join_all_spaces {
        let behavior = ns_window.collectionBehavior()
            | NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary;
        ns_window.setCollectionBehavior(behavior);
    }

    if options.order_front_regardless {
        ns_window.orderFrontRegardless();
    }
    Ok(())
}
