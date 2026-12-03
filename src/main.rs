mod features;
mod shared;

use gpui_kit::{AppContext, WindowOptions};

use crate::shared::ui::bootstrap_view::BootstrapView;

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            crate::shared::theme::init(cx);

            gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| {
                cx.new(BootstrapView::new)
            })
            .expect("failed to open window");
        });
}
