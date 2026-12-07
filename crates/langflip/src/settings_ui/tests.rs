use super::*;
use http::Request;
use std::time::{SystemTime, UNIX_EPOCH};

struct Fixture(Context);
impl Fixture {
    fn new() -> Self {
        let id = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("langflip-ui-{}-{id}.toml", std::process::id()));
        crate::settings::Settings::load_from(&path);
        Self(Context {
            path,
            host: "127.0.0.1:1234".into(),
            token: "test-token".into(),
        })
    }
    fn request(&self, method: &str, path: &str, body: serde_json::Value) -> http::Response {
        route::answer(
            &Request {
                method: method.into(),
                path: format!("/test-token/{path}"),
                body: body.to_string().into_bytes(),
            },
            &self.0,
        )
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0.path);
    }
}
mod saves;
mod transport;
