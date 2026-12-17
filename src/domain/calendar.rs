//! Domain của lịch ghi chú: ký hiệu bút, ghi chú theo ngày, và các hàm tính ngày tháng.
//! Không phụ thuộc gpui. Vì dữ liệu lưu local, struct domain cũng là định dạng file
//! (có trường `version` để sau này đổi định dạng thì còn migrate được).

use std::collections::BTreeMap;

use jiff::{ToSpan, civil::Date};
use serde::{Deserialize, Serialize};

// ───────────────────────── Dữ liệu ─────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mark {
    Circle,
    Underline,
    Highlight,
    Star,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DayEntry {
    #[serde(default)]
    pub mark: Option<Mark>,

    #[serde(default)]
    pub note: String,
}

impl DayEntry {
    pub fn is_empty(&self) -> bool {
        self.mark.is_none() && self.note.is_empty()
    }
}

pub const FORMAT_VERSION: u32 = 1;

fn default_version() -> u32 {
    FORMAT_VERSION
}

/// Toàn bộ dữ liệu người dùng. Khóa là "YYYY-MM-DD" (sắp xếp theo thời gian, đọc được bằng mắt).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CalendarData {
    #[serde(default = "default_version")]
    pub version: u32,

    #[serde(default)]
    pub days: BTreeMap<String, DayEntry>,
}

impl Default for CalendarData {
    fn default() -> Self {
        Self {
            version: FORMAT_VERSION,
            days: BTreeMap::new(),
        }
    }
}

pub fn day_key(date: Date) -> String {
    date.strftime("%Y-%m-%d").to_string()
}

impl CalendarData {
    pub fn entry(&self, date: Date) -> DayEntry {
        self.days.get(&day_key(date)).cloned().unwrap_or_default()
    }

    /// Trả về `true` nếu có thay đổi thật sự (để biết có cần ghi file hay không).
    pub fn set_mark(&mut self, date: Date, mark: Option<Mark>) -> bool {
        self.update(date, |e| {
            e.mark = mark;
            if mark.is_none() {
                e.note.clear();
            }
        })
    }

    pub fn set_note(&mut self, date: Date, note: &str) -> bool {
        let note = note.trim_end().to_string();
        self.update(date, |e| {
            if !note.is_empty() && e.mark.is_none() {
                return;
            }
            e.note = note;
        })
    }

    pub fn set_entry(&mut self, date: Date, mark: Option<Mark>, note: &str) -> bool {
        let note = note.trim_end().to_string();
        if !note.is_empty() && mark.is_none() {
            return false;
        }
        self.update(date, |e| {
            e.mark = mark;
            e.note = note;
        })
    }

    pub fn normalize(&mut self) {
        self.days.retain(|_, entry| {
            if entry.mark.is_none() {
                entry.note.clear();
            }
            !entry.is_empty()
        });
    }

    /// Mọi thay đổi đi qua đây: so sánh trước/sau, và xóa hẳn entry rỗng cho file gọn.
    fn update(&mut self, date: Date, f: impl FnOnce(&mut DayEntry)) -> bool {
        let key = day_key(date);

        let before = self.days.get(&key).cloned().unwrap_or_default();

        let mut after = before.clone();

        f(&mut after);

        if after == before {
            return false;
        }

        if after.is_empty() {
            self.days.remove(&key);
        } else {
            self.days.insert(key, after);
        }

        true
    }
}

// ───────────────────────── Ngày tháng ─────────────────────────

/// Dịch `delta` tháng, luôn trả về ngày 1 của tháng đích. Không bao giờ panic.
pub fn shift_month(first: Date, delta: i32) -> Date {
    first
        .first_of_month()
        .checked_add(delta.months())
        .map(|d| d.first_of_month())
        .unwrap_or(first)
}

/// Lưới tháng, tuần bắt đầu từ Thứ Hai. `None` là ô trống đầu/cuối tháng.
/// Độ dài luôn là bội của 7.
pub fn month_grid(first: Date) -> Vec<Option<Date>> {
    let first = first.first_of_month();
    let lead = first.weekday().to_monday_zero_offset() as usize;

    let mut cells: Vec<Option<Date>> = vec![None; lead];
    cells.extend(
        (1..=first.days_in_month()).map(|day| Date::new(first.year(), first.month(), day).ok()),
    );
    while cells.len() % 7 != 0 {
        cells.push(None);
    }
    cells
}

