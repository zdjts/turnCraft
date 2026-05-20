use platform_core::games::lincoln::{DebateAction, DebateRole, DebateRoomState};
use platform_core::traits::{Actor, ActorKind, NextStep, Playable, RoomState};
use tokio::sync::mpsc;
use tracing::{debug, error, info, warn};

use crate::network::manager::{Peer, RoomManager};

/// 单个房间接收的命令
#[derive(Debug)]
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
            info!(room_id = %room_id, ai_actor_id = %ai_actor_id, "AI 角色已注册");
        }

        info!(room_id = %room_id, first_side = ?first_side, "房间 task 启动");

        while let Some(cmd) = rx.recv().await {
            match cmd {
                RoomCommand::Join(peer) => {
                    let actor_id = peer.actor_id.clone();

                    if let Some(ref ai_actor_id) = ai_actor_id {
                        if actor_id == *ai_actor_id {
                            warn!(room_id = %room_id, actor_id = %actor_id, "拒绝加入：actor_id 与 AI 保留 ID 冲突");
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
                            warn!(room_id = %room_id, actor_id = %actor_id, "拒绝加入：房间人类席位已满");
                            let _ = peer.tx.send("room_full".to_string());
                            continue;
                        }

                        room.state.actors.push(Actor {
                            id: actor_id.clone(),
                            kind: ActorKind::Human,
                            role: first_side.clone(),
                        });
                        debug!(room_id = %room_id, actor_id = %actor_id, role = ?first_side, "新 actor 已注册");
                    }

                    room.peers.push(peer);

                    info!(
                        room_id = %room_id,
                        actor_id = %actor_id,
                        peer_count = room.peers.len(),
                        "玩家加入房间"
                    );

                    for peer in &room.peers {
                        let _ = peer.tx.send(format!("joined:{actor_id}"));
                    }
                }

                RoomCommand::Leave(actor_id) => {
                    room.peers.retain(|p| p.actor_id != actor_id);
                    room.state.actors.retain(|a| a.id != actor_id);

                    info!(
                        room_id = %room_id,
                        actor_id = %actor_id,
                        peer_count = room.peers.len(),
                        "玩家离开房间"
                    );

                    for peer in &room.peers {
                        let _ = peer.tx.send(format!("left:{actor_id}"));
                    }

                    if room.peers.is_empty() {
                        info!(room_id = %room_id, "所有玩家已离开，房间关闭");
                        break;
                    }
                }

                RoomCommand::Shutdown => {
                    info!(room_id = %room_id, "收到 Shutdown 命令，房间关闭");
                    for peer in &room.peers {
                        let _ = peer.tx.send("room_closed".to_string());
                    }
                    break;
                }

                RoomCommand::PlayerAction { actor_id, content } => {
                    if !room.state.actors.iter().any(|actor| actor.id == actor_id) {
                        warn!(room_id = %room_id, actor_id = %actor_id, "收到未注册 actor 的动作，忽略");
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
                        warn!(
                            room_id = %room_id,
                            actor_id = %actor_id,
                            "动作校验失败（不是该 actor 的回合）"
                        );
                        if let Some(peer) = room.peers.iter().find(|p| p.actor_id == actor_id) {
                            let _ = peer.tx.send("invalid_action".to_string());
                        }
                        continue;
                    }

                    let round = room.state.history.len() + 1;
                    info!(
                        room_id = %room_id,
                        actor_id = %actor_id,
                        round = round,
                        content = %content,
                        "玩家发言"
                    );

                    room.engine.apply_action(&mut room.state, action);

                    let payload = format!("{actor_id}: {content}");
                    for peer in &room.peers {
                        let _ = peer.tx.send(payload.clone());
                    }

                    match room.engine.check_next_step(&room.state) {
                        NextStep::Over => {
                            info!(room_id = %room_id, total_rounds = room.state.history.len(), "游戏结束");
                            for peer in &room.peers {
                                let _ = peer.tx.send("game_over".to_string());
                            }
                            break;
                        }
                        NextStep::Continue => {
                            let next = next_role(&room.state, &first_side);
                            let next_actor = room
                                .state
                                .actors
                                .iter()
                                .find(|a| same_role(&a.role, &next));

                            if let Some(actor) = next_actor {
                                debug!(
                                    room_id = %room_id,
                                    next_actor_id = %actor.id,
                                    next_role = ?next,
                                    kind = ?actor.kind,
                                    "下一个行动方"
                                );
                                match actor.kind {
                                    ActorKind::Ai => {
                                        if let Some(ref ai_sender) = ai_tx {
                                            info!(
                                                room_id = %room_id,
                                                actor_id = %actor.id,
                                                history_len = room.state.history.len(),
                                                "派发 AI 任务"
                                            );
                                            let task = AiTask {
                                                room_id: room_id.clone(),
                                                actor_id: actor.id.clone(),
                                                history: room.state.history.clone(),
                                                reply_tx: room_tx.clone(),
                                            };
                                            if ai_sender.send(task).is_err() {
                                                error!(room_id = %room_id, "AI 调度 channel 已关闭");
                                            }
                                        }
                                    }
                                    ActorKind::Human => {
                                        debug!(room_id = %room_id, "等待人类玩家发言");
                                    }
                                }
                            } else {
                                warn!(room_id = %room_id, next_role = ?next, "找不到下一个行动的 actor");
                            }
                        }
                    }
                }
            }
        }

        manager.remove(&room_id_for_cleanup).await;
        info!(room_id = %room_id_for_cleanup, "房间 task 已退出，已从 manager 移除");
    });

    tx
}
