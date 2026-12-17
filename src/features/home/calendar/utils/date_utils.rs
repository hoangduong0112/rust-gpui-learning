//! Lưu trữ local. Model chỉ biết trait `CalendarStore`, không biết file hay JSON.
//! Muốn chuyển sang SQLite sau này thì chỉ viết một implement mới.

use std::{fs, io, path::PathBuf, sync::Mutex};

use crate::domain::calendar::CalendarData;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("Không đọc/ghi được dữ liệu: {0}")]
    Io(#[from] io::Error),
    #[error("Không mã hóa được dữ liệu: {0}")]
    Encode(serde_json::Error),
    /// File JSON hỏng. Đã đổi tên giữ lại để không mất dữ liệu, app bắt đầu với lịch trống.
    #[error("File dữ liệu bị hỏng, đã sao lưu tại {backup}")]
    Corrupt { backup: String },
}

pub trait CalendarStore: Send + Sync + 'static {
    fn load(&self) -> Result<CalendarData, StoreError>;
    fn save(&self, data: &CalendarData) -> Result<(), StoreError>;
}

// ───────────── File JSON ─────────────

pub struct JsonFileStore {
    path: PathBuf,
}

impl JsonFileStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }
}

impl CalendarStore for JsonFileStore {
    fn load(&self) -> Result<CalendarData, StoreError> {
        let text = match fs::read_to_string(&self.path) {
            Ok(t) => t,
            // Lần chạy đầu: chưa có file là bình thường
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(CalendarData::default()),
            Err(e) => return Err(e.into()),
        };

        match serde_json::from_str::<CalendarData>(&text) {
            Ok(data) => Ok(data),
            Err(_) => {
                let backup = self.path.with_extension("json.corrupt");
                fs::rename(&self.path, &backup)?;
                Err(StoreError::Corrupt {
                    backup: backup.display().to_string(),
                })
            }
        }
    }

    /// Ghi vào file tạm rồi đổi tên: mất điện giữa chừng không làm hỏng file chính.
    fn save(&self, data: &CalendarData) -> Result<(), StoreError> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir)?;
        }
        let json = serde_json::to_string_pretty(data).map_err(StoreError::Encode)?;
        let tmp = self.path.with_extension("json.tmp");
        fs::write(&tmp, json)?;
        fs::rename(&tmp, &self.path)?;
        Ok(())
    }
}

// ───────────── Trong bộ nhớ: test và preview ─────────────

#[derive(Default)]
pub struct MemoryStore {
    data: Mutex<CalendarData>,
}

impl CalendarStore for MemoryStore {
    fn load(&self) -> Result<CalendarData, StoreError> {
        Ok(self.data.lock().unwrap().clone())
    }
    fn save(&self, data: &CalendarData) -> Result<(), StoreError> {
        *self.data.lock().unwrap() = data.clone();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::calendar::Mark;
    use jiff::civil::date;

    fn temp_path(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("cal-test-{}-{}", std::process::id(), name));
        let _ = fs::remove_dir_all(&dir);
        dir.join("nested").join("calendar.json")
    }

    #[test]
    fn missing_file_loads_empty() {
        let store = JsonFileStore::new(temp_path("missing"));
        assert_eq!(store.load().unwrap(), CalendarData::default());
    }

    #[test]
    fn save_creates_dirs_and_roundtrips() {
        let path = temp_path("roundtrip");
        let store = JsonFileStore::new(&path);

        let mut data = CalendarData::default();
        let day = date(2026, 12, 2);
        data.set_mark(day, Some(Mark::Circle));
        data.set_note(day, "hẹn cà phê");

        store.save(&data).unwrap();
        assert!(path.exists());
        assert!(!path.with_extension("json.tmp").exists()); // file tạm đã được đổi tên
        assert_eq!(store.load().unwrap(), data);
    }

    #[test]
    fn corrupt_file_is_backed_up_not_destroyed() {
        let path = temp_path("corrupt");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "{ không phải json").unwrap();

        let store = JsonFileStore::new(&path);
        let err = store.load().unwrap_err();
        assert!(matches!(err, StoreError::Corrupt { .. }));

        let backup = path.with_extension("json.corrupt");
        assert_eq!(fs::read_to_string(backup).unwrap(), "{ không phải json");
        assert!(!path.exists());
    }
}
