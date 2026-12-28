use crate::{OverlayOptions, WindowExtError};
use raw_window_handle::{RawDisplayHandle, RawWindowHandle};

pub(crate) fn set_mouse_passthrough(
    _window: RawWindowHandle,
    _display: RawDisplayHandle,
    _passthrough: bool,
) -> Result<(), WindowExtError> {
    Err(WindowExtError::UnsupportedPlatform("set_mouse_passthrough"))
}

pub(crate) fn show_window(
    _window: RawWindowHandle,
    _display: RawDisplayHandle,
) -> Result<(), WindowExtError> {
    Err(WindowExtError::UnsupportedPlatform("show_window"))
}

pub(crate) fn hide_window(
    _window: RawWindowHandle,
    _display: RawDisplayHandle,
) -> Result<(), WindowExtError> {
    Err(WindowExtError::UnsupportedPlatform("hide_window"))
}

pub(crate) fn is_window_visible(
    _window: RawWindowHandle,
    _display: RawDisplayHandle,
) -> Result<bool, WindowExtError> {
    Err(WindowExtError::UnsupportedPlatform("is_window_visible"))
}

pub(crate) fn set_always_on_top(
    _window: RawWindowHandle,
    _display: RawDisplayHandle,
    _always_on_top: bool,
) -> Result<(), WindowExtError> {
    Err(WindowExtError::UnsupportedPlatform("set_always_on_top"))
}

pub(crate) fn set_hides_on_deactivate(
    _window: RawWindowHandle,
    _display: RawDisplayHandle,
    _hides: bool,
) -> Result<(), WindowExtError> {
    Ok(())
}

pub(crate) fn set_overlay_mode(
    _window: RawWindowHandle,
    _display: RawDisplayHandle,
    _options: OverlayOptions,
) -> Result<(), WindowExtError> {
    Err(WindowExtError::UnsupportedPlatform("set_overlay_mode"))
}
