use gpui::{App, Window};

#[derive(Clone)]
pub struct QuitRequests;

impl QuitRequests {
    pub fn open() -> Self {
        Self
    }

    pub async fn next(&self) {
        std::future::pending().await
    }

    pub fn hold(&self, _: bool) {}

    pub fn are_waiting(&self) -> bool {
        false
    }

    pub fn refuse(&self, _: &App) {}

    pub fn let_go(&self, _: &App) {}

    pub fn bring_up(&self, _: &Window, _: &App) {}
}
