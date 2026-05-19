#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActorKind {
    Human,
    Ai,
}

pub trait GameRole: Clone + Send + Sync {}

pub trait GameAction: Send + Sync {}

pub struct Actor<R: GameRole> {
    pub id: String,
    pub kind: ActorKind,
    pub role: R,
}

pub struct RoomState<R: GameRole, A: GameAction> {
    room_id: String,
    game_type: String,
    pub actors: Vec<Actor<R>>,
    pub history: Vec<A>,
}

impl<R: GameRole, A: GameAction> RoomState<R, A> {
    pub fn new(room_id: String, game_type: String) -> Self {
        Self {
            room_id,
            game_type,
            actors: Vec::new(),
            history: Vec::new(),
        }
    }

    pub fn find_actor(&self, actor_id: &str) -> Option<&Actor<R>> {
        self.actors.iter().find(|a| a.id == actor_id)
    }
}

pub enum NextStep {
    Continue,
    Over,
}

pub trait Playable<R: GameRole, A: GameAction> {
    fn validate_action(&self, state: &RoomState<R, A>, action: &A) -> bool;
    fn apply_action(&self, state: &mut RoomState<R, A>, action: A);
    fn check_next_step(&self, state: &RoomState<R, A>) -> NextStep;
}
