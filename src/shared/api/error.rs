/// Một loại lỗi duy nhất cho toàn app.
/// `Clone` vì nó nằm trong state UI (`Load::Failed`) và được copy ra khi render.
#[derive(Debug, Clone, thiserror::Error)]
pub enum ApiError {
    #[error("Không có kết nối mạng")]
    Network,
    #[error("Hết thời gian chờ")]
    Timeout,
    /// Mọi mã HTTP không phải 2xx (404, 429, 500...). Cần phân biệt thì match theo số.
    #[error("Máy chủ trả về lỗi ({0})")]
    Status(u16),
    /// Chi tiết chỉ để debug, người dùng chỉ thấy câu chung.
    #[error("Dữ liệu trả về không đọc được")]
    Decode(String),
    /// Task bị hủy (đổi key / view đóng). `Query` bỏ qua, không hiện lỗi.
    #[error("Đã hủy")]
    Cancelled,
}

impl From<reqwest::Error> for ApiError {
    fn from(e: reqwest::Error) -> Self {
        if e.is_timeout() {
            ApiError::Timeout
        } else if e.is_decode() {
            ApiError::Decode(e.to_string())
        } else {
            ApiError::Network
        }
    }
}
