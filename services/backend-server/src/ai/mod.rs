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
        // 关键点：自动从当前目录向上查找并加载 .env 文件
        // 如果找不到 .env 文件，它会返回 Err，这里用 .ok() 忽略，因为环境变量也可能直接配置在系统中
        dotenvy::dotenv().ok();

        let api_key =
            env::var("OPENAI_API_KEY").map_err(|_| "缺少环境变量 OPENAI_API_KEY".to_string())?;

        let base_url = env::var("OPENAI_API_BASE")
            .unwrap_or_else(|_| "https://api.openai.com/v1".to_string())
            .trim_end_matches('/')
            .to_string();

        let model = env::var("DEBAT_AIDER_MODEL").unwrap_or_else(|_| "gpt-4o-mini".to_string());
        print!(
            "OPENAI_API_BASE = {} \n 
                DEBAT_AIDER_MODEL = {} \n
            ",
            base_url, model
        );

        Ok(Self {
            api_key,
            base_url,
            model,
        })
    }
}
