use crate::{OverlayOptions, WindowExtError};
use raw_window_handle::{RawDisplayHandle, RawWindowHandle};
use std::ffi::c_void;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetWindowLongW, HWND_NOTOPMOST, HWND_TOPMOST, IsWindowVisible, SW_HIDE, SW_SHOW,
    SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SetWindowLongW,
    SetWindowPos, ShowWindow, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
};

fn extract_hwnd(window: RawWindowHandle) -> Result<HWND, WindowExtError> {
    let RawWindowHandle::Win32(handle) = window else {
        return Err(WindowExtError::UnsupportedPlatform("Win32 HWND"));
    };
    Ok(HWND(handle.hwnd.get() as *mut c_void))
}

fn map_win_err(err: windows::core::Error) -> WindowExtError {
    WindowExtError::Platform(err.to_string())
}

pub(crate) fn set_mouse_passthrough(
    window: RawWindowHandle,
    _display: RawDisplayHandle,
    passthrough: bool,
) -> Result<(), WindowExtError> {
    let hwnd = extract_hwnd(window)?;
    unsafe {
        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE);
        let passthrough_bits = (WS_EX_TRANSPARENT.0 as i32) | (WS_EX_LAYERED.0 as i32);
        let new_style = if passthrough {
            ex_style | passthrough_bits
        } else {
            ex_style & !passthrough_bits
        };
        if new_style != ex_style {
            SetWindowLongW(hwnd, GWL_EXSTYLE, new_style);
            SetWindowPos(
                hwnd,
                None,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED,
            )
            .map_err(map_win_err)?;
        }
    }
    Ok(())
}

pub(crate) fn show_window(
    window: RawWindowHandle,
    _display: RawDisplayHandle,
) -> Result<(), WindowExtError> {
    let hwnd = extract_hwnd(window)?;
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
    }
    Ok(())
}

pub(crate) fn hide_window(
    window: RawWindowHandle,
    _display: RawDisplayHandle,
) -> Result<(), WindowExtError> {
    let hwnd = extract_hwnd(window)?;
    unsafe {
        let _ = ShowWindow(hwnd, SW_HIDE);
    }
    Ok(())
}

pub(crate) fn is_window_visible(
    window: RawWindowHandle,
    _display: RawDisplayHandle,
) -> Result<bool, WindowExtError> {
    let hwnd = extract_hwnd(window)?;
    Ok(unsafe { IsWindowVisible(hwnd).as_bool() })
}

pub(crate) fn set_always_on_top(
    window: RawWindowHandle,
    _display: RawDisplayHandle,
    always_on_top: bool,
) -> Result<(), WindowExtError> {
    let hwnd = extract_hwnd(window)?;
    let insert_after = if always_on_top {
        HWND_TOPMOST
    } else {
        HWND_NOTOPMOST
    };
    unsafe {
        SetWindowPos(
            hwnd,
            Some(insert_after),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        )
        .map_err(map_win_err)?;
    }
    Ok(())
}

pub(crate) fn set_hides_on_deactivate(
    _window: RawWindowHandle,
    _display: RawDisplayHandle,
    _hides: bool,
) -> Result<(), WindowExtError> {
    Ok(())
}

pub(crate) fn set_overlay_mode(
    window: RawWindowHandle,
    display: RawDisplayHandle,
    options: OverlayOptions,
) -> Result<(), WindowExtError> {
    let hwnd = extract_hwnd(window)?;
    if options.skip_taskbar {
        unsafe {
            let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE);
            let overlay_bits = (WS_EX_TOOLWINDOW.0 as i32) | (WS_EX_NOACTIVATE.0 as i32);
            let new_style = ex_style | overlay_bits;
            if new_style != ex_style {
                SetWindowLongW(hwnd, GWL_EXSTYLE, new_style);
            }
        }
    }
    set_mouse_passthrough(window, display, options.mouse_passthrough)?;
    set_always_on_top(window, display, true)?;
    Ok(())
}
