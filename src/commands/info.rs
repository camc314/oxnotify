use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Info {
    pub version: String,
    pub platform: &'static str,
    pub backend: &'static str,
}

pub fn get_info() -> Info {
    Info {
        version: env!("CARGO_PKG_VERSION").to_owned(),
        platform: "macos",
        backend: "notify-rust",
    }
}
