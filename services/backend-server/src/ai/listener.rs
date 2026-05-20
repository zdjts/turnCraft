use reqwest::Client;
use tokio::sync::mpsc;
use tracing::{error, info};

use crate::ai::{client::request_speech, AiConfig};
use crate::network::room::{AiTask, RoomCommand};

/// 启动 AI 调度 task，返回 AiTask 发送端供 room.rs 使用
/// 每个 AiTask 独立 spawn 一个子 task，避免单个慢请求阻塞整个队列
pub fn spawn_ai_listener(config: AiConfig) -> mpsc::UnboundedSender<AiTask> {
    let (tx, mut rx) = mpsc::unbounded_channel::<AiTask>();

    tokio::spawn(async move {
        // 复用同一个 HTTP 连接池
        let http = Client::new();

        while let Some(task) = rx.recv().await {
            let http = http.clone();
            let config = config.clone();

            tokio::spawn(async move {
                info!(
                    room_id = %task.room_id,
                    actor_id = %task.actor_id,
                    history_len = task.history.len(),
                    "开始处理 AI 任务"
                );

                match request_speech(&http, &config, &task.actor_id, &task.history).await {
                    Ok(content) => {
                        info!(
                            room_id = %task.room_id,
                            actor_id = %task.actor_id,
                            content_len = content.len(),
                            "AI 响应成功，准备发送回房间"
                        );

                        let cmd = RoomCommand::PlayerAction {
                            actor_id: task.actor_id.clone(),
                            content,
                        };
                        if task.reply_tx.send(cmd).is_err() {
                            error!(
                                room_id = %task.room_id,
                                actor_id = %task.actor_id,
                                "房间 channel 已关闭，AI 回复丢弃"
                            );
                        } else {
                            info!(
                                room_id = %task.room_id,
                                actor_id = %task.actor_id,
                                "AI 回复已发送到房间"
                            );
                        }
                    }
                    Err(e) => {
                        error!(
                            room_id = %task.room_id,
                            actor_id = %task.actor_id,
                            error = %e,
                            "AI 请求失败"
                        );
                    }
                }
            });
        }
    });

    tx
}
