use reqwest::Client;
use serde_json::Value;

use crate::ai::{prompt::build_messages, AiConfig};
use platform_core::games::lincoln::DebateAction;

#[derive(Debug)]
pub enum AiClientError {
    Http(reqwest::Error),
    Parse(String),
}

impl std::fmt::Display for AiClientError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AiClientError::Http(e) => write!(f, "HTTP 错误: {e}"),
            AiClientError::Parse(s) => write!(f, "解析错误: {s}"),
        }
    }
}

impl From<reqwest::Error> for AiClientError {
    fn from(e: reqwest::Error) -> Self {
        AiClientError::Http(e)
    }
}

/// 调用 OpenAI 兼容接口（DeepSeek/OpenAI），返回 AI 生成的发言文本
pub async fn request_speech(
    http: &Client,
    config: &AiConfig,
    actor_id: &str,
    history: &[DebateAction],
) -> Result<String, AiClientError> {
    let messages = build_messages(actor_id, history);

    let body = serde_json::json!({
        "model": config.model,
        "messages": messages,
        "temperature": 0.7,
        "max_tokens": 512,
    });

    let response = http
        .post(format!("{}/chat/completions", config.base_url))
        .bearer_auth(&config.api_key)
        .json(&body)
        .send()
        .await?
        .json::<Value>()
        .await?;

    let content = response
        .get("choices")
        .and_then(|c| c.get(0))
        .and_then(|c| c.get("message"))
        .and_then(|m| m.get("content"))
        .and_then(|s| s.as_str())
        .ok_or_else(|| AiClientError::Parse(format!("响应格式异常: {response}")))?;

    Ok(content.trim().to_string())
}
