use crate::{OverlayOptions, WindowExtError};
use raw_window_handle::{RawDisplayHandle, RawWindowHandle};
use x11rb::connection::Connection as _;
use x11rb::protocol::shape;
use x11rb::protocol::xproto::{
    self, ClientMessageEvent, ConnectionExt as _, EventMask, MapState, Window,
};
use x11rb::rust_connection::RustConnection;

const NET_WM_STATE_REMOVE: u32 = 0;
const NET_WM_STATE_ADD: u32 = 1;

fn extract_x11_window(
    window: RawWindowHandle,
    operation: &'static str,
) -> Result<Window, WindowExtError> {
    match window {
        RawWindowHandle::Xcb(handle) => Ok(handle.window.get()),
        RawWindowHandle::Xlib(handle) => u32::try_from(handle.window)
            .map_err(|_| WindowExtError::Platform("Xlib window ID exceeds u32 range".into())),
        RawWindowHandle::Wayland(_) => Err(WindowExtError::UnsupportedOnWayland(operation)),
        _ => Err(WindowExtError::UnsupportedPlatform(operation)),
    }
}

fn connect_x11() -> Result<(RustConnection, usize), WindowExtError> {
    RustConnection::connect(None).map_err(|err| WindowExtError::Platform(err.to_string()))
}

fn map_x11_err(err: impl std::fmt::Display) -> WindowExtError {
    WindowExtError::Platform(err.to_string())
}

fn send_net_wm_state(
    conn: &RustConnection,
    screen_num: usize,
    window: Window,
    action: u32,
    atom_names: &[&[u8]],
) -> Result<(), WindowExtError> {
    let root = conn.setup().roots[screen_num].root;
    let wm_state = conn
        .intern_atom(false, b"_NET_WM_STATE")
        .map_err(map_x11_err)?
        .reply()
        .map_err(map_x11_err)?
        .atom;

    let mut atoms = [0u32; 2];
    for (slot, name) in atoms.iter_mut().zip(atom_names.iter().take(2)) {
        *slot = conn
            .intern_atom(false, name)
            .map_err(map_x11_err)?
            .reply()
            .map_err(map_x11_err)?
            .atom;
    }

    let event = ClientMessageEvent::new(32, window, wm_state, [action, atoms[0], atoms[1], 1, 0]);
    conn.send_event(
        false,
        root,
        EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
        event,
    )
    .map_err(map_x11_err)?;
    conn.flush().map_err(map_x11_err)?;
    Ok(())
}

pub(crate) fn set_mouse_passthrough(
    window: RawWindowHandle,
    _display: RawDisplayHandle,
    passthrough: bool,
) -> Result<(), WindowExtError> {
    let x_window = extract_x11_window(window, "set_mouse_passthrough")?;
    let (conn, _) = connect_x11()?;

    if passthrough {
        shape::rectangles(
            &conn,
            shape::SO::SET,
            shape::SK::INPUT,
            xproto::ClipOrdering::UNSORTED,
            x_window,
            0,
            0,
            &[],
        )
        .map_err(map_x11_err)?;
    } else {
        shape::mask(
            &conn,
            shape::SO::SET,
            shape::SK::INPUT,
            x_window,
            0,
            0,
            x11rb::NONE,
        )
        .map_err(map_x11_err)?;
    }
    conn.flush().map_err(map_x11_err)?;
    Ok(())
}

pub(crate) fn show_window(
    window: RawWindowHandle,
    _display: RawDisplayHandle,
) -> Result<(), WindowExtError> {
    let x_window = extract_x11_window(window, "show_window")?;
    let (conn, _) = connect_x11()?;
    conn.map_window(x_window).map_err(map_x11_err)?;
    conn.flush().map_err(map_x11_err)?;
    Ok(())
}

pub(crate) fn hide_window(
    window: RawWindowHandle,
    _display: RawDisplayHandle,
) -> Result<(), WindowExtError> {
    let x_window = extract_x11_window(window, "hide_window")?;
    let (conn, _) = connect_x11()?;
    conn.unmap_window(x_window).map_err(map_x11_err)?;
    conn.flush().map_err(map_x11_err)?;
    Ok(())
}

pub(crate) fn is_window_visible(
    window: RawWindowHandle,
    _display: RawDisplayHandle,
) -> Result<bool, WindowExtError> {
    let x_window = extract_x11_window(window, "is_window_visible")?;
    let (conn, _) = connect_x11()?;
    let attrs = conn
        .get_window_attributes(x_window)
        .map_err(map_x11_err)?
        .reply()
        .map_err(map_x11_err)?;
    Ok(attrs.map_state == MapState::VIEWABLE)
}

pub(crate) fn set_always_on_top(
    window: RawWindowHandle,
    _display: RawDisplayHandle,
    always_on_top: bool,
) -> Result<(), WindowExtError> {
    let x_window = extract_x11_window(window, "set_always_on_top")?;
    let (conn, screen_num) = connect_x11()?;
    let action = if always_on_top {
        NET_WM_STATE_ADD
    } else {
        NET_WM_STATE_REMOVE
    };
    send_net_wm_state(
        &conn,
        screen_num,
        x_window,
        action,
        &[b"_NET_WM_STATE_ABOVE"],
    )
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
    let x_window = extract_x11_window(window, "set_overlay_mode")?;
    let (conn, screen_num) = connect_x11()?;

    send_net_wm_state(
        &conn,
        screen_num,
        x_window,
        NET_WM_STATE_ADD,
        &[b"_NET_WM_STATE_ABOVE"],
    )?;

    if options.skip_taskbar {
        send_net_wm_state(
            &conn,
            screen_num,
            x_window,
            NET_WM_STATE_ADD,
            &[b"_NET_WM_STATE_SKIP_TASKBAR", b"_NET_WM_STATE_SKIP_PAGER"],
        )?;
    }

    set_mouse_passthrough(window, display, options.mouse_passthrough)
}
