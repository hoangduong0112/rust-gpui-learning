use gpui_kit::{App, Div, Styled, div};

use crate::shared::theme::SchemeExt;

fn divider(cx: &App) -> Div {
    div().h_px().w_full().bg(cx.scheme().outline_variant)
}
