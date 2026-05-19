use std::env;

pub mod client;
pub mod listener;
pub mod prompt;

/// AI 客户端配置，从环境变量读取
#[derive(Clone)]
pub struct AiConfig {
    pub api_key: String,
    pub base_url: String,
    pub model: String,
}

impl AiConfig {
    pub fn from_env() -> Result<Self, String> {
        let api_key = env::var("AI_API_KEY")
            .map_err(|_| "缺少环境变量 AI_API_KEY".to_string())?;

        let base_url = env::var("AI_BASE_URL")
            .unwrap_or_else(|_| "https://api.openai.com/v1".to_string())
            .trim_end_matches('/')
            .to_string();

        let model = env::var("AI_MODEL").unwrap_or_else(|_| "gpt-4o-mini".to_string());

        Ok(Self {
            api_key,
            base_url,
            model,
        })
    }
}
