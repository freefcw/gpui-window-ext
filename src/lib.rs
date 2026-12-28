//! Zero-fork desktop window management extensions for official [GPUI](https://github.com/zed-industries/gpui) 0.3.
//!
//! This crate layers cross-platform desktop window controls on top of standard
//! [`raw_window_handle`] 0.6 handles (which `gpui::Window` implements out of the box),
//! without patching or forking GPUI:
//!
//! - Click-through / mouse passthrough (`set_mouse_passthrough`)
//! - Window visibility toggling (`show_window`, `hide_window`, `is_window_visible`)
//! - Floating / always-on-top z-order (`set_always_on_top`)
//! - macOS deactivation persistence (`set_hides_on_deactivate`)
//! - Overlay preset configuration (`set_overlay_mode`)
//!
//! # GPUI Quick Start
//!
//! ```rust,no_run
//! use gpui::Window;
//! use gpui_window_ext::{GpuiWindowDesktopExt, OverlayOptions};
//!
//! fn configure_overlay(window: &Window) -> Result<(), gpui_window_ext::WindowExtError> {
//!     window.set_overlay_mode(OverlayOptions::click_through())?;
//!     Ok(())
//! }
//! ```

use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use thiserror::Error;

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(not(any(
    target_os = "macos",
    target_os = "linux",
    target_os = "freebsd",
    target_os = "windows"
)))]
mod unsupported;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
use linux as platform;
#[cfg(target_os = "macos")]
use macos as platform;
#[cfg(not(any(
    target_os = "macos",
    target_os = "linux",
    target_os = "freebsd",
    target_os = "windows"
)))]
use unsupported as platform;
#[cfg(target_os = "windows")]
use windows as platform;

/// Errors returned by desktop window extension operations.
#[derive(Debug, Error)]
pub enum WindowExtError {
    /// Extracting the underlying `raw-window-handle` failed.
    #[error("failed to obtain raw window handle: {0}")]
    Handle(#[from] raw_window_handle::HandleError),

    /// The raw handle had no associated native window (e.g., an unattached `NSView`).
    #[error("native window is not attached to the handle")]
    NoNativeWindow,

    /// The operation cannot be performed generically on Wayland without compositor support.
    #[error("{0} is not supported via raw Wayland handles on this compositor")]
    UnsupportedOnWayland(&'static str),

    /// The current OS or windowing backend does not support this operation.
    #[error("{0} is not supported on this platform")]
    UnsupportedPlatform(&'static str),

    /// A native platform API call failed.
    #[error("platform error: {0}")]
    Platform(String),
}

/// Stacking level for an overlay window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OverlayLevel {
    /// Floating utility level above regular windows (`NSFloatingWindowLevel` / `HWND_TOPMOST`).
    #[default]
    Floating,
    /// Pop-up / menu-bar level above normal floating windows (`NSPopUpMenuWindowLevel` on macOS).
    PopUp,
}

/// Configuration for [`WindowDesktopExt::set_overlay_mode`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverlayOptions {
    /// Stacking level for the overlay window.
    pub level: OverlayLevel,
    /// When `true`, pointer events pass through the window to whatever is underneath.
    pub mouse_passthrough: bool,
    /// macOS: when `false` (default), `NSPanel`/overlay windows remain visible when the app loses focus.
    pub hides_on_deactivate: bool,
    /// macOS: join all spaces and allow appearing above fullscreen spaces.
    pub join_all_spaces: bool,
    /// X11 / Windows: exclude the overlay window from taskbar and window switcher lists.
    pub skip_taskbar: bool,
    /// macOS: immediately bring the window to the front without stealing focus.
    pub order_front_regardless: bool,
}

impl Default for OverlayOptions {
    fn default() -> Self {
        Self {
            level: OverlayLevel::Floating,
            mouse_passthrough: false,
            hides_on_deactivate: false,
            join_all_spaces: true,
            skip_taskbar: true,
            order_front_regardless: false,
        }
    }
}

impl OverlayOptions {
    /// Preset for a non-interactive, click-through HUD or annotation overlay.
    pub fn click_through() -> Self {
        Self {
            mouse_passthrough: true,
            ..Self::default()
        }
    }

