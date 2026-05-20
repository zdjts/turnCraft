mod ai;
mod app;
mod handlers;
mod network;

use std::net::SocketAddr;

use ai::{listener::spawn_ai_listener, AiConfig};
use network::manager::RoomManager;

#[tokio::main]
async fn main() {
    println!("[1/5] 程序启动，准备加载 AI 配置...");

    let ai_config = AiConfig::from_env().expect("failed to load AI config from env");
    println!("[2/5] AI 配置加载成功，准备启动 AI 监听器...");

    let ai_tx = spawn_ai_listener(ai_config);
    println!("[3/5] AI 监听器启动成功，准备初始化应用状态...");

    let app_state = app::AppState {
        rooms: RoomManager::new(),
        ai_tx,
    };

    let router = app::build_router(app_state);
    println!("[4/5] Axum 路由与状态配置完成，准备绑定端口...");

    let addr: SocketAddr = "0.0.0.0:3000".parse().expect("invalid bind address");
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind TCP listener");
    println!("[5/5] 成功监听端口 {}，服务即将运行...", addr);

    axum::serve(listener, router)
        .await
        .expect("server exited with error");
}
