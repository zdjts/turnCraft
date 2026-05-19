use dashmap::DashMap;
use std::sync::Arc;
use tokio::sync::mpsc;

use crate::network::room::RoomCommand;

/// 每个 WebSocket 连接对应一个 Peer，只有人类玩家才有 Peer
/// AI actor 不需要 WebSocket 连接，因此不会出现在这里
pub struct Peer {
    pub actor_id: String,
    pub tx: mpsc::UnboundedSender<String>,
}

/// 每个房间在 Manager 里只保留命令发送端
pub struct RoomHandle {
    pub room_id: String,
    pub tx: mpsc::UnboundedSender<RoomCommand>,
}

/// 全局房间注册表，Arc 包裹后可在 Axum handler 间共享
#[derive(Clone)]
pub struct RoomManager {
    rooms: Arc<DashMap<String, RoomHandle>>,
}

impl RoomManager {
    pub fn new() -> Self {
        Self {
            rooms: Arc::new(DashMap::new()),
        }
    }

    /// 注册一个已经 spawn 好的房间
    pub fn register(&self, room_id: String, tx: mpsc::UnboundedSender<RoomCommand>) {
        self.rooms.insert(
            room_id.clone(),
            RoomHandle { room_id, tx },
        );
    }

    /// 向指定房间发送命令，房间不存在时返回 Err
    pub fn send(&self, room_id: &str, cmd: RoomCommand) -> Result<(), String> {
        match self.rooms.get(room_id) {
            Some(handle) => handle
                .tx
                .send(cmd)
                .map_err(|e| format!("房间 channel 已关闭: {e}")),
            None => Err(format!("房间 {room_id} 不存在")),
        }
    }

    /// 移除已结束的房间
    pub fn remove(&self, room_id: &str) {
        self.rooms.remove(room_id);
    }
}
