pub mod client;
pub mod error;
pub mod load;
pub mod query;

pub use client::ApiClient;
pub use error::ApiError;
pub use load::Load;
pub use query::Query;

/// Thay cho `futures::future::BoxFuture`, đỡ một dependency.
pub type BoxFuture<T> = std::pin::Pin<Box<dyn std::future::Future<Output = T> + Send + 'static>>;
