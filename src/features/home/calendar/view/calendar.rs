//! Thanh bên lịch: lưới tháng + panel chi tiết ngày (ký hiệu bút, dự báo, ghi chú).
//!
//! Hai loại state:
//!   - dữ liệu người dùng (ký hiệu, ghi chú): trong `CalendarModel`, được lưu xuống file
//!   - state giao diện (tháng đang xem, ngày đang chọn, nội dung đang gõ): ở view này

use std::time::Duration;

use gpui_kit::component::input::{Textarea, TextareaState};
use gpui_kit::{
    AnyElement, AppContext, Context, Entity, EventEmitter, FontWeight, Hsla, InteractiveElement,
    IntoElement, ParentElement, Render, SharedString, StatefulInteractiveElement, Styled, Task,
    Window, div, px, rgb, svg, transparent_black, white,
};
use jiff::{
    Timestamp,
    civil::Date,
};

use super::super::{model::calendar::CalendarModel, services::calendar_mock::sample_weather};
use crate::domain::calendar::{
    Mark, date_title_vi, month_grid, month_title_vi, shift_month, weekday_vi,
};
use crate::shared::theme::SchemeExt;

/// Host (cửa sổ chính) subscribe để mở drawer chi tiết.
#[derive(Clone, Debug)]
pub enum CalendarEvent {
    OpenDetail(Date),
}

const TOOLS: [(Mark, &str, &str); 4] = [
    (Mark::Circle, "Khoanh bút", "icon/tool-circle.svg"),
    (Mark::Underline, "Gạch chân", "icon/tool-underline.svg"),
    (Mark::Highlight, "Tô sáng", "icon/tool-highlight.svg"),
    (Mark::Star, "Đánh sao", "icon/tool-star.svg"),
];

pub struct CalendarSidebar {
    model: Entity<CalendarModel>,
    today: Date,
    /// Ngày 1 của tháng đang hiển thị.
    month: Date,
    selected: Date,
    /// Ô nhập ghi chú (state của textarea nằm trong kit, ta chỉ giữ handle).
    note: Entity<TextareaState>,
    saved_flash: bool,
    flash_task: Option<Task<()>>,
    detail_error: Option<SharedString>,
}

impl EventEmitter<CalendarEvent> for CalendarSidebar {}

impl CalendarSidebar {
    pub fn new(model: Entity<CalendarModel>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let today = Timestamp::now()
            .to_zoned_datetime(jiff::tz::TimeZone::system())
            .date();

        let note = cx.new(|cx| {
            TextareaState::new(window, cx).rows(3).placeholder(
                "Viết ghi chú cho ngày này (ví dụ: Mang ô buổi chiều, hẹn cà phê lúc 16:00)...",
            )
        });

        // Model đổi (ghi file xong, lỗi...) -> vẽ lại
        cx.observe(&model, |_, _, cx| cx.notify()).detach();

        let mut this = Self {
            model,
            today,
            month: today.first_of_month(),
            selected: today,
            note,
            saved_flash: false,
            flash_task: None,
            detail_error: None,
        };
        this.load_note(window, cx);
        this
    }

    // ───────────── Hành động ─────────────

