use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, State,
    },
    http::StatusCode,
    response::IntoResponse,
};
use futures_util::{SinkExt, StreamExt};
use tokio::sync::mpsc;
use tracing::{debug, info, warn};

use crate::app::AppState;
use crate::network::manager::Peer;
use crate::network::room::RoomCommand;

pub async fn ws_handler(
    State(state): State<AppState>,
    Path((room_id, actor_id)): Path<(String, String)>,
    ws: WebSocketUpgrade,
) -> impl IntoResponse {
    if !state.rooms.exists(&room_id).await {
        warn!(room_id = %room_id, actor_id = %actor_id, "WebSocket 升级失败：房间不存在");
        return (StatusCode::NOT_FOUND, format!("房间 {room_id} 不存在")).into_response();
    }

    info!(room_id = %room_id, actor_id = %actor_id, "WebSocket 升级请求");
    ws.on_upgrade(move |socket| handle_socket(socket, state, room_id, actor_id))
}

async fn handle_socket(socket: WebSocket, state: AppState, room_id: String, actor_id: String) {
    let (mut sender, mut receiver) = socket.split();
    let (peer_tx, mut peer_rx) = mpsc::unbounded_channel::<String>();

    let peer = Peer {
        actor_id: actor_id.clone(),
        tx: peer_tx,
    };

    // 转发房间消息到 WebSocket 的子任务
    let send_actor_id = actor_id.clone();
    let send_room_id = room_id.clone();
    let send_task = tokio::spawn(async move {
        while let Some(message) = peer_rx.recv().await {
            debug!(
                room_id = %send_room_id,
                actor_id = %send_actor_id,
                msg = %message,
                "→ 发送消息给客户端"
            );
            if sender.send(Message::Text(message)).await.is_err() {
                debug!(
                    room_id = %send_room_id,
                    actor_id = %send_actor_id,
                    "客户端连接已断开，停止发送"
                );
                break;
            }
        }
    });

    if state
        .rooms
        .send(&room_id, RoomCommand::Join(peer))
        .await
        .is_err()
    {
        warn!(room_id = %room_id, actor_id = %actor_id, "加入房间失败：channel 已关闭");
        send_task.abort();
        return;
    }

    info!(room_id = %room_id, actor_id = %actor_id, "客户端已加入房间");

    while let Some(result) = receiver.next().await {
        let msg = match result {
            Ok(msg) => msg,
            Err(e) => {
                warn!(room_id = %room_id, actor_id = %actor_id, error = %e, "WebSocket 接收错误");
                break;
            }
        };

        match msg {
            Message::Text(content) => {
                debug!(
                    room_id = %room_id,
                    actor_id = %actor_id,
                    content = %content,
                    "← 收到客户端消息"
                );
                let _ = state
                    .rooms
                    .send(
                        &room_id,
                        RoomCommand::PlayerAction {
                            actor_id: actor_id.clone(),
                            content: content.to_string(),
                        },
                    )
                    .await;
            }
            Message::Close(_) => {
                info!(room_id = %room_id, actor_id = %actor_id, "客户端主动关闭连接");
                break;
            }
            Message::Ping(_) => {
                debug!(room_id = %room_id, actor_id = %actor_id, "收到 Ping");
            }
            Message::Pong(_) | Message::Binary(_) => {}
        }
    }

    let _ = state
        .rooms
        .send(&room_id, RoomCommand::Leave(actor_id.clone()))
        .await;

    info!(room_id = %room_id, actor_id = %actor_id, "客户端已离开房间");
    let _ = send_task.await;
}
