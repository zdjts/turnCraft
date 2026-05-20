use crate::traits::{GameAction, GameRole, NextStep, Playable, RoomState};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DebateRole {
    Pro,
    Con,
    Judge,
}

impl GameRole for DebateRole {}

#[derive(Clone, Debug)]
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
        let expected_role = match state.history.last() {
            Some(DebateAction::Speech { actor_id, .. }) => match state.find_actor(actor_id) {
                Some(actor) => match actor.role {
                    // After Pro speaks, Con goes next; after Con speaks, Pro goes next
                    DebateRole::Pro => DebateRole::Con,
                    DebateRole::Con => DebateRole::Pro,
                    // Judge doesn't participate in the turn rotation
                    DebateRole::Judge => return false,
                },
                None => return false,
            },
            None => self.first_side,
        };

        let actual_role = match action {
            DebateAction::Speech { actor_id, .. } => match state.find_actor(actor_id) {
                Some(actor) => actor.role,
                None => return false,
            },
        };

        actual_role == expected_role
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
