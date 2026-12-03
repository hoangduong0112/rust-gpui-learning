use std::rc::Rc;

use gpui_kit::component::*;
use gpui_kit::*;

use crate::shared::theme::{ColorScheme, SchemeExt};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Dashboard,
    Hourly,
    Daily,
    Locations,
    Settings,
}

impl Page {
    pub const MAIN: [Page; 4] = [Page::Dashboard, Page::Hourly, Page::Daily, Page::Locations];

    pub fn key(self) -> &'static str {
        match self {
            Page::Dashboard => "nav-dashboard",
            Page::Hourly => "nav-hourly",
            Page::Daily => "nav-daily",
            Page::Locations => "nav-locations",
            Page::Settings => "nav-settings",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Page::Dashboard => "Tổng quan",
            Page::Hourly => "Theo giờ",
            Page::Daily => "Theo ngày",
            Page::Locations => "Địa điểm",
            Page::Settings => "Cài đặt",
        }
    }
}

fn icon_for(page: Page) -> IconName {
    match page {
        Page::Dashboard => IconName::LayoutDashboard,
        Page::Hourly => IconName::ArrowRight,
        Page::Daily => IconName::Calendar,
        Page::Locations => IconName::ArrowUp,
        Page::Settings => IconName::Settings,
    }
}

type OnSelect = Rc<dyn Fn(Page, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct NavRail {
    active: Page,
    on_select: OnSelect,
}

impl NavRail {
    pub fn new(active: Page, on_select: impl Fn(Page, &mut Window, &mut App) + 'static) -> Self {
        Self {
            active,
            on_select: Rc::new(on_select),
        }
    }
}

impl RenderOnce for NavRail {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let s = cx.scheme();
        let item = |page: Page| nav_item(page, page == self.active, &s, self.on_select.clone());

        div()
            .flex()
            .flex_col()
            .items_center()
            .flex_shrink_0()
            .w_24()
            .h_full()
            .py_4()
            .gap_6()
            .bg(s.surface)
            .border_r_1()
            .border_color(s.outline_variant)
            .child(brand(&s))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .children(Page::MAIN.into_iter().map(&item)),
            )
            .child(div().flex_1())
            .child(item(Page::Settings))
    }
}

fn brand(s: &ColorScheme) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_1()
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(56.))
                .rounded_2xl()
                .bg(s.apricot_accent.opacity(0.15))
                .text_color(s.primary)
                .child(Icon::new(IconName::Sun).size_6()),
        )
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(s.on_surface)
                .child("NắngLịch"),
        )
}

fn nav_item(page: Page, active: bool, s: &ColorScheme, on_select: OnSelect) -> Stateful<Div> {
    let base = div()
        .id(page.key())
        .flex()
        .items_center()
        .justify_center()
        .size(px(56.))
        .rounded_2xl()
        .cursor_pointer()
        .on_click(move |_, window, cx| on_select(page, window, cx))
        .child(Icon::new(icon_for(page)).size_5());

    if active {
        base.text_color(s.navy_surface)
            .bg(s.apricot_accent)
            .shadow_md()
    } else {
        let hover_bg = s.surface_container;
        base.text_color(s.on_surface_variant)
            .hover(move |style| style.bg(hover_bg))
    }
}
