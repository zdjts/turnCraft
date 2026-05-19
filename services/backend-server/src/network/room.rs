use platform_core::games::lincoln::{DebateAction, DebateRole, DebateRoomState};
use platform_core::traits::{ActorKind, NextStep, Playable};
use tokio::sync::mpsc;

use crate::network::manager::Peer;

/// 单个房间接收的命令
pub enum RoomCommand {
    PlayerAction { actor_id: String, content: String },
    Join(Peer),
    Leave(String),
}

/// 发往 AI 调度层的任务
pub struct AiTask {
    pub room_id: String,
    pub actor_id: String,
    /// 当前完整历史，供 AI 构建 prompt
    pub history: Vec<DebateAction>,
    /// AI 生成动作后通过此 channel 回传给房间
    pub reply_tx: mpsc::UnboundedSender<RoomCommand>,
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

/// 根据历史记录推断下一个应该行动的角色
/// Lincoln 规则：正反方交替，历史为空时由 first_side 先手
fn next_role(state: &DebateRoomState, first_side: &DebateRole) -> DebateRole {
    match state.history.last() {
        None => first_side.clone(),
        Some(DebateAction::Speech { actor_id, .. }) => {
            match state.find_actor(actor_id).map(|a| &a.role) {
                Some(DebateRole::Pro) => DebateRole::Con,
                Some(DebateRole::Con) => DebateRole::Pro,
                // Judge 不参与轮次，保持当前方向
                _ => first_side.clone(),
            }
        }
    }
}

/// 启动一个 Lincoln 房间 task，返回命令发送端
/// ai_tx: 若为 Some，则在轮到 AI 时向其发送 AiTask
pub fn spawn_lincoln_room(
    room_id: String,
    engine: Box<dyn Playable<DebateRole, DebateAction>>,
    state: DebateRoomState,
    first_side: DebateRole,
    ai_tx: Option<mpsc::UnboundedSender<AiTask>>,
) -> mpsc::UnboundedSender<RoomCommand> {
    let (tx, mut rx) = mpsc::unbounded_channel::<RoomCommand>();

    tokio::spawn(async move {
        let mut room = LincolnRoom {
            room_id: room_id.clone(),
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
                    let action = DebateAction::Speech {
                        actor_id: actor_id.clone(),
                        content,
                    };

                    if !room.engine.validate_action(&room.state, &action) {
                        // 通知发送方动作非法
                        if let Some(peer) = room.peers.iter().find(|p| p.actor_id == actor_id) {
                            let _ = peer.tx.send("invalid_action".to_string());
                        }
                        continue;
                    }

                    room.engine.apply_action(&mut room.state, action);

                    // 广播最新状态给所有连接的 peer
                    // TODO: 序列化 state 后发送，目前先发占位符
                    for peer in &room.peers {
                        let _ = peer.tx.send("state_updated".to_string());
                    }

                    match room.engine.check_next_step(&room.state) {
                        NextStep::Over => {
                            for peer in &room.peers {
                                let _ = peer.tx.send("game_over".to_string());
                            }
                            break;
                        }
                        NextStep::Continue => {
                            // 找到下一个应该行动的 actor，判断是人类还是 AI
                            let next = next_role(&room.state, &first_side);
                            let next_actor = room
                                .state
                                .actors
                                .iter()
                                .find(|a| a.role == next);

                            if let Some(actor) = next_actor {
                                match actor.kind {
                                    ActorKind::Ai => {
                                        // 轮到 AI，向调度层发任务
                                        if let Some(ref ai_sender) = ai_tx {
                                            let task = AiTask {
                                                room_id: room_id.clone(),
                                                actor_id: actor.id.clone(),
                                                history: room.state.history.clone(),
                                                reply_tx: tx.clone(),
                                            };
                                            if ai_sender.send(task).is_err() {
                                                eprintln!("AI 调度 channel 已关闭");
                                            }
                                        }
                                    }
                                    ActorKind::Human => {
                                        // 轮到人类，等待其通过 WebSocket 发送 PlayerAction
                                        // 不需要额外操作，room task 继续等待下一条命令
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    });

    tx
}
