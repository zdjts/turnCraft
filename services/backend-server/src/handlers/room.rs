use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use platform_core::games::lincoln::{DebateAction, DebateRole, DebateRoomState, LincolnGame};
use platform_core::traits::Playable;
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

use crate::app::AppState;
use crate::network::room::{spawn_lincoln_room, RoomCommand};

#[derive(Debug, Deserialize)]
pub struct CreateRoomRequest {
    pub room_id: String,
    pub max_round: Option<usize>,
    pub first_side: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CreateRoomResponse {
    pub room_id: String,
    pub message: String,
    pub ws_path: String,
}

fn parse_first_side(value: Option<&str>) -> Result<DebateRole, String> {
    match value.unwrap_or("pro").to_ascii_lowercase().as_str() {
        "pro" => Ok(DebateRole::Pro),
        "con" => Ok(DebateRole::Con),
        "judge" => Ok(DebateRole::Judge),
        other => Err(format!("未知的 first_side: {other}")),
    }
}

fn build_lincoln_state(room_id: String) -> DebateRoomState {
    DebateRoomState::new(room_id, "lincoln".to_string())
}

pub async fn create_room(
    State(state): State<AppState>,
    Json(request): Json<CreateRoomRequest>,
) -> impl IntoResponse {
    let room_id = request.room_id.trim().to_string();

    if room_id.is_empty() {
        warn!("创建房间失败：room_id 为空");
        return (StatusCode::BAD_REQUEST, "room_id 不能为空").into_response();
    }

    if state.rooms.exists(&room_id).await {
        warn!(room_id = %room_id, "创建房间失败：房间已存在");
        return (StatusCode::CONFLICT, format!("房间 {room_id} 已存在")).into_response();
    }

    let first_side = match parse_first_side(request.first_side.as_deref()) {
        Ok(role) => role,
        Err(err) => {
            warn!(room_id = %room_id, error = %err, "创建房间失败：first_side 无效");
            return (StatusCode::BAD_REQUEST, err).into_response();
        }
    };

    let max_round = request.max_round.unwrap_or(12);

    info!(
        room_id = %room_id,
        max_round = max_round,
        first_side = ?first_side,
        "正在创建房间"
    );

    let room_state = build_lincoln_state(room_id.clone());
    let engine: Box<dyn Playable<DebateRole, DebateAction> + Send + Sync> = Box::new(LincolnGame {
        max_round,
        first_side: first_side.clone(),
    });

    let tx = spawn_lincoln_room(
        room_id.clone(),
        engine,
        room_state,
        first_side,
        state.rooms.clone(),
        Some(state.ai_tx.clone()),
    );

    if let Err(err) = state.rooms.register(room_id.clone(), tx.clone()).await {
        warn!(room_id = %room_id, error = %err, "注册房间失败（竞态冲突）");
        let _ = tx.send(RoomCommand::Shutdown);
        return (StatusCode::CONFLICT, err).into_response();
    }

    info!(room_id = %room_id, "房间创建成功");

    let response = CreateRoomResponse {
        room_id: room_id.clone(),
        message: "room created".to_string(),
        ws_path: format!("/ws/{room_id}/{{actor_id}}"),
    };

    (StatusCode::CREATED, Json(response)).into_response()
}

pub async fn delete_room(
    State(state): State<AppState>,
    Path(room_id): Path<String>,
) -> impl IntoResponse {
    if !state.rooms.exists(&room_id).await {
        warn!(room_id = %room_id, "删除房间失败：房间不存在");
        return (StatusCode::NOT_FOUND, format!("房间 {room_id} 不存在")).into_response();
    }

    match state.rooms.send(&room_id, RoomCommand::Shutdown).await {
        Ok(_) => {
            info!(room_id = %room_id, "已向房间发送关闭信号");
            (
                StatusCode::ACCEPTED,
                format!("房间 {room_id} 已发送关闭信号"),
            )
                .into_response()
        }
        Err(err) => {
            warn!(room_id = %room_id, error = %err, "发送关闭信号失败");
            (StatusCode::NOT_FOUND, err).into_response()
        }
    }
}
