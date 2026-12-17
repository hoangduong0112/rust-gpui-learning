use gpui_kit::base::StyledExt as _;
use gpui_kit::{
    App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, StyleRefinement, Styled,
    Window, div,
};

use crate::shared::theme::SchemeExt;

#[derive(IntoElement)]
pub struct WeatherStatChip {
    label: SharedString,
    value: SharedString,
    unit: Option<SharedString>,
    style: StyleRefinement,
}

impl WeatherStatChip {
    pub fn new(label: SharedString, value: SharedString, unit: Option<SharedString>) -> Self {
        Self {
            label,
            value,
            unit,
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for WeatherStatChip {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for WeatherStatChip {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let s = cx.scheme();

        div()
            .flex()
            .flex_col()
            .items_start()
            .gap_0p5()
            .px_3()
            .py_2()
            .rounded_2xl()
            .text_color(s.on_surface)
            .refine_style(&self.style)
            .child(div().text_sm().child(self.label))
            .child(div().text_lg().font_weight(FontWeight::BOLD).child(format!(
                "{} {}",
                self.value,
                self.unit.unwrap_or_default()
            )))
    }
}
