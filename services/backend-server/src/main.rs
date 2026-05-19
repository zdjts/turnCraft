mod ai;
mod network;

use std::net::SocketAddr;

use axum::{
    Json, Router,
    extract::{
        Path, State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post},
};
use futures_util::{SinkExt, StreamExt};
use platform_core::games::lincoln::{DebateAction, DebateRole, DebateRoomState, LincolnGame};
use platform_core::traits::Playable;
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;

use ai::{AiConfig, listener::spawn_ai_listener};
use network::{
    manager::{Peer, RoomManager},
    room::{AiTask, RoomCommand, spawn_lincoln_room},
};

#[derive(Clone)]
struct AppState {
    rooms: RoomManager,
    ai_tx: mpsc::UnboundedSender<AiTask>,
}

#[derive(Debug, Deserialize)]
struct CreateRoomRequest {
    room_id: String,
    max_round: Option<usize>,
    first_side: Option<String>,
}

#[derive(Debug, Serialize)]
struct CreateRoomResponse {
    room_id: String,
    message: String,
    ws_path: String,
}

async fn health() -> &'static str {
    "ok"
}

fn parse_first_side(value: Option<&str>) -> Result<DebateRole, String> {
    match value.unwrap_or("Pro").to_ascii_lowercase().as_str() {
        "pro" => Ok(DebateRole::Pro),
        "con" => Ok(DebateRole::Con),
        "judge" => Ok(DebateRole::Judge),
        other => Err(format!("未知的 first_side: {other}")),
    }
}

fn build_lincoln_state(room_id: String) -> DebateRoomState {
    DebateRoomState::new(room_id, "lincoln".to_string())
}

async fn create_room(
    State(state): State<AppState>,
    Json(request): Json<CreateRoomRequest>,
) -> impl IntoResponse {
    let room_id = request.room_id.trim().to_string();

    if room_id.is_empty() {
        return (StatusCode::BAD_REQUEST, "room_id 不能为空").into_response();
    }

    if state.rooms.exists(&room_id).await {
        return (StatusCode::CONFLICT, format!("房间 {room_id} 已存在")).into_response();
    }

    let first_side = match parse_first_side(request.first_side.as_deref()) {
        Ok(role) => role,
        Err(err) => return (StatusCode::BAD_REQUEST, err).into_response(),
    };

    let state_for_room = build_lincoln_state(room_id.clone());
    let engine: Box<dyn Playable<DebateRole, DebateAction> + Send + Sync> = Box::new(LincolnGame {
        max_round: request.max_round.unwrap_or(12),
        first_side: first_side.clone(),
    });

    let tx = spawn_lincoln_room(
        room_id.clone(),
        engine,
        state_for_room,
        first_side,
        state.rooms.clone(),
        Some(state.ai_tx.clone()),
    );

    if let Err(err) = state.rooms.register(room_id.clone(), tx.clone()).await {
        let _ = tx.send(RoomCommand::Shutdown);
        return (StatusCode::CONFLICT, err).into_response();
    }

    let response = CreateRoomResponse {
        room_id: room_id.clone(),
        message: "room created".to_string(),
        ws_path: format!("/ws/{room_id}/{{actor_id}}"),
    };

    (StatusCode::CREATED, Json(response)).into_response()
}

async fn delete_room(
    State(state): State<AppState>,
    Path(room_id): Path<String>,
) -> impl IntoResponse {
    if !state.rooms.exists(&room_id).await {
        return (StatusCode::NOT_FOUND, format!("房间 {room_id} 不存在")).into_response();
    }

    match state.rooms.send(&room_id, RoomCommand::Shutdown).await {
        Ok(_) => (
            StatusCode::ACCEPTED,
            format!("房间 {room_id} 已发送关闭信号"),
        )
            .into_response(),
        Err(err) => (StatusCode::NOT_FOUND, err).into_response(),
    }
}

async fn ws_handler(
    State(state): State<AppState>,
    Path((room_id, actor_id)): Path<(String, String)>,
    ws: WebSocketUpgrade,
) -> impl IntoResponse {
    if !state.rooms.exists(&room_id).await {
        return (StatusCode::NOT_FOUND, format!("房间 {room_id} 不存在")).into_response();
    }

    let app_state = state.clone();

    ws.on_upgrade(move |socket| handle_socket(socket, app_state, room_id, actor_id))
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

#[tokio::main]
async fn main() {
    println!("[1/5] 程序启动，准备加载 AI 配置...");

    // 完全保留你原本的逻辑与 expect 提示
    let ai_config = AiConfig::from_env().expect("failed to load AI config from env");
    println!("[2/5] AI 配置加载成功，准备启动 AI 监听器...");

    let ai_tx = spawn_ai_listener(ai_config);
    println!("[3/5] AI 监听器启动成功，准备初始化应用状态...");

    let app_state = AppState {
        rooms: RoomManager::new(),
        ai_tx,
    };

    let app = Router::new()
        .route("/health", get(health))
        .route("/rooms", post(create_room))
        .route("/rooms/:room_id", delete(delete_room))
        .route("/ws/:room_id/:actor_id", get(ws_handler))
        .with_state(app_state);
    println!("[4/5] Axum 路由与状态配置完成，准备绑定端口...");

    let addr: SocketAddr = "0.0.0.0:3000".parse().expect("invalid bind address");
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind TCP listener");
    println!("[5/5] 成功监听端口 {}，服务即将运行...", addr);

    axum::serve(listener, app)
        .await
        .expect("server exited with error");
}