    /// Đổ ghi chú đã lưu của ngày đang chọn vào ô nhập.
    fn load_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text: SharedString = self.model.read(cx).entry(self.selected).note.into();
        self.note
            .update(cx, |state, cx| state.set_value(text, window, cx));
    }

    /// Ghi nội dung đang gõ vào model (model tự bỏ qua nếu không đổi).
    fn commit_note(&mut self, cx: &mut Context<Self>) -> bool {
        let text = self.note.read(cx).value().to_string();
        let date = self.selected;
        let mark = self.model.read(cx).entry(date).mark;

        if !text.trim().is_empty() && mark.is_none() {
            self.detail_error =
                Some(SharedString::from("Hãy chọn một ký hiệu trước khi lưu ghi chú"));
            cx.notify();
            return false;
        }

        let saved = self.model.update(cx, |m, cx| m.set_entry(date, mark, &text, cx));
        if saved {
            self.detail_error = None;
            cx.notify();
        }
        saved
    }

    fn select(&mut self, date: Date, window: &mut Window, cx: &mut Context<Self>) {
        if date == self.selected {
            return;
        }
        // Đang gõ dở mà chuyển ngày thì tự lưu, không để mất chữ
        self.commit_note(cx);
        self.selected = date;
        self.month = date.first_of_month();
        self.detail_error = None;
        self.load_note(window, cx);
        cx.notify();
    }

    fn change_month(&mut self, delta: i32, cx: &mut Context<Self>) {
        self.month = shift_month(self.month, delta);
        cx.notify();
    }

    /// Bấm lại đúng ký hiệu đang chọn thì bỏ ký hiệu; `None` là nút xóa.
    fn toggle_mark(
        &mut self,
        mark: Option<Mark>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let date = self.selected;
        let current = self.model.read(cx).entry(date).mark;
        let next = if mark.is_some() && mark == current {
            None
        } else {
            mark
        };
        self.model.update(cx, |m, cx| m.set_mark(date, next, cx));
        self.detail_error = None;
        if next.is_none() {
            self.note
                .update(cx, |state, cx| state.set_value(SharedString::default(), window, cx));
        }
        cx.notify();
    }

    fn save_clicked(&mut self, cx: &mut Context<Self>) {
        if !self.commit_note(cx) {
            return;
        }
        // Chỉ báo "Đã lưu" khi ghi file thật sự thành công
        self.saved_flash = self.model.read(cx).error().is_none();
        self.flash_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(2)).await;
            this.update(cx, |this, cx| {
                this.saved_flash = false;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }
}

impl Render for CalendarSidebar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let s = cx.scheme();
        div()
            .id("calendar-sidebar")
            .w(px(380.))
            .h_full()
            .flex_none()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_4()
            .p_4()
            .bg(s.card_bg)
            .border_l_1()
            .border_color(s.card_border)
            .child(self.render_calendar(cx))
            .child(self.render_detail(cx))
    }
}

// ───────────────────────── Lịch tháng ─────────────────────────

impl CalendarSidebar {
    fn render_calendar(&self, cx: &mut Context<Self>) -> AnyElement {
        let s = cx.scheme();

        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(s.text)
                            .child(month_title_vi(self.month)),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(s.text_muted)
                            .child("Chọn ngày để xem chi tiết & ghi chú"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap_1()
                    .child(self.nav_button("cal-prev", "icon/chevron-left.svg", -1, cx))
                    .child(self.nav_button("cal-next", "icon/chevron-right.svg", 1, cx)),
            );

        const LABELS: [&str; 7] = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"];
        let weekday_row = div()
            .flex()
            .children(LABELS.iter().enumerate().map(|(i, l)| {
                div()
                    .flex_1()
                    .py_1()
                    .text_center()
                    .text_xs()
                    // T7 và CN dùng màu nhấn như thiết kế
                    .text_color(if i >= 5 { s.accent } else { s.text_muted })
                    .child(*l)
            }));

        let cells = month_grid(self.month);
        let mut rows: Vec<AnyElement> = Vec::new();
        for week in cells.chunks(7) {
            let mut row: Vec<AnyElement> = Vec::new();
            for cell in week {
                row.push(match cell {
                    Some(date) => self.day_cell(*date, cx),
                    None => div().flex_1().h(px(44.)).into_any_element(),
                });
            }
            rows.push(div().flex().gap_1().children(row).into_any_element());
        }

        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(header)
            .child(weekday_row)
            .child(div().flex().flex_col().gap_1().children(rows))
            .into_any_element()
    }

    fn nav_button(
        &self,
        id: &'static str,
        icon: &'static str,
        delta: i32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let s = cx.scheme();
        let hover_bg = s.surface_hover;
        div()
            .id(id)
            .size(px(36.))
            .flex()
            .items_center()
            .justify_center()
            .rounded_md()
            .border_1()
            .border_color(s.card_border)
            .bg(s.surface)
            .cursor_pointer()
            .hover(move |st| st.bg(hover_bg))
            .child(svg().path(icon).size(px(18.)).text_color(s.text_muted))
            .on_click(cx.listener(move |this, _, _, cx| this.change_month(delta, cx)))
            .into_any_element()
    }

