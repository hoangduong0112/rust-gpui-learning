//! Entity giữ dữ liệu lịch + lưu xuống store sau mỗi thay đổi.
//! View chỉ gọi `set_mark` / `set_note`, không biết gì về file.

use std::sync::Arc;

use gpui_kit::{Context, SharedString};
use jiff::civil::Date;

use super::super::utils::date_utils::CalendarStore;
use crate::domain::calendar::{CalendarData, DayEntry, Mark};

pub struct CalendarModel {
    data: CalendarData,
    store: Arc<dyn CalendarStore>,
    /// Lỗi đọc/ghi gần nhất (hiện thành banner). `None` khi mọi thứ ổn.
    error: Option<SharedString>,
}

impl CalendarModel {
    pub fn new(store: Arc<dyn CalendarStore>) -> Self {
        let (data, error) = match store.load() {
            Ok(data) => (data, None),
            // File hỏng: vẫn mở app với lịch trống, báo lỗi cho người dùng biết
            Err(e) => (
                CalendarData::default(),
                Some(SharedString::from(e.to_string())),
            ),
        };
        let mut data = data;
        data.normalize();
        Self { data, store, error }
    }

    pub fn entry(&self, date: Date) -> DayEntry {
        self.data.entry(date)
    }

    pub fn error(&self) -> Option<&SharedString> {
        self.error.as_ref()
    }

    pub fn set_mark(&mut self, date: Date, mark: Option<Mark>, cx: &mut Context<Self>) {
        if self.data.set_mark(date, mark) {
            self.persist(cx);
        }
    }

    pub fn set_note(&mut self, date: Date, note: &str, cx: &mut Context<Self>) {
        if self.data.set_note(date, note) {
            self.persist(cx);
        }
    }

    pub fn set_entry(
        &mut self,
        date: Date,
        mark: Option<Mark>,
        note: &str,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.data.set_entry(date, mark, note) {
            self.persist(cx);
            true
        } else {
            false
        }
    }

    /// Ghi đồng bộ. File JSON nhỏ nên ghi trên luồng UI là chấp nhận được;
    /// dữ liệu lớn thì chuyển sang `Tokio::spawn` như lớp API.
    fn persist(&mut self, cx: &mut Context<Self>) {
        self.error = match self.store.save(&self.data) {
            Ok(()) => None,
            Err(e) => Some(SharedString::from(e.to_string())),
        };
        cx.notify();
    }
}
