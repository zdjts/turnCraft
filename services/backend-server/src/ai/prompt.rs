use platform_core::games::lincoln::DebateAction;

/// 将辩论历史组装成 OpenAI messages 格式
pub fn build_messages(actor_id: &str, history: &[DebateAction]) -> Vec<serde_json::Value> {
    let mut messages = vec![serde_json::json!({
        "role": "system",
        "content": format!(
            "你是一名辩手，你的参与者 ID 是 {}。\
            请根据辩论历史，给出你的下一段发言。\
            只输出发言内容本身，不要包含任何前缀或解释。",
            actor_id
        )
    })];

    for action in history {
        match action {
            DebateAction::Speech { actor_id: aid, content } => {
                messages.push(serde_json::json!({
                    "role": "user",
                    "content": format!("[{}]: {}", aid, content)
                }));
            }
        }
    }

    messages
}
