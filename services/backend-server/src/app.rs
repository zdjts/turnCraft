use axum::{
    routing::{delete, get, post},
    Router,
};
use tower_http::cors::{Any, CorsLayer};
use tokio::sync::mpsc;

use crate::handlers;
use crate::network::{manager::RoomManager, room::AiTask};

/// 全局共享状态，注入到所有 handler
#[derive(Clone)]
pub struct AppState {
    pub rooms: RoomManager,
    pub ai_tx: mpsc::UnboundedSender<AiTask>,
}

/// 构建 Axum 路由，与启动逻辑解耦，便于测试
pub fn build_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .route("/", get(handlers::health::index))
        .route("/health", get(handlers::health::health))
        .route("/rooms", post(handlers::room::create_room))
        .route("/rooms/:room_id", delete(handlers::room::delete_room))
        .route("/ws/:room_id/:actor_id", get(handlers::ws::ws_handler))
        .layer(cors)
        .with_state(state)
}
