# gpui-window-ext

Zero-fork desktop window extensions for official [GPUI](https://github.com/zed-industries/gpui) 0.3, built on `raw-window-handle` 0.6.

Extracted from [`fc-gpui`](https://github.com/freefcw/fc-gpui) so GPUI applications can use click-through overlays, window show/hide, always-on-top z-order, and macOS `NSPanel` deactivation persistence without maintaining a forked GPUI crate.

## Features

| Operation | macOS (`AppKit`) | Windows (`Win32`) | Linux (`X11`) | Linux (`Wayland`) |
| --- | --- | --- | --- | --- |
| `set_mouse_passthrough` | `NSWindow::setIgnoresMouseEvents` | `WS_EX_TRANSPARENT \| WS_EX_LAYERED` | X11 Shape `SK::INPUT` | Native `gpui::Window::set_input_region` via `GpuiWindowDesktopExt` |
| `show_window` / `hide_window` / `is_window_visible` | `makeKeyAndOrderFront` / `orderOut` / `isVisible` | `ShowWindow` / `IsWindowVisible` | `map_window` / `unmap_window` / `get_window_attributes` | `Err(UnsupportedOnWayland)` |
| `set_always_on_top` | `NSFloatingWindowLevel` / `NSNormalWindowLevel` | `HWND_TOPMOST` / `HWND_NOTOPMOST` | EWMH `_NET_WM_STATE_ABOVE` | `Err(UnsupportedOnWayland)` |
| `set_hides_on_deactivate` | `NSWindow::setHidesOnDeactivate` | No-op | No-op | No-op |
| `set_overlay_mode` | Floating/PopUp level + Spaces + passthrough + `hidesOnDeactivate` | `WS_EX_TOOLWINDOW \| WS_EX_NOACTIVATE` + topmost + passthrough | `_NET_WM_STATE_ABOVE` + skip taskbar/pager + passthrough | Passthrough via `GpuiWindowDesktopExt` |

## Usage

```toml
[dependencies]
gpui = "0.3"
gpui-window-ext = { git = "https://github.com/freefcw/gpui-window-ext" }
```

```rust,no_run
use gpui::Window;
use gpui_window_ext::{GpuiWindowDesktopExt, OverlayOptions};

fn setup_panel(window: &Window) -> Result<(), gpui_window_ext::WindowExtError> {
    // Keep a popup/overlay window visible when switching apps on macOS,
    // float above regular windows, and skip taskbar entries.
    window.set_overlay_mode(OverlayOptions::tray_popover())?;
    Ok(())
}
```

Disable the default `gpui` feature (`default-features = false`) if you only want the generic `WindowDesktopExt` trait for any `HasWindowHandle + HasDisplayHandle` type.

## License

Apache-2.0. See [LICENSE-APACHE](LICENSE-APACHE).
