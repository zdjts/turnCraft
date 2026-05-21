use crate::traits::{GameAction, GameRole, NextStep, Playable, RoomState};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TicTacToeRole {
    X,
    O,
}

impl GameRole for TicTacToeRole {}

#[derive(Clone, Debug)]
pub enum TicTacToeAction {
    Move {
        actor_id: String,
        row: usize,
        col: usize,
    },
}

impl GameAction for TicTacToeAction {}

pub type TicTacToeRoomState = RoomState<TicTacToeRole, TicTacToeAction>;

pub struct TicTacToeGame;

impl Playable<TicTacToeRole, TicTacToeAction> for TicTacToeGame {
    fn validate_action(&self, state: &TicTacToeRoomState, action: &TicTacToeAction) -> bool {
        // Validate move is within bounds (0-2)
        let TicTacToeAction::Move { row, col, .. } = action;
        if *row > 2 || *col > 2 {
            return false;
        }

        // Validate cell is empty
        if self.is_cell_occupied(state, *row, *col) {
            return false;
        }

        // Validate it's the actor's turn
        let expected_role = match state.history.last() {
            Some(TicTacToeAction::Move { actor_id, .. }) => match state.find_actor(actor_id) {
                Some(actor) => match actor.role {
                    TicTacToeRole::X => TicTacToeRole::O,
                    TicTacToeRole::O => TicTacToeRole::X,
                },
                None => return false,
            },
            None => TicTacToeRole::X, // X goes first
        };

        let TicTacToeAction::Move { actor_id, .. } = action;
        match state.find_actor(actor_id) {
            Some(actor) => actor.role == expected_role,
            None => false,
        }
    }

    fn apply_action(&self, state: &mut TicTacToeRoomState, action: TicTacToeAction) {
        state.history.push(action);
    }

    fn check_next_step(&self, state: &TicTacToeRoomState) -> NextStep {
        // Check if there's a winner
        if self.check_winner(state).is_some() {
            return NextStep::Over;
        }

        // Check if board is full (9 moves max)
        if state.history.len() >= 9 {
            return NextStep::Over;
        }

        NextStep::Continue
    }
}

impl TicTacToeGame {
    fn is_cell_occupied(&self, state: &TicTacToeRoomState, row: usize, col: usize) -> bool {
        state.history.iter().any(|action| {
            if let TicTacToeAction::Move { row: r, col: c, .. } = action {
                *r == row && *c == col
            } else {
                false
            }
        })
    }

    fn check_winner(&self, state: &TicTacToeRoomState) -> Option<TicTacToeRole> {
        // Check rows
        for row in 0..3 {
            if let Some(player) = self.get_player_at(state, row, 0) {
                if self.get_player_at(state, row, 1) == Some(player)
                    && self.get_player_at(state, row, 2) == Some(player)
                {
                    return Some(player);
                }
            }
        }

        // Check columns
        for col in 0..3 {
            if let Some(player) = self.get_player_at(state, 0, col) {
                if self.get_player_at(state, 1, col) == Some(player)
                    && self.get_player_at(state, 2, col) == Some(player)
                {
                    return Some(player);
                }
            }
        }

        // Check diagonals
        if let Some(player) = self.get_player_at(state, 0, 0) {
            if self.get_player_at(state, 1, 1) == Some(player)
                && self.get_player_at(state, 2, 2) == Some(player)
            {
                return Some(player);
            }
        }

        if let Some(player) = self.get_player_at(state, 0, 2) {
            if self.get_player_at(state, 1, 1) == Some(player)
                && self.get_player_at(state, 2, 0) == Some(player)
            {
                return Some(player);
            }
        }

        None
    }

    fn get_player_at(
        &self,
        state: &TicTacToeRoomState,
        row: usize,
        col: usize,
    ) -> Option<TicTacToeRole> {
        state.history.iter().find_map(|action| {
            if let TicTacToeAction::Move {
                row: r,
                col: c,
                actor_id,
            } = action
            {
                if *r == row && *c == col {
                    state.find_actor(actor_id).map(|a| a.role)
                } else {
                    None
                }
            } else {
                None
            }
        })
    }
}
