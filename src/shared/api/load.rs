use super::error::ApiError;

#[derive(Clone)]
pub enum Load<T> {
    Idle,
    Loading { stale: Option<T> },
    Ready(T),
    Failed { error: ApiError, stale: Option<T> },
}

impl<T> Load<T> {
    pub fn data(&self) -> Option<&T> {
        match self {
            Load::Ready(v) => Some(v),
            Load::Loading { stale } | Load::Failed { stale, .. } => stale.as_ref(),
            Load::Idle => None,
        }
    }
    pub fn is_loading(&self) -> bool {
        matches!(self, Load::Loading { .. })
    }
    pub fn error(&self) -> Option<&ApiError> {
        match self {
            Load::Failed { error, .. } => Some(error),
            _ => None,
        }
    }
}
