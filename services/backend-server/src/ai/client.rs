use reqwest::Client;
use serde_json::Value;
use std::time::Instant;
use tracing::{debug, error, info};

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

/// 调用 OpenAI 兼容接口，返回 AI 生成的发言文本
pub async fn request_speech(
    http: &Client,
    config: &AiConfig,
    actor_id: &str,
    history: &[DebateAction],
) -> Result<String, AiClientError> {
    let messages = build_messages(actor_id, history);
    let message_count = messages.len();

    debug!(
        actor_id = %actor_id,
        model = %config.model,
        message_count = message_count,
        "准备发送 AI 请求"
    );

    let body = serde_json::json!({
        "model": config.model,
        "messages": messages,
        "temperature": 0.7,
        "max_tokens": 512,
    });

    let start = Instant::now();

    let raw_response = http
        .post(format!("{}/chat/completions", config.base_url))
        .bearer_auth(&config.api_key)
        .json(&body)
        .send()
        .await
        .map_err(|e| {
            error!(actor_id = %actor_id, error = %e, "AI HTTP 请求失败");
            e
        })?;

    let status = raw_response.status();
    let elapsed_ms = start.elapsed().as_millis();

    debug!(
        actor_id = %actor_id,
        status = %status,
        elapsed_ms = elapsed_ms,
        "收到 AI 响应"
    );

    if !status.is_success() {
        let body_text = raw_response.text().await.unwrap_or_default();
        error!(
            actor_id = %actor_id,
            status = %status,
            body = %body_text,
            elapsed_ms = elapsed_ms,
            "AI 接口返回非 2xx 状态码"
        );
        return Err(AiClientError::Parse(format!("HTTP {status}: {body_text}")));
    }

    let response = raw_response.json::<Value>().await.map_err(|e| {
        error!(actor_id = %actor_id, error = %e, "AI 响应 JSON 解析失败");
        e
    })?;

    let content = response
        .get("choices")
        .and_then(|c| c.get(0))
        .and_then(|c| c.get("message"))
        .and_then(|m| m.get("content"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .ok_or_else(|| {
            let raw = response.to_string();
            error!(actor_id = %actor_id, body = %raw, "响应格式异常，无法提取 content");
            AiClientError::Parse(format!("响应格式异常: {raw}"))
        })?;

    info!(
        actor_id = %actor_id,
        elapsed_ms = elapsed_ms,
        content_len = content.len(),
        "AI 响应解析成功"
    );

    Ok(content)
}
