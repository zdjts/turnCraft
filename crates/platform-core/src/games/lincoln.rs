use crate::traits::{Actor, GameAction, GameRole, NextStep, Playable, RoomState};
#[derive(Clone, Copy, PartialEq)]
pub enum DebateRole {
    Pro,
    Con,
    Judge,
}

impl GameRole for DebateRole {}

pub enum DebateAction {
    Speech { actor_id: String, content: String },
}
impl GameAction for DebateAction {}
pub type DebateRoomState = RoomState<DebateRole, DebateAction>;

pub struct LincolnGame {
    pub max_round: usize,
    pub first_side: DebateRole,
}
impl Playable<DebateRole, DebateAction> for LincolnGame {
    fn validate_action(&self, state: &DebateRoomState, action: &DebateAction) -> bool {
        let cur = match state.history.last() {
            Some(DebateAction::Speech {
                actor_id,
                content: _,
            }) => match state.find_actor(actor_id) {
                Some(actor) => actor.role,
                None => panic!("找不到元素"),
            },
            None => DebateRole::Pro,
        };
        let DebateAction::Speech {
            actor_id,
            content: _,
        } = action;
        let role = match state.find_actor(actor_id) {
            Some(actor) => actor.role,
            None => panic!("找不到元素"),
        };
        role == cur
    }

    fn apply_action(&self, state: &mut DebateRoomState, action: DebateAction) {
        state.history.push(action);
    }

    fn check_next_step(&self, state: &DebateRoomState) -> crate::traits::NextStep {
        if state.history.len() >= self.max_round {
            NextStep::Over
        } else {
            NextStep::Continue
        }
    }
}
