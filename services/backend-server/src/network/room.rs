use platform_core::games::lincoln::{DebateAction, DebateRole, DebateRoomState};
use platform_core::traits::{NextStep, Playable};
use tokio::sync::mpsc;

use crate::network::manager::Peer;

/// 单个房间接收的命令
pub enum RoomCommand {
    PlayerAction { actor_id: String, content: String },
    Join(Peer),
    Leave(String),
}

/// 泛型房间，R 和 A 在创建时确定为具体类型
pub struct Room<R, A>
where
    R: platform_core::traits::GameRole,
    A: platform_core::traits::GameAction,
{
    pub room_id: String,
    pub engine: Box<dyn Playable<R, A>>,
    pub state: platform_core::traits::RoomState<R, A>,
    pub peers: Vec<Peer>,
}

/// 目前只有 Lincoln 游戏，直接用具体类型别名
pub type LincolnRoom = Room<DebateRole, DebateAction>;

/// 启动一个 Lincoln 房间 task，返回命令发送端
pub fn spawn_lincoln_room(
    room_id: String,
    engine: Box<dyn Playable<DebateRole, DebateAction>>,
    state: DebateRoomState,
) -> mpsc::UnboundedSender<RoomCommand> {
    let (tx, mut rx) = mpsc::unbounded_channel::<RoomCommand>();

    tokio::spawn(async move {
        let mut room = LincolnRoom {
            room_id,
            engine,
            state,
            peers: Vec::new(),
        };

        while let Some(cmd) = rx.recv().await {
            match cmd {
                RoomCommand::Join(peer) => {
                    room.peers.push(peer);
                }
                RoomCommand::Leave(actor_id) => {
                    room.peers.retain(|p| p.actor_id != actor_id);
                }
                RoomCommand::PlayerAction { actor_id, content } => {
                    let action = DebateAction::Speech { actor_id, content };

                    if !room.engine.validate_action(&room.state, &action) {
                        continue;
                    }

                    room.engine.apply_action(&mut room.state, action);

                    // 广播最新状态给所有连接的 peer
                    // TODO: 序列化 state 后发送
                    for peer in &room.peers {
                        let _ = peer.tx.send("state_updated".to_string());
                    }

                    match room.engine.check_next_step(&room.state) {
                        NextStep::Over => {
                            // TODO: 通知所有 peer 游戏结束
                            break;
                        }
                        NextStep::Continue => {
                            // TODO: 检查下一个 actor 是否是 AI，若是则触发 ai/client
                        }
                    }
                }
            }
        }
    });

    tx
}