pub fn weekday_vi(d: Date) -> &'static str {
    const NAMES: [&str; 7] = [
        "Thứ Hai",
        "Thứ Ba",
        "Thứ Tư",
        "Thứ Năm",
        "Thứ Sáu",
        "Thứ Bảy",
        "Chủ Nhật",
    ];
    NAMES[d.weekday().to_monday_zero_offset() as usize]
}

pub fn month_title_vi(first: Date) -> String {
    format!("Tháng {}, {}", first.month(), first.year())
}

pub fn date_title_vi(d: Date) -> String {
    format!("{:02} tháng {}, {}", d.day(), d.month(), d.year())
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn dec_2026_starts_on_tuesday_with_one_blank() {
        let grid = month_grid(date(2026, 12, 1));
        assert_eq!(grid.iter().take_while(|c| c.is_none()).count(), 1); // khớp thiết kế HTML
        assert_eq!(grid.len(), 35);
        assert_eq!(grid.iter().flatten().count(), 31);
        assert_eq!(weekday_vi(date(2026, 12, 2)), "Thứ Tư");
    }

    #[test]
    fn grid_accepts_any_day_of_the_month() {
        assert_eq!(
            month_grid(date(2026, 12, 17)),
            month_grid(date(2026, 12, 1))
        );
    }

    #[test]
    fn leap_february_has_29_days() {
        assert_eq!(month_grid(date(2024, 2, 1)).iter().flatten().count(), 29);
        assert_eq!(month_grid(date(2026, 2, 1)).iter().flatten().count(), 28);
        assert_eq!(month_grid(date(2024, 2, 1)).len() % 7, 0);
    }

    #[test]
    fn month_shift_crosses_year_boundaries() {
        assert_eq!(shift_month(date(2026, 12, 1), 1), date(2027, 1, 1));
        assert_eq!(shift_month(date(2027, 1, 1), -1), date(2026, 12, 1));
        assert_eq!(shift_month(date(2026, 3, 1), -14), date(2025, 1, 1));
        // không bị kẹt ở ngày 31 khi tháng sau ngắn hơn
        assert_eq!(shift_month(date(2026, 1, 31), 1), date(2026, 2, 1));
    }

    #[test]
    fn titles_are_vietnamese() {
        assert_eq!(month_title_vi(date(2026, 12, 1)), "Tháng 12, 2026");
        assert_eq!(date_title_vi(date(2026, 12, 2)), "02 tháng 12, 2026");
    }

    #[test]
    fn day_key_is_iso() {
        assert_eq!(day_key(date(2026, 1, 5)), "2026-01-05");
    }

    #[test]
    fn set_mark_and_note_report_changes_and_clean_up() {
        let mut data = CalendarData::default();
        let day = date(2026, 12, 2);

        assert!(data.set_mark(day, Some(Mark::Star)));
        assert!(!data.set_mark(day, Some(Mark::Star))); // không đổi -> không cần ghi
        assert!(data.set_note(day, "mang ô  \n"));
        assert_eq!(data.entry(day).note, "mang ô"); // cắt khoảng trắng cuối

        assert!(data.set_mark(day, None));
        assert!(!data.set_note(day, ""));
        assert!(data.days.is_empty()); // entry rỗng bị xóa hẳn khỏi file
    }

    #[test]
    fn note_requires_mark_and_removing_mark_clears_note() {
        let mut data = CalendarData::default();
        let day = date(2026, 12, 2);

        assert!(!data.set_entry(day, None, "ghi chú"));
        assert!(data.entry(day).is_empty());

        assert!(data.set_entry(day, Some(Mark::Circle), "ghi chú"));
        assert_eq!(data.entry(day).mark, Some(Mark::Circle));
        assert_eq!(data.entry(day).note, "ghi chú");

        assert!(data.set_mark(day, None));
        assert!(data.entry(day).is_empty());
    }

    #[test]
    fn json_roundtrip_and_tolerates_missing_fields() {
        let mut data = CalendarData::default();
        data.set_mark(date(2026, 12, 2), Some(Mark::Highlight));
        data.set_note(date(2026, 12, 2), "cà phê 16:00");

        let json = serde_json::to_string(&data).unwrap();
        assert!(json.contains("\"highlight\""));
        assert_eq!(serde_json::from_str::<CalendarData>(&json).unwrap(), data);

        // file cũ/thiếu trường vẫn đọc được
        let old: CalendarData =
            serde_json::from_str(r#"{"days":{"2026-12-01":{"note":"x"}}}"#).unwrap();
        assert_eq!(old.version, FORMAT_VERSION);
        assert_eq!(old.days["2026-12-01"].mark, None);
    }
}
