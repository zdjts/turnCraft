use platform_core::games::lincoln::{DebateAction, DebateRole, DebateRoomState};
use platform_core::traits::{Actor, ActorKind, NextStep, Playable, RoomState};
use tokio::sync::mpsc;

use crate::network::manager::{Peer, RoomManager};

/// 单个房间接收的命令
pub enum RoomCommand {
    PlayerAction { actor_id: String, content: String },
    Join(Peer),
    Leave(String),
    Shutdown,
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
    pub engine: Box<dyn Playable<R, A> + Send + Sync>,
    pub state: RoomState<R, A>,
    pub peers: Vec<Peer>,
}

/// 目前只有 Lincoln 游戏，直接用具体类型别名
pub type LincolnRoom = Room<DebateRole, DebateAction>;

fn same_role(left: &DebateRole, right: &DebateRole) -> bool {
    matches!(
        (left, right),
        (DebateRole::Pro, DebateRole::Pro)
            | (DebateRole::Con, DebateRole::Con)
            | (DebateRole::Judge, DebateRole::Judge)
    )
}

fn opposite_role(role: &DebateRole) -> DebateRole {
    match role {
        DebateRole::Pro => DebateRole::Con,
        DebateRole::Con => DebateRole::Pro,
        DebateRole::Judge => DebateRole::Judge,
    }
}

/// 根据历史记录推断下一个应该行动的角色
/// Lincoln 规则：正反方交替，历史为空时由 first_side 先手
fn next_role(state: &DebateRoomState, first_side: &DebateRole) -> DebateRole {
    match state.history.last() {
        None => first_side.clone(),
        Some(DebateAction::Speech { actor_id, .. }) => match state.find_actor(actor_id) {
            Some(actor) => opposite_role(&actor.role),
            None => first_side.clone(),
        },
    }
}

/// 启动一个 Lincoln 房间 task，返回命令发送端
/// ai_tx: 若为 Some，则在轮到 AI 时向其发送 AiTask
pub fn spawn_lincoln_room(
    room_id: String,
    engine: Box<dyn Playable<DebateRole, DebateAction> + Send + Sync>,
    state: DebateRoomState,
    first_side: DebateRole,
    manager: RoomManager,
    ai_tx: Option<mpsc::UnboundedSender<AiTask>>,
) -> mpsc::UnboundedSender<RoomCommand> {
    let (tx, mut rx) = mpsc::unbounded_channel::<RoomCommand>();
    let room_tx = tx.clone();

    tokio::spawn(async move {
        let room_id_for_cleanup = room_id.clone();
        let ai_actor_id = ai_tx.as_ref().map(|_| format!("{room_id}::ai"));

        let mut room = LincolnRoom {
            room_id: room_id.clone(),
            engine,
            state,
            peers: Vec::new(),
        };

        if let Some(ref ai_actor_id) = ai_actor_id {
            room.state.actors.push(Actor {
                id: ai_actor_id.clone(),
                kind: ActorKind::Ai,
                role: opposite_role(&first_side),
            });
        }

        while let Some(cmd) = rx.recv().await {
            match cmd {
                RoomCommand::Join(peer) => {
                    let actor_id = peer.actor_id.clone();

                    if let Some(ref ai_actor_id) = ai_actor_id {
                        if actor_id == *ai_actor_id {
                            let _ = peer.tx.send("reserved_actor_id".to_string());
                            continue;
                        }
                    }

                    room.peers.retain(|p| p.actor_id != actor_id);

                    let actor_exists = room.state.actors.iter().any(|actor| actor.id == actor_id);
                    if !actor_exists {
                        let human_exists = room
                            .state
                            .actors
                            .iter()
                            .any(|actor| matches!(actor.kind, ActorKind::Human));

                        if human_exists {
                            let _ = peer.tx.send("room_full".to_string());
                            continue;
                        }

                        room.state.actors.push(Actor {
                            id: actor_id.clone(),
                            kind: ActorKind::Human,
                            role: first_side.clone(),
                        });
                    }

                    room.peers.push(peer);

                    for peer in &room.peers {
                        let _ = peer.tx.send(format!("joined:{actor_id}"));
                    }
                }
                RoomCommand::Leave(actor_id) => {
                    room.peers.retain(|p| p.actor_id != actor_id);
                    room.state.actors.retain(|a| a.id != actor_id);

                    for peer in &room.peers {
                        let _ = peer.tx.send(format!("left:{actor_id}"));
                    }

                    if room.peers.is_empty() {
                        break;
                    }
                }
                RoomCommand::Shutdown => {
                    for peer in &room.peers {
                        let _ = peer.tx.send("room_closed".to_string());
                    }
                    break;
                }
                RoomCommand::PlayerAction { actor_id, content } => {
                    if !room.state.actors.iter().any(|actor| actor.id == actor_id) {
                        if let Some(peer) = room.peers.iter().find(|p| p.actor_id == actor_id) {
                            let _ = peer.tx.send("invalid_action".to_string());
                        }
                        continue;
                    }

                    let action = DebateAction::Speech {
                        actor_id: actor_id.clone(),
                        content: content.clone(),
                    };

                    if !room.engine.validate_action(&room.state, &action) {
                        // 通知发送方动作非法
                        if let Some(peer) = room.peers.iter().find(|p| p.actor_id == actor_id) {
                            let _ = peer.tx.send("invalid_action".to_string());
                        }
                        continue;
                    }

                    room.engine.apply_action(&mut room.state, action);

                    // 广播最新发言给所有连接的 peer
                    let payload = format!("{actor_id}: {content}");
                    for peer in &room.peers {
                        let _ = peer.tx.send(payload.clone());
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
                                .find(|a| same_role(&a.role, &next));

                            if let Some(actor) = next_actor {
                                match actor.kind {
                                    ActorKind::Ai => {
                                        // 轮到 AI，向调度层发任务
                                        if let Some(ref ai_sender) = ai_tx {
                                            let task = AiTask {
                                                room_id: room_id.clone(),
                                                actor_id: actor.id.clone(),
                                                history: room.state.history.clone(),
                                                reply_tx: room_tx.clone(),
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

        manager.remove(&room_id_for_cleanup).await;
    });

    tx
}