    /// Preset for an interactive tray popover or floating panel that stays visible on deactivate.
    pub fn tray_popover() -> Self {
        Self {
            level: OverlayLevel::PopUp,
            mouse_passthrough: false,
            hides_on_deactivate: false,
            join_all_spaces: true,
            skip_taskbar: true,
            order_front_regardless: true,
        }
    }
}

/// Cross-platform desktop window operations built on [`raw_window_handle`] 0.6.
///
/// Implemented automatically for every type implementing [`HasWindowHandle`] and
/// [`HasDisplayHandle`], including `gpui::Window`.
pub trait WindowDesktopExt {
    /// Enable or disable mouse passthrough (click-through).
    ///
    /// On Linux Wayland, raw handles cannot safely mutate another client's Wayland
    /// event queue; for `gpui::Window`, prefer [`GpuiWindowDesktopExt::set_mouse_passthrough`],
    /// which delegates to GPUI's built-in `Window::set_input_region`.
    fn set_mouse_passthrough(&self, passthrough: bool) -> Result<(), WindowExtError>;

    /// Show the window and bring it to the front.
    fn show_window(&self) -> Result<(), WindowExtError>;

    /// Hide the window without closing or destroying it.
    fn hide_window(&self) -> Result<(), WindowExtError>;

    /// Query whether the underlying native window is currently visible.
    fn is_window_visible(&self) -> Result<bool, WindowExtError>;

    /// Keep the window floating above regular windows (`true`) or restore normal z-order (`false`).
    fn set_always_on_top(&self, always_on_top: bool) -> Result<(), WindowExtError>;

    /// Configure whether the window automatically hides when the application deactivates.
    ///
    /// On macOS, setting this to `false` prevents `NSPanel`-backed popup/overlay windows from
    /// disappearing when focus moves to another application. No-op on Linux and Windows.
    fn set_hides_on_deactivate(&self, hides: bool) -> Result<(), WindowExtError>;

    /// Apply a combined overlay window configuration (floating level, passthrough, taskbar skip,
    /// and macOS spaces/deactivation behavior).
    fn set_overlay_mode(&self, options: OverlayOptions) -> Result<(), WindowExtError>;
}

impl<T: HasWindowHandle + HasDisplayHandle + ?Sized> WindowDesktopExt for T {
    fn set_mouse_passthrough(&self, passthrough: bool) -> Result<(), WindowExtError> {
        let window_handle = self.window_handle()?;
        let display_handle = self.display_handle()?;
        platform::set_mouse_passthrough(
            window_handle.as_raw(),
            display_handle.as_raw(),
            passthrough,
        )
    }

    fn show_window(&self) -> Result<(), WindowExtError> {
        let window_handle = self.window_handle()?;
        let display_handle = self.display_handle()?;
        platform::show_window(window_handle.as_raw(), display_handle.as_raw())
    }

    fn hide_window(&self) -> Result<(), WindowExtError> {
        let window_handle = self.window_handle()?;
        let display_handle = self.display_handle()?;
        platform::hide_window(window_handle.as_raw(), display_handle.as_raw())
    }

    fn is_window_visible(&self) -> Result<bool, WindowExtError> {
        let window_handle = self.window_handle()?;
        let display_handle = self.display_handle()?;
        platform::is_window_visible(window_handle.as_raw(), display_handle.as_raw())
    }

    fn set_always_on_top(&self, always_on_top: bool) -> Result<(), WindowExtError> {
        let window_handle = self.window_handle()?;
        let display_handle = self.display_handle()?;
        platform::set_always_on_top(
            window_handle.as_raw(),
            display_handle.as_raw(),
            always_on_top,
        )
    }

    fn set_hides_on_deactivate(&self, hides: bool) -> Result<(), WindowExtError> {
        let window_handle = self.window_handle()?;
        let display_handle = self.display_handle()?;
        platform::set_hides_on_deactivate(window_handle.as_raw(), display_handle.as_raw(), hides)
    }

