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

use crate::app::AppState;
use crate::network::manager::Peer;
use crate::network::room::RoomCommand;

pub async fn ws_handler(
    State(state): State<AppState>,
    Path((room_id, actor_id)): Path<(String, String)>,
    ws: WebSocketUpgrade,
) -> impl IntoResponse {
    if !state.rooms.exists(&room_id).await {
        return (StatusCode::NOT_FOUND, format!("房间 {room_id} 不存在")).into_response();
    }

    ws.on_upgrade(move |socket| handle_socket(socket, state, room_id, actor_id))
}

async fn handle_socket(socket: WebSocket, state: AppState, room_id: String, actor_id: String) {
    let (mut sender, mut receiver) = socket.split();
    let (peer_tx, mut peer_rx) = mpsc::unbounded_channel::<String>();

    let peer = Peer {
        actor_id: actor_id.clone(),
        tx: peer_tx,
    };

    let send_task = tokio::spawn(async move {
        while let Some(message) = peer_rx.recv().await {
            if sender.send(Message::Text(message)).await.is_err() {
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
        send_task.abort();
        return;
    }

    while let Some(result) = receiver.next().await {
        let msg = match result {
            Ok(msg) => msg,
            Err(_) => break,
        };

        match msg {
            Message::Text(content) => {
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
            Message::Close(_) => break,
            Message::Ping(_) | Message::Pong(_) | Message::Binary(_) => {}
        }
    }

    let _ = state
        .rooms
        .send(&room_id, RoomCommand::Leave(actor_id))
        .await;
    let _ = send_task.await;
}
