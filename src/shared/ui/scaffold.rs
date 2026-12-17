use gpui_kit::component::*;
use gpui_kit::*;

use super::nav_rail::{NavRail, Page};
use crate::features::dashboard::DashboardView;

pub struct Scaffold {
    page: Page,
    dashboard: Entity<DashboardView>,
}

impl Scaffold {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            page: Page::Dashboard,
            dashboard: cx.new(|cx| DashboardView::new(window, cx)),
        }
    }
    fn current_page(&self) -> AnyElement {
        match self.page {
            Page::Dashboard => self.dashboard.clone().into_any_element(),
            Page::Hourly => div().child("Hourly View").into_any_element(),
            Page::Daily => div().child("Daily View").into_any_element(),
            Page::Locations => div().child("Locations View").into_any_element(),
            Page::Settings => div().child("Settings View").into_any_element(),
        }
    }
}

impl Render for Scaffold {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.weak_entity();

        div()
            .flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(NavRail::new(self.page, move |page, _window, cx| {
                view.update(cx, |this, cx| {
                    if this.page != page {
                        this.page = page;
                        cx.notify();
                    }
                })
                .ok();
            }))
            .child(div().flex_1().h_full().child(self.current_page()))
    }
}