    fn day_cell(&self, date: Date, cx: &mut Context<Self>) -> AnyElement {
        let s = cx.scheme();
        let entry = self.model.read(cx).entry(date);

        let selected = date == self.selected;
        let is_today = date == self.today;
        let num_color = s.text;
        let bg = if selected { s.surface } else { s.surface };
        let hover_bg = if selected { s.surface } else { s.surface_hover };
        let ring: Hsla = if is_today || selected {
            s.accent.into()
        } else {
            transparent_black()
        };

        let mark_layer: Option<AnyElement> = entry.mark.map(|mark| match mark {
            Mark::Circle => svg()
                .path("icon/mark-circle.svg")
                .absolute()
                .inset_0()
                .size_full()
                .text_color(s.accent)
                .into_any_element(),
            Mark::Underline => svg()
                .path("icon/mark-underline.svg")
                .absolute()
                .inset_0()
                .size_full()
                .text_color(s.accent)
                .into_any_element(),
            Mark::Highlight => svg()
                .path("icon/mark-highlight.svg")
                .absolute()
                .text_color(rgb(0xCBE16E))
                .inset_0()
                .size_full()
                .into_any_element(),
            Mark::Star => svg()
                .path("icon/mark-star.svg")
                .absolute()
                .top(px(2.))
                .right(px(2.))
                .size(px(20.))
                .text_color(s.accent)
                .into_any_element(),
        });

        // Chấm nhỏ báo ngày hiện tại
        let today_dot = is_today.then(|| {
            div()
                .absolute()
                .bottom(px(3.))
                .size(px(4.))
                .rounded_full()
                .bg(s.accent)
        });

        div()
            .id(("day", date.day() as usize)) // chỉ hiển thị một tháng nên `day` là duy nhất
            .flex_1()
            .h(px(44.))
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .rounded_2xl()
            .border_1()
            .border_color(ring)
            .bg(bg)
            .cursor_pointer()
            .hover(move |st| st.bg(hover_bg))
            .children(mark_layer)
            .child(
                div()
                    .text_sm()
                    .font_weight(if is_today {
                        FontWeight::BOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .text_color(num_color)
                    .child(date.day().to_string()),
            )
            .children(today_dot)
            .on_click(cx.listener(move |this, _, window, cx| this.select(date, window, cx)))
            .into_any_element()
    }
}

// ───────────────────────── Panel chi tiết ngày ─────────────────────────

impl CalendarSidebar {
    fn render_detail(&self, cx: &mut Context<Self>) -> AnyElement {
        let s = cx.scheme();
        let date = self.selected;
        let entry = self.model.read(cx).entry(date);
        let error = self.detail_error.clone().or_else(|| self.model.read(cx).error().cloned());
        let weather = sample_weather(date);

        let label = if date == self.today {
            format!("Hôm nay • {}", weekday_vi(date))
        } else {
            weekday_vi(date).to_string()
        };

        // Tiêu đề ngày + chip nhiệt độ
        let day_header = div()
            .flex()
            .items_start()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(s.accent)
                            .child(label),
                    )
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(s.text)
                            .child(date_title_vi(date)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .px_3()
                    .py_1()
                    .rounded_full()
                    .bg(s.surface_hover)
                    .child(
                        svg()
                            .path("icon/cloud-sun.svg")
                            .size(px(18.))
                            .text_color(s.accent),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(s.text)
                            .child(format!("{}° / {}°", weather.high, weather.low)),
                    ),
            );

        // Thanh chọn ký hiệu bút
        let tools = TOOLS.iter().enumerate().map(|(i, (mark, text, icon))| {
            let mark = *mark;
            let active = entry.mark == Some(mark);
            let (bg, fg) = if active {
                (rgb(0xFFF5EF).into(), s.accent)
            } else {
                (s.surface, s.text)
            };
            let hover_bg = if active {
                rgb(0xFFF5EF).into()
            } else {
                s.surface_hover
            };

            div()
                .id(("mark-tool", i))
                .flex()
                .items_center()
                .gap_1()
                .px_2()
                .py_2()
                .rounded_2xl()
                .border_1()
                .border_color(if active { s.accent } else { s.card_border })
                .bg(bg)
                .cursor_pointer()
                .hover(move |st| st.bg(hover_bg))
                .child(svg().path(*icon).size(px(16.)).text_color(fg))
                .child(div().text_sm().text_color(fg).child(*text))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.toggle_mark(Some(mark), window, cx)
                }))
        });
        let hover_bg = s.surface_hover;
        let clear_tool = div()
            .id("mark-clear")
            .flex()
            .items_center()
            .justify_center()
            .size(px(44.))
            .rounded_2xl()
            .border_1()
            .border_color(s.card_border)
            .cursor_pointer()
            .hover(move |st| st.bg(hover_bg))
            .child(
                svg()
                    .path("icon/close.svg")
                    .size(px(16.))
                    .text_color(s.text_muted),
            )
            .on_click(cx.listener(|this, _, window, cx| {
                this.toggle_mark(None, window, cx)
            }));

        let mark_block = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_sm()
                    .text_color(s.text_muted)
                    .child("Đánh dấu ký hiệu lên lịch"),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .children(tools)
                    .child(clear_tool),
            );

        // Dải dự báo ngày (dữ liệu giả, xem weather_stub.rs)
        let weather_strip = div()
            .flex()
            .items_center()
            .justify_between()
            .px_1()
            .py_2()
            .rounded_2xl()
            .bg(s.surface)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_sm()
                            .text_color(s.text_muted)
                            .child("Dự báo ngày"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(s.text)
                            .child(weather.description),
                    ),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(s.accent)
                    .child(format!("Mưa {}%", weather.rain_chance)),
            );

        // Ghi chú + nút
        let accent = s.accent;
        let hover_bg = s.surface_hover;
        let buttons = div()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .id("open-drawer")
                    .flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .h(px(44.))
                    .rounded_2xl()
                    .bg(s.card_bg)
                    .cursor_pointer()
                    .hover(move |st| st.bg(hover_bg))
                    .child(
                        svg()
                            .path("icon/expand.svg")
                            .size(px(16.))
                            .text_color(s.accent),
                    )
                    .child(div().text_sm().text_color(s.text).child("Mở rộng chi tiết"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        cx.emit(CalendarEvent::OpenDetail(this.selected));
                    })),
            )
            .child(
                div()
                    .id("save-note")
                    .flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .h(px(44.))
                    .rounded_2xl()
                    .bg(s.primary)
                    .cursor_pointer()
                    .hover(move |st| st.bg(accent))
                    .child(
                        svg()
                            .path("icon/check.svg")
                            .size(px(16.))
                            .text_color(white()),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(white())
                            .child("Lưu ghi chú"),
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.save_clicked(cx))),
            );

        let note_block = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(s.text)
                            .child("Ghi chú trong ngày"),
                    )
                    .children(
                        self.saved_flash
                            .then(|| div().text_sm().text_color(rgb(0x2E7D32)).child("Đã lưu")),
                    ),
            )
            .child(div().w_full().h(px(124.)).child(Textarea::new(&self.note)))
            .child(buttons);

        // Banner lỗi lưu file (nếu có)
        let error_banner = error.map(|message| {
            div()
                .px_3()
                .py_2()
                .rounded_lg()
                .border_1()
                .border_color(s.card_border)
                .bg(s.card_bg)
                .text_sm()
                .text_color(s.text)
                .child(message)
        });

        div()
            .flex()
            .flex_col()
            .gap_4()
            .p_5()
            .rounded_3xl()
            .border_1()
            .border_color(s.card_border)
            .bg(s.surface)
            .child(day_header)
            .children(error_banner)
            .child(mark_block)
            .child(weather_strip)
            .child(note_block)
            .into_any_element()
    }
}
