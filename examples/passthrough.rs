use gpui::{
    App, AppContext, Bounds, Context, IntoElement, ParentElement, Render, Styled, Window,
    WindowBounds, WindowOptions, div, px, rgb, size,
};
use gpui_window_ext::{GpuiWindowDesktopExt, OverlayOptions};

struct OverlayDemo {
    passthrough: bool,
}

impl Render for OverlayDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(0x18181b))
            .text_color(rgb(0xf4f4f5))
            .child(if self.passthrough {
                "gpui-window-ext overlay (mouse passthrough ON)"
            } else {
                "gpui-window-ext overlay (interactive)"
            })
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(420.0), px(180.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |window, cx| {
                let _ = window.set_overlay_mode(OverlayOptions::tray_popover());
                cx.new(|_| OverlayDemo { passthrough: false })
            },
        )
        .detach();
    });
}
