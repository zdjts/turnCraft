pub mod client;
pub mod listener;
pub mod prompt;

/// AI 客户端配置，从 config.rs 传入
#[derive(Clone)]
pub struct AiConfig {
    pub api_key: String,
    pub base_url: String,
    pub model: String,
}
