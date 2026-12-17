mod assets;
mod domain;
mod features;
mod repository;
mod shared;

use gpui_kit::{AppContext, WindowOptions};

use crate::shared::ui::bootstrap_view::BootstrapView;

fn main() {
    gpui_kit::application()
        .with_assets(assets::AppAssets)
        .run(|cx| {
            gpui_kit::init(cx);
            crate::shared::theme::init(cx);
            shared::gpui_tokio::init(cx);

            gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
                cx.new(|cx| BootstrapView::new(window, cx))
            })
            .expect("failed to open window");
        });
}