    fn set_overlay_mode(&self, options: OverlayOptions) -> Result<(), WindowExtError> {
        let window_handle = self.window_handle()?;
        let display_handle = self.display_handle()?;
        platform::set_overlay_mode(window_handle.as_raw(), display_handle.as_raw(), options)
    }
}

/// GPUI-specific convenience extension on [`gpui::Window`].
///
/// Identical to [`WindowDesktopExt`], except that on Linux Wayland
/// [`set_mouse_passthrough`](Self::set_mouse_passthrough) uses GPUI's native
/// `Window::set_input_region` so click-through works on both X11 and Wayland.
#[cfg(feature = "gpui")]
pub trait GpuiWindowDesktopExt {
    /// Enable or disable mouse passthrough on macOS, Windows, Linux X11, and Linux Wayland.
    fn set_mouse_passthrough(&self, passthrough: bool) -> Result<(), WindowExtError>;

    /// Show the window and bring it to the front.
    fn show_window(&self) -> Result<(), WindowExtError>;

    /// Hide the window without destroying it.
    fn hide_window(&self) -> Result<(), WindowExtError>;

    /// Query whether the underlying native window is currently visible.
    fn is_window_visible(&self) -> Result<bool, WindowExtError>;

    /// Toggle always-on-top z-order.
    fn set_always_on_top(&self, always_on_top: bool) -> Result<(), WindowExtError>;

    /// Configure whether the window hides on app deactivation (macOS `NSWindow`/`NSPanel`).
    fn set_hides_on_deactivate(&self, hides: bool) -> Result<(), WindowExtError>;

    /// Apply combined overlay window configuration.
    fn set_overlay_mode(&self, options: OverlayOptions) -> Result<(), WindowExtError>;
}

#[cfg(feature = "gpui")]
impl GpuiWindowDesktopExt for gpui::Window {
    fn set_mouse_passthrough(&self, passthrough: bool) -> Result<(), WindowExtError> {
        if let Ok(handle) = HasWindowHandle::window_handle(self)
            && matches!(
                handle.as_raw(),
                raw_window_handle::RawWindowHandle::Wayland(_)
            )
        {
            if passthrough {
                self.set_input_region(Some(&[]));
            } else {
                self.set_input_region(None);
            }
            return Ok(());
        }
        WindowDesktopExt::set_mouse_passthrough(self, passthrough)
    }

    fn show_window(&self) -> Result<(), WindowExtError> {
        WindowDesktopExt::show_window(self)
    }

    fn hide_window(&self) -> Result<(), WindowExtError> {
        WindowDesktopExt::hide_window(self)
    }

    fn is_window_visible(&self) -> Result<bool, WindowExtError> {
        WindowDesktopExt::is_window_visible(self)
    }

    fn set_always_on_top(&self, always_on_top: bool) -> Result<(), WindowExtError> {
        WindowDesktopExt::set_always_on_top(self, always_on_top)
    }

    fn set_hides_on_deactivate(&self, hides: bool) -> Result<(), WindowExtError> {
        WindowDesktopExt::set_hides_on_deactivate(self, hides)
    }

    fn set_overlay_mode(&self, options: OverlayOptions) -> Result<(), WindowExtError> {
        if let Ok(handle) = HasWindowHandle::window_handle(self)
            && matches!(
                handle.as_raw(),
                raw_window_handle::RawWindowHandle::Wayland(_)
            )
        {
            GpuiWindowDesktopExt::set_mouse_passthrough(self, options.mouse_passthrough)?;
            return Ok(());
        }
        WindowDesktopExt::set_overlay_mode(self, options)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlay_presets_have_expected_defaults() {
        let default = OverlayOptions::default();
        assert_eq!(default.level, OverlayLevel::Floating);
        assert!(!default.mouse_passthrough);
        assert!(!default.hides_on_deactivate);
        assert!(default.join_all_spaces);
        assert!(default.skip_taskbar);

        let click_through = OverlayOptions::click_through();
        assert!(click_through.mouse_passthrough);
        assert!(!click_through.hides_on_deactivate);

        let popover = OverlayOptions::tray_popover();
        assert_eq!(popover.level, OverlayLevel::PopUp);
        assert!(!popover.mouse_passthrough);
        assert!(!popover.hides_on_deactivate);
        assert!(popover.order_front_regardless);
    }
}
