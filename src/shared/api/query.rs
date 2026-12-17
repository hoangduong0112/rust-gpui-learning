//! `Query<K, T>`: một "mini react-query" cho GPUI.
//! Một Entity giữ: loader, key hiện tại, `Load<T>`, thời điểm tải, và Task đang chạy.
//! Mỗi API mới chỉ cần `Query::new(ttl, loader)`, không phải viết lại store.

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use gpui_kit::{Context, Task};

use crate::shared::gpui_tokio::Tokio;

use super::{BoxFuture, error::ApiError, load::Load};

pub type Loader<K, T> = Arc<dyn Fn(K) -> BoxFuture<Result<T, ApiError>> + Send + Sync>;

pub struct Query<K, T> {
    loader: Loader<K, T>,
    ttl: Duration,
    key: Option<K>,
    state: Load<T>,
    fetched_at: Option<Instant>,
    /// Giữ task trong field: gán task mới sẽ DROP task cũ, và drop task GPUI
    /// hủy luôn tác vụ tokio bên dưới. Phản hồi cũ không bao giờ ghi đè phản hồi mới.
    task: Option<Task<()>>,
}

impl<K, T> Query<K, T>
where
    K: Clone + PartialEq + 'static,
    T: Clone + Send + 'static,
{
    pub fn new(
        ttl: Duration,
        loader: impl Fn(K) -> BoxFuture<Result<T, ApiError>> + Send + Sync + 'static,
    ) -> Self {
        Self {
            loader: Arc::new(loader),
            ttl,
            key: None,
            state: Load::Idle,
            fetched_at: None,
            task: None,
        }
    }

    pub fn state(&self) -> &Load<T> {
        &self.state
    }

    /// Gọi khi màn hình mở hoặc đổi key. Còn tươi, hoặc đang tải đúng key đó thì bỏ qua.
    pub fn ensure_fresh(&mut self, key: K, cx: &mut Context<Self>) {
        let same_key = self.key.as_ref() == Some(&key);
        let fresh = self.fetched_at.is_some_and(|t| t.elapsed() < self.ttl);

        if same_key && fresh && matches!(self.state, Load::Ready(_)) {
            return;
        }
        if same_key && self.state.is_loading() {
            return;
        }
        self.fetch(key, cx);
    }

    /// Người dùng chủ động làm mới (nút "Thử lại", kéo để refresh).
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        if let Some(key) = self.key.clone() {
            self.fetch(key, cx);
        }
    }

    /// Đánh dấu hết hạn, lần `ensure_fresh` tới sẽ tải lại (vd khi app được focus lại).
    pub fn invalidate(&mut self) {
        self.fetched_at = None;
    }

    fn fetch(&mut self, key: K, cx: &mut Context<Self>) {
        // Đổi key thì dữ liệu cũ thuộc về key khác, không dùng làm stale.
        let key_changed = self.key.as_ref() != Some(&key);
        let stale = if key_changed {
            None
        } else {
            self.state.data().cloned()
        };

        self.key = Some(key.clone());
        self.state = Load::Loading { stale };
        cx.notify();

        let job = Tokio::spawn(cx, (self.loader)(key));

        self.task = Some(cx.spawn(async move |this, cx| {
            let result = match job.await {
                Ok(r) => r,
                Err(_) => Err(ApiError::Cancelled),
            };
            this.update(cx, |this, cx| {
                match result {
                    Ok(value) => {
                        this.state = Load::Ready(value);
                        this.fetched_at = Some(Instant::now());
                    }
                    Err(ApiError::Cancelled) => return,
                    Err(error) => {
                        let stale = this.state.data().cloned();
                        this.state = Load::Failed { error, stale };
                    }
                }
                cx.notify();
            })
            .ok();
        }));
    }
}
