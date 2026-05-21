use std::net::SocketAddr;

use backend_server::ai::{AiConfig, listener::spawn_ai_listener};
use backend_server::app;
use backend_server::network::manager::RoomManager;
use tracing::info;
use tracing_subscriber::{EnvFilter, fmt, prelude::*};

#[tokio::main]
async fn main() {
    // 初始化日志：优先读取 RUST_LOG，默认 info 级别
    // 示例：RUST_LOG=backend_server=debug,tower_http=debug
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(fmt::layer().with_target(true).with_thread_ids(false))
        .init();

    info!("程序启动，准备加载 AI 配置");

    let ai_config = AiConfig::from_env().expect("failed to load AI config from env");
    info!(
        base_url = %ai_config.base_url,
        model = %ai_config.model,
        "AI 配置加载成功"
    );

    let ai_tx = spawn_ai_listener(ai_config);
    info!("AI 监听器启动成功");

    let app_state = app::AppState {
        rooms: RoomManager::new(),
        ai_tx,
    };

    let router = app::build_router(app_state);
    info!("Axum 路由与状态配置完成");

    let addr: SocketAddr = "0.0.0.0:3000".parse().expect("invalid bind address");
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind TCP listener");

    info!(addr = %addr, "服务启动，开始监听");

    axum::serve(listener, router)
        .await
        .expect("server exited with error");
}
