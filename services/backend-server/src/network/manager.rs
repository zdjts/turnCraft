use std::collections::HashMap;
use std::sync::Arc;

use tokio::sync::{RwLock, mpsc};

use crate::network::room::RoomCommand;

/// 每个 WebSocket 连接对应一个 Peer，只有人类玩家才有 Peer
/// AI actor 不需要 WebSocket 连接，因此不会出现在这里
pub struct Peer {
    pub actor_id: String,
    pub tx: mpsc::UnboundedSender<String>,
}
impl std::fmt::Debug for Peer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Peer")
            .field("actor_id", &self.actor_id)
            .field("tx", &"<UnboundedSender>")
            .finish()
    }
}

/// 每个房间在 Manager 里只保留命令发送端
#[derive(Clone)]
pub struct RoomHandle {
    pub room_id: String,
    pub tx: mpsc::UnboundedSender<RoomCommand>,
}

/// 全局房间注册表，使用 Arc + RwLock + HashMap 方便在 Axum state 中共享
#[derive(Clone)]
pub struct RoomManager {
    rooms: Arc<RwLock<HashMap<String, RoomHandle>>>,
}

impl RoomManager {
    pub fn new() -> Self {
        Self {
            rooms: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// 注册一个已经 spawn 好的房间
    pub async fn register(
        &self,
        room_id: String,
        tx: mpsc::UnboundedSender<RoomCommand>,
    ) -> Result<(), String> {
        let mut rooms = self.rooms.write().await;

        if rooms.contains_key(&room_id) {
            return Err(format!("房间 {room_id} 已存在"));
        }

        rooms.insert(room_id.clone(), RoomHandle { room_id, tx });
        Ok(())
    }

    /// 返回当前所有房间的 ID 列表
    pub async fn list(&self) -> Vec<String> {
        let rooms = self.rooms.read().await;
        rooms.keys().cloned().collect()
    }

    /// 判断房间是否存在
    pub async fn exists(&self, room_id: &str) -> bool {
        let rooms = self.rooms.read().await;
        rooms.contains_key(room_id)
    }

    /// 向指定房间发送命令，房间不存在时返回 Err
    pub async fn send(&self, room_id: &str, cmd: RoomCommand) -> Result<(), String> {
        let tx = {
            let rooms = self.rooms.read().await;
            rooms.get(room_id).map(|handle| handle.tx.clone())
        };

        match tx {
            Some(tx) => tx
                .send(cmd)
                .map_err(|e| format!("房间 channel 已关闭: {e}")),
            None => Err(format!("房间 {room_id} 不存在")),
        }
    }

    /// 移除已结束的房间
    pub async fn remove(&self, room_id: &str) {
        let mut rooms = self.rooms.write().await;
        rooms.remove(room_id);
    }
}
